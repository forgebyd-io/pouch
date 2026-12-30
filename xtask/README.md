# Pouch workspace commands

Run `cargo xtask` commands from the repository root on Linux, WSL, native Windows, or macOS. Install the pinned Rust toolchain and its components through rustup, install Rust 1.85.0 with `rustup toolchain install 1.85.0 --profile minimal`, and install cargo-deny 0.21.0 as described in [CONTRIBUTING.md](../CONTRIBUTING.md#local-tooling). The dependency audit requires access to current RustSec data.

| Command | Behavior |
| --- | --- |
| `cargo xtask fmt` | Check every member with Rustfmt using `rustfmt.toml`. Formatting checks leave source files intact. |
| `cargo xtask lint` | Run Clippy for all workspace targets with the shared lint levels and `clippy.toml`. |
| `cargo xtask check` | Check all targets for the workspace and each member separately on Rust 1.101.0 and 1.85.0 using the lockfile. |
| `cargo xtask test` | Run the workspace's unit and integration tests and other test targets using the lockfile. |
| `cargo xtask doc` | Build workspace rustdoc with shared link lints and run library doctests using the lockfile. |
| `cargo xtask audit` | Run cargo-deny online on the locked graph using `deny.toml`, including advisories, licenses, bans, and sources. |
| `cargo xtask ci` | Run formatting, lint, compilation, tests, documentation, and audit in order. Execution stops at the first failing gate. |
| `cargo xtask db-smoke` | Start a disposable Compose project and run PostgreSQL, MySQL, and SQLite infrastructure smoke checks. |
| `cargo xtask db-test` | Run the opt-in Rust lifecycle tests against the real engines. |
| `cargo xtask db-cleanup <RUN_DIRECTORY>` | Recover the Docker and filesystem resources of one abandoned owned run. |

Use `cargo xtask --help` for the command list or `cargo xtask <command> --help` for a command summary. Both accept `-h`. Workspace quality commands use fixed workspace-wide settings. Invalid input exits with status 2. Help and successful checks exit with status 0. A failed check reports the gate and Cargo invocation and forwards the subprocess's exit code when available. Failure to launch a process or obtain its exit code returns status 1.

The database commands require local Docker and the native SQLite CLI. See the [database testing guide](../.docker/README.md) for setup, fixtures, and recovery, including [SQLite CLI installation commands](../.docker/README.md#install-the-sqlite-cli). The ordinary workspace commands run without database services. Record affected feature and target checks and any required packaging or fresh-consumer evidence under the [Workspace Standard](../docs/standards/STD-0011-workspace-standard.md). Update the standalone package list in [check.rs](src/commands/check.rs) when adding or removing a workspace member. Follow the [Dependency Standard](../docs/standards/STD-0012-dependency-standard.md) for audit evidence and coverage beyond cargo-deny. Generate changelog previews with the [existing contributor workflow](../CONTRIBUTING.md#changelog-previews).
