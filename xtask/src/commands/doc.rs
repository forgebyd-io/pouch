use super::{GateResult, cargo};

pub(crate) fn run() -> GateResult {
    cargo("doc", &["doc", "--locked", "--workspace", "--no-deps"])?;
    cargo("doc", &["test", "--locked", "--workspace", "--doc"])
}
