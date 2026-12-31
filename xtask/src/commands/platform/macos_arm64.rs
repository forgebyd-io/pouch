//! Compile and link Apple Silicon artifacts without running them.

use crate::commands::{GateResult, cargo, check};

const TARGET: &[&str] = &["--target", "aarch64-apple-darwin"];

pub(crate) fn run() -> GateResult {
    check::run_with_target(TARGET)?;
    for args in [
        &["clippy", "--locked", "--workspace", "--all-targets"][..],
        &[
            "test",
            "--locked",
            "--workspace",
            "--all-targets",
            "--no-run",
        ],
        &["bench", "--locked", "--workspace", "--benches", "--no-run"],
    ] {
        cargo("platform check macos-arm64", &[args, TARGET].concat())?;
    }
    Ok(())
}
