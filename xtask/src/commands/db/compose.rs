use std::{
    env, fs,
    fs::File,
    io::{Read, Seek, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    time::Duration,
};

use super::{
    DbResult,
    platform::{canonicalize, create_directory, open_log, open_marker, private, same_path},
    process::{Process, captured, check_cancelled, checked},
    with_cleanup,
};

#[cfg(windows)]
mod windows_mutation;
#[cfg(windows)]
pub(in crate::commands::db) use windows_mutation::worker as mutation_worker;

const PREFIX: &str = "pouch-test-";
const EMPTY_ENV: &str = ".empty-env";

fn compose_file() -> DbResult<PathBuf> {
    let current =
        env::current_dir().map_err(|error| format!("resolve workspace directory: {error}"))?;
    for directory in current.ancestors() {
        let config = directory.join(".docker/compose.yml");
        if directory.join("xtask/Cargo.toml").is_file() && config.is_file() {
            return canonicalize(&config).map_err(|error| format!("resolve Compose file: {error}"));
        }
    }
    Err("run database commands from the Pouch workspace".into())
}

pub(super) fn nonce() -> DbResult<String> {
    let mut bytes = [0; 16];
    getrandom::getrandom(&mut bytes).map_err(|error| format!("generate run identity: {error}"))?;
    let hex = b"0123456789abcdef";
    Ok(bytes
        .into_iter()
        .flat_map(|byte| {
            [
                char::from(hex[usize::from(byte >> 4)]),
                char::from(hex[usize::from(byte & 15)]),
            ]
        })
        .collect())
}

pub(super) struct Run {
    pub(super) directory: PathBuf,
    marker: File,
    armed: bool,
}

impl Run {
    pub(super) fn claim() -> DbResult<Self> {
        let daemon = daemon_id(true)?;
        let directory = canonicalize(env::temp_dir())
            .map_err(|error| error.to_string())?
            .join(format!("{PREFIX}{}", nonce()?));
        let marker_path = marker_path(&directory);
        let record = owner_record(&directory, &daemon)?;
        let mut marker = open_marker(&marker_path, true)?
            .ok_or_else(|| "could not create run ownership marker".to_owned())?;
        let provision = marker
            .write_all(record.as_bytes())
            .and_then(|()| marker.sync_all())
            .and_then(|()| create_directory(&directory));
        if let Err(error) = provision {
            let _ = fs::remove_file(&marker_path);
            return Err(format!("claim run {}: {error}", directory.display()));
        }
        let run = Self {
            directory,
            marker,
            armed: true,
        };
        if let Err(error) = File::create_new(run.empty_env()) {
            let directory = run.directory.display().to_string();
            let error = run
                .finish(Err(format!(
                    "create empty environment file for {directory}: {error}"
                )))
                .expect_err("run initialization failed");
            return Err(error);
        }
        println!(
            "run {} (recovery directory {})",
            run.project(),
            run.directory.display()
        );
        Ok(run)
    }

    pub(super) fn project(&self) -> &str {
        project(&self.directory)
    }

    pub(super) fn command(&self) -> DbResult<Command> {
        compose_command(&self.directory)
    }

    pub(super) fn empty_env(&self) -> PathBuf {
        self.directory.join(EMPTY_ENV)
    }

    pub(super) fn start(&self, services: &[&str]) -> DbResult {
        mutate(&self.directory, &self.marker, Mutation::Up(services))?;
        for service in services {
            let endpoint = self.endpoint(service)?;
            TcpStream::connect_timeout(&endpoint, Duration::from_secs(5)).map_err(|error| {
                format!(
                    "{}/{service}: cannot reach {endpoint}: {error}",
                    self.project()
                )
            })?;
        }
        Ok(())
    }

    pub(super) fn endpoint(&self, service: &str) -> DbResult<SocketAddr> {
        let port = match service {
            "postgresql" => "5432",
            "mysql" => "3306",
            _ => return Err(format!("unknown database service {service}")),
        };
        let action = format!("{} {service} published port", self.project());
        let raw = checked(
            captured(
                self.command()?.args(["port", service, port]),
                &action,
                "",
                20,
                true,
            )?,
            &action,
            &[],
        )?;
        let endpoint: SocketAddr = raw
            .parse()
            .map_err(|_| format!("{action}: invalid endpoint {raw:?}"))?;
        if endpoint.ip() != Ipv4Addr::LOCALHOST || endpoint.port() == 0 {
            return Err(format!("{action}: expected IPv4 loopback, got {endpoint}"));
        }
        Ok(endpoint)
    }

    pub(super) fn finish(mut self, result: DbResult) -> DbResult {
        self.armed = false;
        with_cleanup(
            result,
            teardown(&self.directory, &mut self.marker),
            "run cleanup",
        )
    }

    #[cfg(test)]
    pub(super) fn abandon(mut self) {
        self.armed = false;
    }

    #[cfg(test)]
    pub(super) fn remove_resources(&mut self) -> DbResult {
        remove_resources(&self.directory, &mut self.marker)
    }

    #[cfg(all(test, unix))]
    pub(super) fn pause_startup(&self, command: &mut Command) -> DbResult {
        run_mutation(
            command,
            &self.directory,
            &MutationInput::Lease(&self.marker),
            "up",
            120,
            true,
        )
    }

    #[cfg(all(test, windows))]
    pub(super) fn unlaunched_mutation(
        &self,
        executable: &Path,
        down: bool,
    ) -> DbResult<(Command, String)> {
        let mutation = if down {
            Mutation::Down
        } else {
            Mutation::Up(&["postgresql"])
        };
        let token = windows_mutation::prepare(&self.directory, &self.marker, mutation)?;
        let mut command = windows_mutation::command(executable, &self.directory);
        mutation_stdio(
            &mut command,
            &self.directory,
            &MutationInput::Token(&token),
            "test Compose mutation",
        )?;
        Ok((command, token))
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if self.armed {
            if let Err(error) = teardown(&self.directory, &mut self.marker) {
                eprintln!("cleanup failed for {}: {error}", self.directory.display());
            }
        }
    }
}

pub(super) fn cleanup(directory: &Path) -> DbResult {
    let directory = std::path::absolute(directory).map_err(|error| error.to_string())?;
    validate_directory(&directory)?;
    if let Some(mut marker) = open_marker(&marker_path(&directory), false)? {
        teardown(&directory, &mut marker)?;
    } else if directory.exists() {
        return Err(format!(
            "missing owned run marker for {}",
            directory.display()
        ));
    }
    Ok(())
}

fn project(directory: &Path) -> &str {
    directory
        .file_name()
        .and_then(|name| name.to_str())
        .expect("validated run identity")
}

pub(super) fn marker_path(directory: &Path) -> PathBuf {
    directory.with_extension("owner")
}

fn validate_directory(directory: &Path) -> DbResult {
    let name = directory
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let valid_name = name
        .strip_prefix(PREFIX)
        .is_some_and(|id| id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let canonical_parent = directory.parent().and_then(|path| canonicalize(path).ok());
    if !valid_name || canonical_parent.as_deref() != directory.parent() {
        return Err(format!(
            "expected an owned run directory: {}",
            directory.display()
        ));
    }
    match directory.symlink_metadata() {
        Ok(meta) if meta.is_dir() && private(&meta, 0o700) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(format!(
            "expected a private owned run directory: {}",
            directory.display()
        )),
    }
}

fn owner_record(directory: &Path, daemon: &str) -> DbResult<String> {
    Ok(format!(
        "{}\n{daemon}\n{}\n",
        project(directory),
        compose_file()?.display()
    ))
}

fn read_owner(directory: &Path, mut marker: &File) -> DbResult<String> {
    let mut contents = String::new();
    marker
        .rewind()
        .and_then(|()| marker.take(8192).read_to_string(&mut contents))
        .map_err(|error| format!("read marker {}: {error}", marker_path(directory).display()))?;
    Ok(contents)
}

pub(super) fn compose_command(directory: &Path) -> DbResult<Command> {
    let mut command = Command::new("docker");
    command
        .args(["compose", "--project-directory"])
        .arg(directory)
        .arg("--env-file")
        .arg(directory.join(EMPTY_ENV))
        .arg("-f")
        .arg(compose_file()?)
        .args(["-p", project(directory)])
        .env("POUCH_POSTGRESQL_PORT", "0")
        .env("POUCH_MYSQL_PORT", "0");
    Ok(command)
}

#[derive(Clone, Copy)]
enum Mutation<'a> {
    Up(&'a [&'a str]),
    Down,
}

impl Mutation<'_> {
    fn args(&self) -> Vec<&str> {
        match self {
            Self::Up(services) => {
                let mut args = vec!["up", "--wait", "--wait-timeout", "120"];
                args.extend_from_slice(services);
                args
            }
            Self::Down => vec!["down", "--volumes", "--timeout", "3"],
        }
    }
}

fn mutate(directory: &Path, marker: &File, mutation: Mutation<'_>) -> DbResult {
    let (operation, timeout, cancellable) = match mutation {
        Mutation::Up(_) => ("up", 240, true),
        Mutation::Down => ("down", 45, false),
    };
    #[cfg(unix)]
    let (mut command, input) = {
        let mut command = compose_command(directory)?;
        command.args(mutation.args());
        (command, MutationInput::Lease(marker))
    };
    #[cfg(windows)]
    let token = windows_mutation::prepare(directory, marker, mutation)?;
    #[cfg(windows)]
    let (mut command, input) = (
        windows_mutation::launch(directory)?,
        MutationInput::Token(&token),
    );
    run_mutation(
        &mut command,
        directory,
        &input,
        operation,
        timeout,
        cancellable,
    )
}

enum MutationInput<'a> {
    #[cfg(unix)]
    Lease(&'a File),
    #[cfg(windows)]
    Token(&'a str),
}

fn run_mutation(
    command: &mut Command,
    directory: &Path,
    input: &MutationInput<'_>,
    operation: &str,
    timeout: u64,
    cancellable: bool,
) -> DbResult {
    if cancellable {
        check_cancelled()?;
    }
    let action = format!("{} Compose {operation}", project(directory));
    let mut log = mutation_stdio(command, directory, input, &action)?;
    let mut child = Process::start(command, &action)?;
    #[cfg(windows)]
    {
        let MutationInput::Token(token) = input;
        windows_mutation::authorize(child.child(), token)?;
    }
    let status = child.wait(&action, Duration::from_secs(timeout), cancellable)?;
    let mut stderr = Vec::new();
    log.rewind()
        .and_then(|()| log.read_to_end(&mut stderr))
        .map_err(|error| format!("{action}: {error}"))?;
    checked(
        Output {
            status,
            stdout: Vec::new(),
            stderr,
        },
        &action,
        &[],
    )?;
    Ok(())
}

fn mutation_stdio(
    command: &mut Command,
    directory: &Path,
    input: &MutationInput<'_>,
    action: &str,
) -> DbResult<File> {
    let io_error = |error| format!("{action}: {error}");
    let stdin = match input {
        #[cfg(unix)]
        MutationInput::Lease(lease) => Stdio::from(lease.try_clone().map_err(io_error)?),
        #[cfg(windows)]
        MutationInput::Token(_) => Stdio::piped(),
    };
    let log = open_log(&directory.join(".compose.log"))
        .map_err(|error| format!("{action}: open diagnostics: {error}"))?;
    // Disk-backed diagnostics let the operation finish if the runner is killed.
    command
        .stdin(stdin)
        .stdout(Stdio::null())
        .stderr(Stdio::from(log.try_clone().map_err(io_error)?));
    Ok(log)
}

fn daemon_id(cancellable: bool) -> DbResult<String> {
    let identity = docker(
        &["info", "--format", "{{.ID}}"],
        "identify Docker daemon",
        cancellable,
    )?;
    if identity.is_empty() {
        return Err("Docker daemon returned an empty identity".into());
    }
    Ok(identity)
}

pub(super) fn docker(args: &[&str], action: &str, cancellable: bool) -> DbResult<String> {
    checked(
        captured(
            Command::new("docker").args(args),
            action,
            "",
            25,
            cancellable,
        )?,
        action,
        &[],
    )
}

fn resources(directory: &Path, args: &[&str]) -> DbResult<String> {
    let mut args = args.to_vec();
    let filter = format!("label=com.docker.compose.project={}", project(directory));
    args.extend(["-q", "--filter", &filter]);
    docker(&args, "inspect database test resources", false)
}

fn verify_resources(directory: &Path, containers: &str, networks: &str) -> DbResult {
    let config_file = compose_file()?;
    for id in containers.lines() {
        let labels = docker(
            &[
                "container",
                "inspect",
                "--format",
                concat!(
                    "{{index .Config.Labels \"com.docker.compose.project.working_dir\"}}\n",
                    "{{index .Config.Labels \"com.docker.compose.project.config_files\"}}\n",
                    "{{index .Config.Labels \"com.docker.compose.service\"}}"
                ),
                id,
            ],
            "verify container ownership",
            false,
        )?;
        let mut labels = labels.lines();
        if !labels
            .next()
            .is_some_and(|label| same_path(label, directory))
            || !labels
                .next()
                .is_some_and(|label| same_path(label, &config_file))
            || !matches!(labels.next(), Some("postgresql" | "mysql"))
        {
            return Err(format!("unexpected container ownership: {id}"));
        }
    }
    for id in networks.lines() {
        let name = docker(
            &[
                "network",
                "inspect",
                "--format",
                "{{.Name}}|{{index .Labels \"com.docker.compose.network\"}}",
                id,
            ],
            "verify network ownership",
            false,
        )?;
        if name != format!("{}_pouch-test|pouch-test", project(directory)) {
            return Err(format!("unexpected network ownership: {name}"));
        }
    }
    if !resources(directory, &["volume", "ls"])?.is_empty() {
        return Err("unexpected named volumes in disposable project".into());
    }
    Ok(())
}

fn remove_resources(directory: &Path, marker: &mut File) -> DbResult {
    validate_directory(directory)?;
    if read_owner(directory, marker)? != owner_record(directory, &daemon_id(false)?)? {
        return Err(format!(
            "run belongs to another checkout or Docker daemon: {}",
            directory.display()
        ));
    }
    #[cfg(windows)]
    windows_mutation::retire(directory)?;
    let containers = resources(directory, &["ps", "-a"])?;
    let networks = resources(directory, &["network", "ls"])?;
    #[cfg(unix)]
    verify_resources(directory, &containers, &networks)?;
    #[cfg(windows)]
    if containers.is_empty() && networks.is_empty() {
        // No worker will run in this case, including when only a volume exists.
        verify_resources(directory, &containers, &networks)?;
    }
    if !containers.is_empty() || !networks.is_empty() {
        if !directory.is_dir() {
            return Err(format!(
                "missing working directory for active Docker resources: {}",
                directory.display()
            ));
        }
        mutate(directory, marker, Mutation::Down)?;
        for args in [&["ps", "-a"], &["network", "ls"], &["volume", "ls"]] {
            if !resources(directory, args)?.is_empty() {
                return Err(format!(
                    "Docker resources remain for {}",
                    project(directory)
                ));
            }
        }
    }
    Ok(())
}

fn teardown(directory: &Path, marker: &mut File) -> DbResult {
    let result = (|| {
        remove_resources(directory, marker)?;
        if directory.exists() {
            fs::remove_dir_all(directory).map_err(|error| error.to_string())?;
        }
        // Retain the locked marker until both Docker and directory cleanup finish.
        fs::remove_file(marker_path(directory)).map_err(|error| error.to_string())
    })();
    result.map_err(|error| format!("{}: {error}", directory.display()))
}
