use super::{DEVELOPMENT_TOOLCHAIN, GateResult, cargo_on};

const MSRV: &str = "1.85.0";

// Check the approved workspace roster one package at a time to expose feature unification.
const PACKAGES: [&str; 17] = [
    "pouch",
    "pouch-cli",
    "pouch-codegen",
    "pouch-core",
    "pouch-derive",
    "pouch-introspect",
    "pouch-migrate",
    "pouch-mock",
    "pouch-mysql",
    "pouch-orm",
    "pouch-pgsql",
    "pouch-pool",
    "pouch-query",
    "pouch-sqlite",
    "pouch-telemetry",
    "pouch-workflow",
    "xtask",
];

pub(crate) fn run() -> GateResult {
    run_with_target(&[])
}

pub(super) fn run_with_target(target: &[&str]) -> GateResult {
    for toolchain in [DEVELOPMENT_TOOLCHAIN, MSRV] {
        cargo_on(
            "check",
            toolchain,
            &[
                &["check", "--locked", "--workspace", "--all-targets"],
                target,
            ]
            .concat(),
        )?;
        for package in PACKAGES {
            cargo_on(
                "check",
                toolchain,
                &[
                    &["check", "--locked", "-p", package, "--all-targets"],
                    target,
                ]
                .concat(),
            )?;
        }
    }
    Ok(())
}
