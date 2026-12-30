use std::{
    io::{self, Read, Write},
    process::{Child, Command, ExitStatus, Output, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
use command_group::{CommandGroup, GroupChild};
#[cfg(unix)]
use {
    rustix::process::{Pid, Signal, kill_process_group},
    std::os::unix::process::CommandExt,
};

use super::DbResult;
use crate::commands::describe_exit;

static CANCELLED: AtomicBool = AtomicBool::new(false);

pub(super) fn install_signals() -> DbResult {
    static INSTALL: OnceLock<DbResult> = OnceLock::new();
    INSTALL.get_or_init(register_signals).clone()
}

fn register_signals() -> DbResult {
    use signal_hook::consts::SIGINT;
    #[cfg(unix)]
    let signals = [SIGINT, signal_hook::consts::SIGTERM];
    #[cfg(windows)]
    let signals = [SIGINT, signal_hook::consts::SIGBREAK];
    for signal in signals {
        signal_hook::flag::register(signal, &CANCELLED)
            .map_err(|error| format!("register cancellation: {error}"))?;
    }
    Ok(())
}

pub(super) const INTERRUPTED: &str = "interrupted by user or termination signal";

pub(super) fn check_cancelled() -> DbResult {
    if CANCELLED.load(Ordering::Relaxed) {
        return Err(INTERRUPTED.into());
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn reset_cancelled() {
    CANCELLED.store(false, Ordering::Relaxed);
}

#[cfg(all(test, unix))]
pub(super) fn interrupt_for_test() -> DbResult {
    rustix::process::kill_process(rustix::process::getpid(), Signal::TERM)
        .map_err(|error| error.to_string())
}

#[cfg(all(test, windows))]
pub(super) fn interrupt_for_test() -> DbResult {
    // Exercise the CRT handler without signaling the developer's console.
    signal_hook::low_level::raise(signal_hook::consts::SIGINT).map_err(|error| error.to_string())
}

pub(super) struct Process {
    #[cfg(unix)]
    child: Child,
    #[cfg(windows)]
    child: GroupChild,
    exited: bool,
}

impl Process {
    pub(super) fn start(command: &mut Command, action: &str) -> DbResult<Self> {
        #[cfg(unix)]
        let child = command.process_group(0).spawn();
        #[cfg(windows)]
        let child = command
            .group()
            // CREATE_NEW_PROCESS_GROUP keeps Ctrl-C delivery at the runner.
            .creation_flags(0x0000_0200)
            .spawn();
        Ok(Self {
            child: child.map_err(|error| format!("{action}: {error}"))?,
            exited: false,
        })
    }

    pub(super) fn child(&mut self) -> &mut Child {
        #[cfg(unix)]
        {
            &mut self.child
        }
        #[cfg(windows)]
        {
            self.child.inner()
        }
    }

    pub(super) fn wait(
        &mut self,
        action: &str,
        timeout: Duration,
        cancellable: bool,
    ) -> DbResult<ExitStatus> {
        self.wait_to(action, Deadline::new(timeout, cancellable))
    }

    fn wait_to(&mut self, action: &str, deadline: Deadline) -> DbResult<ExitStatus> {
        loop {
            let pause = deadline.poll(action)?;
            if let Some(status) = self.status(action)? {
                return Ok(status);
            }
            thread::sleep(pause);
        }
    }

    pub(super) fn status(&mut self, action: &str) -> DbResult<Option<ExitStatus>> {
        let status = self
            .child()
            .try_wait()
            .map_err(|error| format!("{action}: {error}"))?;
        self.exited = status.is_some();
        Ok(status)
    }

    fn stop(&mut self) {
        if self.exited {
            return;
        }
        // Compose can have descendants. Terminate its complete process tree
        // before tearing down the project.
        #[cfg(unix)]
        if let Some(pid) = i32::try_from(self.child.id()).ok().and_then(Pid::from_raw) {
            let _ = kill_process_group(pid, Signal::KILL);
        }
        #[cfg(windows)]
        let _ = self.child.kill();
        let _ = self.child().kill();
        if let Err(error) = self.wait("reap cancelled process", Duration::from_secs(5), false) {
            eprintln!("{error}");
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(Clone, Copy)]
struct Deadline {
    end: Instant,
    duration: Duration,
    cancellable: bool,
}

impl Deadline {
    fn new(duration: Duration, cancellable: bool) -> Self {
        Self {
            end: Instant::now() + duration,
            duration,
            cancellable,
        }
    }

    fn poll(self, action: &str) -> DbResult<Duration> {
        if self.cancellable {
            check_cancelled()?;
        }
        let remaining = self.end.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(format!(
                "{action}: timed out after {}s",
                self.duration.as_secs()
            ));
        }
        Ok(remaining.min(Duration::from_millis(25)))
    }

    fn receive<T>(
        self,
        action: &str,
        receiver: &Receiver<io::Result<T>>,
    ) -> DbResult<io::Result<T>> {
        loop {
            match receiver.recv_timeout(self.poll(action)?) {
                Ok(result) => return Ok(result),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(format!("{action}: subprocess I/O worker exited"));
                }
            }
        }
    }
}

fn pipe_task<T: Send + 'static>(
    task: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> Receiver<io::Result<T>> {
    let (send, receive) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let _ = send.send(task());
    });
    receive
}

fn read_pipe(mut pipe: impl Read + Send + 'static) -> Receiver<io::Result<Vec<u8>>> {
    pipe_task(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

pub(super) fn captured(
    command: &mut Command,
    action: &str,
    input: &str,
    timeout: u64,
    cancellable: bool,
) -> DbResult<Output> {
    if cancellable {
        check_cancelled()?;
    }
    let deadline = Deadline::new(Duration::from_secs(timeout), cancellable);
    let mut process = Process::start(
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
        action,
    )?;
    let child = process.child();
    let input = input.as_bytes().to_owned();
    let mut stdin = child.stdin.take().expect("stdin was piped");
    let written = pipe_task(move || stdin.write_all(&input));
    let output = read_pipe(child.stdout.take().expect("stdout was piped"));
    let diagnostics = read_pipe(child.stderr.take().expect("stderr was piped"));
    let io_error = |error| format!("{action}: {error}");
    // Reap only after the pipes close, so the deadline can terminate
    // descendants that retain the handles after the leader exits.
    let stdout = deadline.receive(action, &output)?.map_err(io_error)?;
    let stderr = deadline.receive(action, &diagnostics)?.map_err(io_error)?;
    let written = deadline.receive(action, &written)?;
    let status = process.wait_to(action, deadline)?;
    if status.success() {
        written.map_err(io_error)?;
    }
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}
pub(super) fn checked(output: Output, action: &str, redact: &[&str]) -> DbResult<String> {
    if output.status.success() {
        let text = String::from_utf8(output.stdout)
            .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned());
        return Ok(text.trim().to_owned());
    }
    let mut diagnostics = String::from_utf8_lossy(&output.stderr).into_owned();
    for secret in redact {
        diagnostics = diagnostics.replace(secret, "<test password>");
    }
    let start = diagnostics
        .char_indices()
        .rev()
        .nth(3999)
        .map_or(0, |(index, _)| index);
    Err(format!(
        "{action}: {}\n{}",
        describe_exit(output.status),
        diagnostics[start..].trim()
    ))
}
