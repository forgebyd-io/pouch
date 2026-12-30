//! Acquire the mutation lease after Windows has started the Job's worker.

use std::{
    env, fs,
    fs::File,
    io::{self, Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
};

use super::{
    DbResult, Mutation, compose_command, daemon_id, marker_path, nonce, open_marker, owner_record,
    read_owner, resources, validate_directory, verify_resources,
};
use crate::commands::db::platform::require_active_marker;

const LEASE: &str = ".compose-lease";

pub(super) fn retire(directory: &Path) -> DbResult {
    let path = directory.join(LEASE);
    if let Some(_lease) = open_marker(&path, false)? {
        // Invalidate any worker that was created but never reached its entry point.
        fs::remove_file(&path).map_err(|error| format!("retire Compose lease: {error}"))?;
    }
    Ok(())
}

pub(super) fn prepare(directory: &Path, marker: &File, mutation: Mutation<'_>) -> DbResult<String> {
    retire(directory)?;
    let token = nonce()?;
    let operation = match mutation {
        Mutation::Up(["postgresql"]) => "postgresql",
        Mutation::Up(["postgresql", "mysql"]) => "servers",
        Mutation::Down => "down",
        Mutation::Up(_) => return Err("unknown Compose startup selection".into()),
    };
    let owner = read_owner(directory, marker)?;
    let mut lease = open_marker(&directory.join(LEASE), true)?
        .ok_or_else(|| "could not reserve Compose mutation".to_owned())?;
    let record = format!("{token}\n{operation}\n{owner}");
    lease
        .write_all(record.as_bytes())
        .and_then(|()| lease.sync_all())
        .map_err(|error| format!("record Compose mutation: {error}"))?;
    Ok(token)
}

pub(super) fn command(executable: &Path, directory: &Path) -> Command {
    // Do not inherit the session or mutation lease into this process. The
    // Job setup can fail before its suspended entry point is resumed.
    let mut command = Command::new(executable);
    command.arg("--pouch-compose-worker").arg(directory);
    command
}

pub(super) fn launch(directory: &Path) -> DbResult<Command> {
    let executable = env::current_exe().map_err(|error| error.to_string())?;
    #[cfg(not(test))]
    return Ok(command(&executable, directory));
    #[cfg(test)]
    {
        let mut command =
            crate::commands::db::tests::test_worker_command(executable, "windows_mutation_worker");
        command.env("POUCH_XTASK_MUTATION_DIR", directory);
        Ok(command)
    }
}

pub(in crate::commands::db) fn authorize(child: &mut Child, token: &str) -> DbResult {
    // The anonymous pipe carries one short token, after the Job has started.
    // A suspended worker can only inherit a pipe reader, never the lease.
    child
        .stdin
        .take()
        .ok_or_else(|| "missing Compose authorization pipe".to_owned())?
        .write_all(token.as_bytes())
        .map_err(|error| format!("authorize Compose worker: {error}"))
}

pub(in crate::commands::db) fn worker(directory: &Path) -> DbResult {
    let mut token = [0; 32];
    io::stdin()
        .read_exact(&mut token)
        .map_err(|error| format!("read Compose authorization: {error}"))?;
    validate_directory(directory)?;
    let lease = open_marker(&directory.join(LEASE), false)?
        .ok_or_else(|| "Compose mutation was retired before startup".to_owned())?;
    let mut contents = String::new();
    (&lease)
        .take(8192)
        .read_to_string(&mut contents)
        .map_err(|error| format!("read Compose mutation: {error}"))?;
    let Some((expected, details)) = contents.split_once('\n') else {
        return Err("invalid Compose mutation record".into());
    };
    if token != expected.as_bytes() {
        return Err("stale Compose mutation token".into());
    }
    require_active_marker(&marker_path(directory))?;
    lease
        .set_len(0)
        .and_then(|()| lease.sync_all())
        .map_err(|error| format!("consume Compose mutation authorization: {error}"))?;
    let Some((operation, recorded_owner)) = details.split_once('\n') else {
        return Err("missing Compose mutation owner".into());
    };
    if recorded_owner != owner_record(directory, &daemon_id(false)?)? {
        return Err("Compose mutation belongs to another checkout or Docker daemon".into());
    }
    let mutation = match operation {
        "postgresql" => Mutation::Up(&["postgresql"]),
        "servers" => Mutation::Up(&["postgresql", "mysql"]),
        "down" => Mutation::Down,
        _ => return Err("unknown Compose mutation".into()),
    };
    if matches!(mutation, Mutation::Down) {
        // A mutation record is not proof of Docker resource ownership. Check
        // actual resources immediately before invoking destructive Compose.
        let containers = resources(directory, &["ps", "-a"])?;
        let networks = resources(directory, &["network", "ls"])?;
        verify_resources(directory, &containers, &networks)?;
    }

    #[cfg(test)]
    let control = if matches!(mutation, Mutation::Up(_)) {
        env::var_os("POUCH_XTASK_STARTUP_CONTROL").map(std::path::PathBuf::from)
    } else {
        None
    };
    #[cfg(test)]
    if let Some(control) = &control {
        crate::commands::db::tests::pause_compose(control);
    }

    // Spawn normally inside the already-assigned Job. Docker can inherit this
    // lease without the suspended-child window at the outer Job setup boundary.
    let status = compose_command(directory)?
        .args(mutation.args())
        .stdin(Stdio::from(lease))
        .status()
        .map_err(|error| format!("run Compose mutation: {error}"))?;
    #[cfg(test)]
    if let Some(control) = &control {
        crate::commands::db::tests::publish_compose_status(control, status);
    }
    if !status.success() {
        return Err(format!(
            "Compose mutation: {}",
            crate::commands::describe_exit(status)
        ));
    }
    Ok(())
}
