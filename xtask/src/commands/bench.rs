use super::{GateResult, cargo};

pub(crate) fn run() -> GateResult {
    cargo(
        "bench",
        &[
            "bench",
            "--locked",
            "-p",
            "pouch-core",
            "--bench",
            "baseline",
        ],
    )
}
