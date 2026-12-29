use super::{GateResult, cargo};

pub(crate) fn run() -> GateResult {
    cargo(
        "test",
        &["test", "--locked", "--workspace", "--all-targets"],
    )
}
