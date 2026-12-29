use super::{GateResult, cargo};

pub(crate) fn run() -> GateResult {
    cargo("audit", &["deny", "--locked", "check", "--show-stats"])
}
