use super::{GateResult, cargo};

pub(crate) fn run() -> GateResult {
    cargo("fmt", &["fmt", "--all", "--", "--check"])
}
