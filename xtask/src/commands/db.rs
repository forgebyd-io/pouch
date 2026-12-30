//! Disposable database infrastructure smoke commands.

mod compose;
mod engines;
mod platform;
mod process;

#[cfg(test)]
mod tests;

use std::{path::Path, process::ExitCode};

#[cfg(unix)]
use super::cargo;
use super::{Failure, GateResult};
use compose::Run;

type DbResult<T = ()> = Result<T, String>;

fn report(result: DbResult) -> GateResult {
    result.map_err(|message| Failure {
        message,
        code: ExitCode::FAILURE,
    })
}

pub(crate) fn smoke() -> GateResult {
    report(smoke_run())
}

fn smoke_run() -> DbResult {
    process::install_signals()?;
    let sqlite_version = engines::sqlite_version()?;
    let run = Run::claim()?;
    let result = (|| {
        run.start(&["postgresql", "mysql"])?;
        engines::postgresql(&run, || Ok(()))?;
        engines::mysql(&run)?;
        engines::sqlite(&run, &sqlite_version)
    })();
    run.finish(result)
}

pub(crate) fn test() -> GateResult {
    let args = [
        "test",
        "--locked",
        "-p",
        "xtask",
        "commands::db::tests::live",
        "--",
        "--ignored",
        "--nocapture",
        "--test-threads=1",
    ];
    #[cfg(unix)]
    return cargo("db-test", &args);
    #[cfg(windows)]
    {
        let executable = match std::env::current_exe() {
            Ok(path) => path,
            Err(error) => return report(Err(format!("locate xtask for db-test: {error}"))),
        };
        super::run_cargo(
            "db-test",
            super::DEVELOPMENT_TOOLCHAIN,
            &args,
            std::process::Command::new("rustup").env("POUCH_XTASK_TEST_BINARY", executable),
        )
    }
}

pub(crate) fn cleanup(directory: &Path) -> GateResult {
    report(process::install_signals().and_then(|()| compose::cleanup(directory)))
}

#[cfg(windows)]
pub(crate) fn compose_worker(args: &[std::ffi::OsString]) -> GateResult {
    let [directory] = args else {
        return report(Err("invalid Compose mutation worker arguments".into()));
    };
    report(compose::mutation_worker(Path::new(directory)))
}

fn expect(actual: &str, expected: &str, context: &str) -> DbResult {
    if actual != expected {
        return Err(format!("{context}: expected {expected:?}, got {actual:?}"));
    }
    Ok(())
}

fn with_cleanup(result: DbResult, cleanup: DbResult, context: &str) -> DbResult {
    match (result, cleanup) {
        (Err(original), Err(cleanup)) => Err(format!("{original}\n{context} failed: {cleanup}")),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(cleanup)) => Err(format!("{context} failed: {cleanup}")),
        (Ok(()), Ok(())) => Ok(()),
    }
}
