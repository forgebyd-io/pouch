use super::{GateResult, audit, check, doc, fmt, lint, test};

pub(crate) fn run() -> GateResult {
    fmt::run()?;
    lint::run()?;
    check::run()?;
    test::run()?;
    doc::run()?;
    audit::run()
}
