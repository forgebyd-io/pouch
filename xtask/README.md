# Pouch workspace commands

Run `cargo xtask` commands from the repository root on Linux, WSL, native Windows, or macOS. Install the pinned Rust toolchain and its components through rustup, install Rust 1.85.0 with `rustup toolchain install 1.85.0 --profile minimal`, and install cargo-deny 0.21.0 as described in [CONTRIBUTING.md](../CONTRIBUTING.md#local-tooling). The dependency audit requires access to current RustSec data.

| Command | Behavior |
| --- | --- |
| `cargo xtask fmt` | Check every member with Rustfmt using `rustfmt.toml`. Formatting checks leave source files intact. |
| `cargo xtask lint` | Run Clippy for all workspace targets with the shared lint levels and `clippy.toml`. |
| `cargo xtask check` | Check all targets for the workspace and each member separately on Rust 1.101.0 and 1.85.0 using the lockfile. |
| `cargo xtask platform check macos-arm64` | Check the Apple Silicon workspace and individual packages with both Rust pins, run Clippy, build and link tests, and build benchmarks without executing them. Requires Xcode and the `aarch64-apple-darwin` standard libraries for both pins. |
| `cargo xtask test` | Run the workspace's unit and integration tests and other test targets using the lockfile. |
| `cargo xtask doc` | Build workspace rustdoc with shared link lints and run library doctests using the lockfile. |
| `cargo xtask audit` | Run cargo-deny online on the locked graph using `deny.toml`, including advisories, licenses, bans, and sources. |
| `cargo xtask ci` | Run formatting, lint, compilation, tests, documentation, and audit in order. Execution stops at the first failing gate. |
| `cargo xtask bench` | Run the `pouch-core` benchmark infrastructure smoke on the development pin with the workspace lockfile. |
| `cargo xtask db-smoke` | Start a disposable Compose project and run PostgreSQL, MySQL, and SQLite infrastructure smoke checks. |
| `cargo xtask db-test` | Run the opt-in Rust lifecycle tests against the real engines. |
| `cargo xtask db-cleanup <RUN_DIRECTORY>` | Recover the Docker and filesystem resources of one abandoned owned run. |

Use `cargo xtask --help` for the command list or `cargo xtask <command> --help` for a command summary. Both accept `-h`. Workspace quality commands use fixed workspace-wide settings. Invalid input exits with status 2. Help and successful checks exit with status 0. A failed check reports the gate and Cargo invocation and forwards the subprocess's exit code when available. Failure to launch a process or obtain its exit code returns status 1.

The database commands require local Docker and the native SQLite CLI. See the [database testing guide](../.docker/README.md) for setup, fixtures, and recovery, including [SQLite CLI installation commands](../.docker/README.md#install-the-sqlite-cli). The ordinary workspace commands run without database services. Record affected feature and target checks and any required packaging or fresh-consumer evidence under the [Workspace Standard](../docs/standards/STD-0011-workspace-standard.md). Update the standalone package list in [check.rs](src/commands/check.rs) when adding or removing a workspace member. Follow the [Dependency Standard](../docs/standards/STD-0012-dependency-standard.md) for audit evidence and coverage beyond cargo-deny. Generate changelog previews with the [existing contributor workflow](../CONTRIBUTING.md#changelog-previews).

## Benchmarks

Benchmarks live in each product crate's `benches/` directory. Each directory keeps a `.gitkeep` placeholder. The sole target is [`pouch-core/benches/baseline.rs`](../crates/pouch-core/benches/baseline.rs). It verifies benchmark discovery, sampling, and reporting. Its results describe synthetic byte summation and cannot establish production performance.

Run either command from the workspace root. The benchmark runs locally with no database or network access needed once Cargo dependencies are cached.

```sh
cargo xtask bench
cargo bench -p pouch-core --bench baseline
```

Use the direct command for Criterion options. For example, list the workloads or shorten a smoke run with the following commands.

```sh
cargo bench --locked -p pouch-core --bench baseline -- --list
cargo bench --locked -p pouch-core --bench baseline -- --warm-up-time 1 --measurement-time 2 --sample-size 20
```

Criterion measures `baseline/byte_sum/64`, `baseline/byte_sum/1024`, and `baseline/byte_sum/16384`. The inputs are 64 B, 1 KiB, and 16 KiB of a repeating 0–255 byte ramp. Input allocation, initialization, and checking the expected sum happen before timing. Warmup and samples repeatedly read the same immutable buffer with no cache flush or reset. The timed iteration sums the bytes and keeps the input and result opaque to the optimizer.

The default harness uses a 3-second warmup, a 5-second target measurement, and 100 samples per workload. Plotters renders local HTML and SVG reports. Open `target/criterion/report/index.html` under the Cargo target directory and retain each workload's `new/sample.json` and `new/estimates.json` alongside the report. The terminal and HTML show estimated latency per iteration and byte throughput derived from the input size and latency. Check the confidence intervals, sample variation, and outliers before interpreting a difference.

For a repeatability check, set `CRITERION_HOME` to a fresh absolute output path for each run and keep both directories and terminal outputs. Use the same revision and lockfile, Rust toolchain, Cargo bench profile and features, harness flags, and host conditions. Record the exact commands, relevant environment variables, Criterion version and renderer, workload and cache policy, OS and kernel, CPU and resource limits, warmup and measurement settings, sample count, and variability. Run on an idle host without other builds, tests, or benchmarks. With the dependency cache populated, `CARGO_NET_OFFLINE=true` also keeps Cargo in offline mode.
