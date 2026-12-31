pub(crate) mod audit;
pub(crate) mod bench;
pub(crate) mod check;
pub(crate) mod ci;
pub(crate) mod db;
pub(crate) mod doc;
pub(crate) mod fmt;
pub(crate) mod lint;
pub(crate) mod platform;
pub(crate) mod test;

use std::process::{Command, ExitCode, ExitStatus};

const DEVELOPMENT_TOOLCHAIN: &str = "1.101.0";

pub(crate) type GateResult = Result<(), Failure>;

pub(crate) struct Failure {
    pub(crate) message: String,
    pub(crate) code: ExitCode,
}

fn describe_exit(status: ExitStatus) -> String {
    status
        .code()
        .map_or_else(|| status.to_string(), |code| format!("exit status: {code}"))
}

fn cargo(gate: &str, args: &[&str]) -> GateResult {
    cargo_on(gate, DEVELOPMENT_TOOLCHAIN, args)
}

fn cargo_on(gate: &str, toolchain: &str, args: &[&str]) -> GateResult {
    run_cargo(gate, toolchain, args, &mut Command::new("rustup"))
}

fn run_cargo(gate: &str, toolchain: &str, args: &[&str], command: &mut Command) -> GateResult {
    let invocation = format!("cargo +{toolchain} {}", args.join(" "));
    eprintln!("[{gate}] {invocation}");

    let status = command
        .args(["run", toolchain, "cargo"])
        .args(args)
        .status()
        .map_err(|error| Failure {
            message: format!("{gate} could not start {invocation} with rustup: {error}"),
            code: ExitCode::FAILURE,
        })?;

    if status.success() {
        return Ok(());
    }

    let code = status.code().and_then(|code| u8::try_from(code).ok());
    Err(Failure {
        message: format!(
            "{gate} failed while running {invocation} ({})",
            describe_exit(status)
        ),
        code: code.map_or(ExitCode::FAILURE, ExitCode::from),
    })
}
