use super::{GateResult, cargo};

pub(crate) fn run() -> GateResult {
    cargo(
        "lint",
        &["clippy", "--locked", "--workspace", "--all-targets"],
    )
}
