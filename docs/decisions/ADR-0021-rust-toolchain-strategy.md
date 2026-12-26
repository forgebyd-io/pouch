# ADR-0021: Rust Toolchain Strategy

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Pouch needs a reproducible compiler and development tools for contributors and CI, and a declared compiler floor for packages that consumers build. This decision supplies the initial settings for the Cargo workspace and the compatibility policy for later engineering standards.

## Decision Drivers

- Keep crate consumption independent under PRD-0001 NFR-001 and C-04.
- Make contributor and CI checks reproducible across the supported development environments.
- Keep the supported compiler floor explicit and testable across source code, manifests, and required dependencies.

## Considered Alternatives

- Rust 2021 permits an older compiler floor but would start this new workspace on an earlier edition.
- A floating `stable` toolchain automatically picks up fixes and lint changes, which can change check results without a repository change. A beta or nightly pin would introduce a prerelease dependency into routine development.
- Using the development pin as the MSRV simplifies the build matrix and makes newer Rust and Cargo features available, at the cost of requiring every consumer to upgrade. Individual initial floors would allow more flexibility but complicate validation before the crates have distinct needs.

## Decision

- Use Rust edition `2024` for all ecosystem crates. Set `edition = "2024"` in `[workspace.package]` and inherit it explicitly in each member with `edition.workspace = true`.
- Pin the stable Rust `1.101.0` toolchain in the repository root's `rust-toolchain.toml` for contributor and CI work. Use the `minimal` profile and set `components = ["rustfmt", "clippy", "rust-src", "rust-analyzer"]`. Use this pin for formatting and Clippy checks.
- Check in `rust-analyzer.toml` at the Cargo workspace root for shared Rust Analyzer settings. The `rust-src` component supplies the matching standard library sources for editor analysis and navigation.
- Set the initial minimum supported Rust version (MSRV) to `1.85.0` for all 16 ecosystem crates. Set `rust-version = "1.85"` in `[workspace.package]` and inherit it with `rust-version.workspace = true`. Package code, manifests, required dependencies, and supported feature and target combinations must build at the declared floor. Repository-only tools introduced later may use the development pin if they stay outside the consumer dependency graph.
- Review development pin updates separately from MSRV changes. A proposed MSRV increase must justify the need, identify the affected crates and downstream impact, and update their declared floor and validation together. The Versioning and Changelog Standard will define how to communicate MSRV changes.

## Rationale

Rust 1.85.0 stabilized edition 2024, which interoperates with dependencies and consumers on other editions. It provides the earliest stable floor for the selected edition. Pinning Rust 1.101.0, released on 2026-12-24, fixes the compiler, Cargo, formatter, and Clippy versions used for development while allowing consumers to build with earlier supported compilers. The two versions make compiler compatibility testable independently of formatting and lint changes.

## Consequences

- M04 will verify that `rustc --version` and `cargo --version` resolve to `1.101.0` from the workspace root, that `rustup component list --installed` includes all four declared components, and that the workspace root contains a valid `rust-analyzer.toml`. Explicit rustup overrides can take precedence over the repository pin.
- M04 will verify the edition and MSRV of every member in `cargo metadata --no-deps --format-version 1`. It will run `cargo +1.101.0 check --workspace` and `cargo +1.85.0 check --workspace`, plus `check -p <crate>` for each of the 16 ecosystem crates with both toolchains. Run the checks against the same workspace lockfile with `--locked` once generated. The explicit MSRV check catches unsupported APIs, manifest features, and dependencies that a check on the pinned toolchain can miss.
- Later engineering standards will specify the supported feature and target matrix, pin and MSRV update checks, and required CI coverage as capabilities are added.

## References

- [POUCH-00005 — Establish Toolchain and Workspace Strategy](https://github.com/forgebyd-io/pouch/issues/5)
- [ROADMAP-0001 M03 Engineering Standards](../roadmaps/ROADMAP-0001-project-foundation.md#m03-engineering-standards) and [M04 Cargo Workspace Setup](../roadmaps/ROADMAP-0001-project-foundation.md#m04-cargo-workspace-setup)
- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md) and [ARCH-0001 Pouch Ecosystem Architecture](../architectures/ARCH-0001-pouch-ecosystem-architecture.md)
- [ADR-0022 Workspace and Versioning Strategy](ADR-0022-workspace-and-versioning-strategy.md)
- [Rust 1.85.0 and Rust 2024](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/), [Rust 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/), and [Rust Edition Guide](https://doc.rust-lang.org/edition-guide/editions/index.html)
- [Rustup toolchain overrides](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file) and [Cargo Rust version support](https://doc.rust-lang.org/cargo/reference/rust-version.html)
- [Rust Analyzer installation and standard library sources](https://rust-analyzer.github.io/book/installation.html) and [workspace configuration discovery in Rust 1.101.0](https://github.com/rust-lang/rust/blob/1.101.0/src/tools/rust-analyzer/crates/rust-analyzer/src/global_state.rs#L465-L497)
