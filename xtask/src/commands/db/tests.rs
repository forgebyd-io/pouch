use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use super::{
    compose::{Run, cleanup, docker, marker_path, nonce},
    engines::{self, SqliteFile},
    platform::open_marker,
    process::{self, captured, checked},
    with_cleanup,
};

#[test]
fn sqlite_cli_version_floor() {
    assert!(engines::validate_sqlite_version("3.37.2").is_ok());
    assert!(engines::validate_sqlite_version("3.46.1").is_ok());
    assert!(engines::validate_sqlite_version("3.37.1").is_err());
    assert!(engines::validate_sqlite_version("3.invalid").is_err());
}

#[test]
fn refuses_an_unowned_cleanup_path() {
    assert!(
        cleanup(Path::new(env!("CARGO_MANIFEST_DIR")))
            .unwrap_err()
            .contains("owned run")
    );
}

#[test]
fn subprocess_failure_preserves_status_without_exposing_password() {
    let secret = "synthetic-redaction-marker";
    let output = captured(
        fixture_worker("failure").env("POUCH_XTASK_TEST_SECRET", secret),
        "test subprocess",
        "",
        5,
        false,
    )
    .unwrap();
    let failure = checked(output, "fixture", &[secret]).unwrap_err();
    assert!(failure.contains("exit status: 2"));
    assert!(failure.contains("<test password>"));
    assert!(!failure.contains(secret));
    let combined = with_cleanup(Err("fixture failed".into()), Err(failure), "cleanup").unwrap_err();
    assert!(combined.starts_with("fixture failed\ncleanup failed:"));
    assert!(!combined.contains(secret));
}

#[test]
fn subprocess_timeout_covers_descendants_holding_pipes() {
    let started = Instant::now();
    let error = captured(
        &mut fixture_worker("descendant"),
        "test subprocess",
        "",
        1,
        false,
    )
    .unwrap_err();
    assert!(error.contains("timed out after 1s"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn reaped_worker_can_be_dropped() {
    let mut worker = process::Process::start(&mut fixture_worker("exit"), "test worker").unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = worker.status("poll test worker").unwrap() {
            assert_eq!(status.code(), Some(3));
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    }
}

pub(super) fn test_worker(test: &str) -> Command {
    test_worker_command(
        env::current_exe().expect("locate current test executable"),
        test,
    )
}

pub(super) fn test_worker_command(executable: PathBuf, test: &str) -> Command {
    let mut command = Command::new(executable);
    command.args([
        "--exact",
        &format!("commands::db::tests::{test}"),
        "--ignored",
        "--nocapture",
    ]);
    command
}

fn fixture_worker(mode: &str) -> Command {
    let mut command = test_worker("subprocess_fixture");
    command.env("POUCH_XTASK_TEST_PROCESS", mode);
    command
}

#[test]
#[ignore = "internal subprocess fixture"]
fn subprocess_fixture() {
    match env::var("POUCH_XTASK_TEST_PROCESS").unwrap().as_str() {
        "failure" => {
            eprintln!(
                "failed credential: {}",
                env::var("POUCH_XTASK_TEST_SECRET").unwrap()
            );
            std::process::exit(2);
        }
        "exit" => std::process::exit(3),
        "sleep" => thread::sleep(Duration::from_secs(30)),
        "descendant" => {
            let _descendant = fixture_worker("sleep").spawn().unwrap();
            // Deliberately leave the inherited pipes open in the descendant.
            std::process::exit(0);
        }
        other => panic!("unknown subprocess fixture {other}"),
    }
}

#[test]
fn ownership_lease_survives_the_original_handle() {
    // Other tests can fork concurrently and hold the marker until they exec.
    // Exercise its lifetime in a process that runs only the lease fixture.
    let action = "ownership lease fixture";
    let output = captured(
        &mut test_worker("ownership_lease_fixture"),
        action,
        "",
        5,
        false,
    )
    .unwrap();
    let report = checked(output, action, &[]).unwrap();
    assert!(report.contains("1 passed"), "{report}");
}

#[test]
#[ignore = "isolated ownership lease fixture"]
fn ownership_lease_fixture() {
    let path = env::temp_dir().join(format!("pouch-lock-test-{}.owner", nonce().unwrap()));
    let marker = open_marker(&path, true).unwrap().unwrap();
    let mut worker = fixture_worker("sleep")
        .stdin(Stdio::from(marker.try_clone().unwrap()))
        .spawn()
        .unwrap();
    drop(marker);
    let contention = open_marker(&path, false);
    worker.kill().unwrap();
    worker.wait().unwrap();
    let reopened = open_marker(&path, false).unwrap().unwrap();
    fs::remove_file(&path).unwrap();
    drop(reopened);
    assert!(contention.unwrap_err().contains("still active"));
}

#[test]
#[ignore = "requires Docker Compose and sqlite3"]
fn live_smoke_and_recovery() {
    process::install_signals().unwrap();
    let sqlite_version = engines::sqlite_version().unwrap();
    let survivor = Run::claim().unwrap();
    survivor.start(&["postgresql", "mysql"]).unwrap();
    engines::mysql(&survivor).unwrap();
    engines::sqlite(&survivor, &sqlite_version).unwrap();
    let sqlite = SqliteFile::open(&survivor).unwrap();
    sqlite.check(&survivor).unwrap();
    let sqlite_directory = sqlite.path.parent().unwrap().to_owned();
    assert_eq!(
        sqlite
            .finish(Err("injected SQLite fixture failure".into()))
            .unwrap_err(),
        "injected SQLite fixture failure"
    );
    assert!(!sqlite_directory.exists());
    verify_healthchecks(&survivor);
    assert!(
        cleanup(&survivor.directory)
            .unwrap_err()
            .contains("still active")
    );

    let mut peer = Run::claim().unwrap();
    peer.start(&["postgresql", "mysql"]).unwrap();
    for service in ["postgresql", "mysql"] {
        assert_ne!(
            survivor.endpoint(service).unwrap(),
            peer.endpoint(service).unwrap()
        );
    }
    thread::scope(|scope| {
        let first = scope.spawn(|| engines::postgresql(&survivor, || Ok(())));
        engines::postgresql(&peer, || Ok(())).unwrap();
        first.join().unwrap().unwrap();
    });

    // Simulate a stop after Docker and directory removal, before marker removal.
    let directory = peer.directory.clone();
    let marker = marker_path(&directory);
    peer.remove_resources().unwrap();
    fs::remove_dir_all(&directory).unwrap();
    peer.abandon();
    let original = fs::read_to_string(&marker).unwrap();
    let mut fields: Vec<_> = original.lines().collect();
    fields[1] = "another-daemon";
    fs::write(&marker, fields.join("\n")).unwrap();
    let rejected = cleanup(&directory);
    fs::write(&marker, original).unwrap();
    assert!(
        rejected
            .unwrap_err()
            .contains("another checkout or Docker daemon")
    );
    cleanup(&directory).unwrap();
    cleanup(&directory).unwrap();
    assert!(!marker.exists());

    let failure = engines::postgresql(&survivor, || Err("injected after allocation".into()));
    assert_eq!(failure.unwrap_err(), "injected after allocation");
    engines::postgresql_cases_absent(&survivor).unwrap();
    let interrupted = engines::postgresql(&survivor, || {
        process::interrupt_for_test()?;
        process::check_cancelled()
    });
    process::reset_cancelled();
    assert_eq!(interrupted.unwrap_err(), process::INTERRUPTED);
    engines::postgresql_cases_absent(&survivor).unwrap();

    recover_killed_worker(&survivor);
    engines::postgresql(&survivor, || Ok(())).unwrap();
    engines::mysql(&survivor).unwrap();
    let directory = survivor.directory.clone();
    survivor.finish(Ok(())).unwrap();
    assert!(!directory.exists());
    assert!(!marker_path(&directory).exists());
}

#[test]
#[ignore = "requires Docker Compose"]
fn live_partial_start() {
    process::install_signals().unwrap();
    let run = Run::claim().unwrap();
    let directory = run.directory.clone();
    run.start(&["postgresql"]).unwrap();
    let result = run.finish(Err("injected partial startup failure".into()));
    assert_eq!(result.unwrap_err(), "injected partial startup failure");
    assert!(!directory.exists());
    assert!(!marker_path(&directory).exists());
}

fn verify_healthchecks(run: &Run) {
    for (service, variable, failure, target) in [
        (
            "postgresql",
            "POSTGRES_PASSWORD",
            "password authentication failed",
            "/var/lib/postgresql",
        ),
        ("mysql", "MYSQL_PASSWORD", "Access denied", "/var/lib/mysql"),
    ] {
        let id = checked(
            captured(
                run.command().unwrap().args(["ps", "-q", service]),
                "find service container",
                "",
                25,
                true,
            )
            .unwrap(),
            "find service container",
            &[],
        )
        .unwrap();
        let inspected = docker(&[
            "inspect", "--format",
            "{{.State.Health.Status}}\n{{index .Config.Healthcheck.Test 1}}\n{{json .HostConfig.Tmpfs}}", &id,
        ], "inspect healthcheck", true).unwrap();
        let mut lines = inspected.lines();
        assert_eq!(lines.next(), Some("healthy"));
        let command = lines.next().unwrap();
        assert!(lines.next().unwrap().contains(target));
        let bad_password = format!("{variable}=invalid-test-password");
        let output = captured(
            run.command().unwrap().args([
                "exec",
                "-T",
                "-e",
                &bad_password,
                service,
                "sh",
                "-c",
                command,
            ]),
            "test native healthcheck with incorrect password",
            "",
            25,
            true,
        )
        .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(failure));
    }
}

fn recover_killed_worker(survivor: &Run) {
    let ready = survivor.directory.join("abandoned-run");
    let mut worker = process::Process::start(
        test_worker("abandoned_worker").env("POUCH_XTASK_RECOVERY_READY", &ready),
        "start recovery-test worker",
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    let directory = loop {
        if let Ok(path) = fs::read_to_string(&ready) {
            break PathBuf::from(path);
        }
        assert!(
            worker
                .status("poll recovery-test worker")
                .unwrap()
                .is_none(),
            "recovery-test worker exited early"
        );
        assert!(Instant::now() < deadline, "recovery-test setup timed out");
        thread::sleep(Duration::from_millis(50));
    };
    worker.child().kill().unwrap();
    assert!(
        !worker
            .wait("wait for forced stop", Duration::from_secs(10), false)
            .unwrap()
            .success()
    );
    cleanup(&directory).unwrap();
    cleanup(&directory).unwrap();
    assert!(!directory.exists());
    assert!(!marker_path(&directory).exists());
}

#[test]
#[ignore = "requires Docker Compose"]
fn live_forced_stop_during_startup() {
    let control = Run::claim().unwrap();
    let directory = &control.directory;
    let mut worker = process::Process::start(
        test_worker("startup_worker").env("POUCH_XTASK_STARTUP_CONTROL", directory),
        "start provisioning-test worker",
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while !directory.join("paused").is_file() {
        assert!(
            worker
                .status("poll provisioning-test worker")
                .unwrap()
                .is_none()
        );
        assert!(
            Instant::now() < deadline,
            "Compose did not reach the provisioning gate"
        );
        thread::sleep(Duration::from_millis(25));
    }
    let run = PathBuf::from(fs::read_to_string(directory.join("run")).unwrap());
    worker.child().kill().unwrap();
    assert!(
        !worker
            .wait("wait for startup stop", Duration::from_secs(10), false)
            .unwrap()
            .success()
    );
    let blocked = cleanup(&run);
    fs::write(directory.join("resume"), "").unwrap();

    let deadline = Instant::now() + Duration::from_secs(120);
    while !directory.join("done").is_file() {
        assert!(
            Instant::now() < deadline,
            "orphaned Compose startup did not complete"
        );
        thread::sleep(Duration::from_millis(50));
    }
    let startup_status = fs::read_to_string(directory.join("done")).unwrap();
    let startup_log = fs::read_to_string(run.join(".compose.log")).unwrap();
    loop {
        match cleanup(&run) {
            Ok(()) => break,
            Err(error) if error.contains("run is still active") && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(25));
            }
            Err(error) => panic!("{error}"),
        }
    }
    cleanup(&run).unwrap();
    assert!(!run.exists());
    assert!(!marker_path(&run).exists());
    control.finish(Ok(())).unwrap();
    assert!(blocked.unwrap_err().contains("run is still active"));
    assert_eq!(startup_status, "0", "{startup_log}");
}

#[test]
#[ignore = "internal forced-start worker"]
fn startup_worker() {
    let control = PathBuf::from(env::var_os("POUCH_XTASK_STARTUP_CONTROL").expect("test control"));
    let run = Run::claim().unwrap();
    fs::write(
        control.join("run"),
        run.directory.to_string_lossy().as_bytes(),
    )
    .unwrap();
    #[cfg(unix)]
    run.pause_startup(
        test_worker("compose_worker")
            .env("POUCH_XTASK_STARTUP_CONTROL", &control)
            .env("POUCH_XTASK_STARTUP_RUN", &run.directory),
    )
    .unwrap();
    #[cfg(windows)]
    run.start(&["postgresql"]).unwrap();
    run.finish(Ok(())).unwrap();
}

#[test]
#[ignore = "internal Compose mutation fixture"]
#[cfg(unix)]
fn compose_worker() {
    let control = PathBuf::from(env::var_os("POUCH_XTASK_STARTUP_CONTROL").expect("test control"));
    let run = PathBuf::from(env::var_os("POUCH_XTASK_STARTUP_RUN").expect("run directory"));
    // This worker inherits the ownership lease through stdin from the same
    // mutation runner used in production. Launch the actual Docker client after
    // the Rust parent dies to prove cleanup cannot run during the mutation.
    pause_compose(&control);
    let status = super::compose::compose_command(&run)
        .unwrap()
        .args(["up", "--wait", "--wait-timeout", "90", "postgresql"])
        .status()
        .unwrap();
    publish_compose_status(&control, status);
    assert!(status.success());
}

pub(super) fn pause_compose(control: &Path) {
    fs::write(control.join("paused"), "").unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !control.join("resume").exists() {
        assert!(
            Instant::now() < deadline,
            "provisioning gate was never released"
        );
        thread::sleep(Duration::from_millis(25));
    }
}

pub(super) fn publish_compose_status(control: &Path, status: std::process::ExitStatus) {
    let pending = control.join("pending");
    fs::write(&pending, status.code().unwrap_or(-1).to_string()).unwrap();
    fs::rename(pending, control.join("done")).unwrap();
}

#[cfg(windows)]
#[test]
#[ignore = "internal Windows mutation worker"]
fn windows_mutation_worker() {
    let directory = PathBuf::from(env::var_os("POUCH_XTASK_MUTATION_DIR").unwrap());
    super::compose::mutation_worker(&directory).unwrap();
}

#[cfg(windows)]
#[test]
#[ignore = "requires Docker; models interrupted or failed Windows Job setup"]
fn live_windows_recovers_a_suspended_startup_worker() {
    use std::os::windows::process::CommandExt;

    let executable = PathBuf::from(
        env::var_os("POUCH_XTASK_TEST_BINARY").expect("run with cargo xtask db-test"),
    );
    let run = Run::claim().unwrap();
    let directory = run.directory.clone();
    let (mut command, token) = run.unlaunched_mutation(&executable, false).unwrap();
    // CREATE_SUSPENDED is the state left by failed Job assignment or death
    // before resumption. Keep that process alive throughout recovery.
    let mut suspended = command.creation_flags(0x0000_0004).spawn().unwrap();
    run.abandon();
    let recovered = cleanup(&directory);
    suspended.kill().unwrap();
    suspended.wait().unwrap();
    recovered.unwrap();
    assert!(!directory.exists());
    assert!(!marker_path(&directory).exists());
    let replay = captured(
        command.creation_flags(0),
        "replay retired Compose mutation",
        &token,
        30,
        false,
    )
    .unwrap();
    assert!(!replay.status.success());
    assert!(String::from_utf8_lossy(&replay.stderr).contains("retired before startup"));
}

#[cfg(windows)]
#[test]
#[ignore = "requires Docker; checks production worker resource ownership"]
fn live_windows_rejects_unowned_docker_resources() {
    let executable = PathBuf::from(
        env::var_os("POUCH_XTASK_TEST_BINARY").expect("run with cargo xtask db-test"),
    );
    let run = Run::claim().unwrap();
    let label = format!("com.docker.compose.project={}", run.project());
    let name = format!("{}-unowned", run.project());
    let (mut command, token) = run.unlaunched_mutation(&executable, true).unwrap();
    let id = docker(
        &[
            "network",
            "create",
            "--label",
            &label,
            "--label",
            "com.docker.compose.network=pouch-test",
            &name,
        ],
        "create ownership test network",
        false,
    )
    .unwrap();
    let rejected = captured(
        &mut command,
        "check Compose resource ownership",
        &token,
        30,
        false,
    );
    let replay = captured(
        &mut command,
        "replay consumed Compose authorization",
        &token,
        30,
        false,
    );
    let removed = docker(
        &["network", "rm", &id],
        "remove ownership test network",
        false,
    );
    run.finish(removed.map(|_| ())).unwrap();
    let rejected = rejected.unwrap();
    let replay = replay.unwrap();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("unexpected network ownership"));
    assert!(!replay.status.success());
    assert!(String::from_utf8_lossy(&replay.stderr).contains("invalid Compose mutation record"));
}

#[test]
#[ignore = "internal forced-stop worker"]
fn abandoned_worker() {
    let ready = env::var_os("POUCH_XTASK_RECOVERY_READY").expect("recovery-test path");
    let run = Run::claim().unwrap();
    run.start(&["postgresql"]).unwrap();
    let sqlite = SqliteFile::open(&run).unwrap();
    sqlite.check(&run).unwrap();
    engines::postgresql(&run, || {
        let ready = PathBuf::from(ready);
        let pending = ready.with_extension("pending");
        fs::write(&pending, run.directory.to_string_lossy().as_bytes()).unwrap();
        fs::rename(pending, ready).unwrap();
        loop {
            thread::park();
        }
    })
    .unwrap();
}
