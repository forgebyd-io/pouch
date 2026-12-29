# STD-0011: Workspace Standard

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-29 |

## Overview

Defines the manifest, toolchain, and build verification requirements for the Cargo workspace and independently consumable packages.

## Goals

Keep local builds reproducible and verify that consumers can build each crate at its declared Rust floor with the capabilities they select.

## Non-Goals

Workspace initialization, tooling and CI implementation, dependency approval and auditing, and release execution.

## Scope

Workspace root files, ecosystem member manifests, package dependency edges, build configuration, and workspace and consumer verification. Repository-only Cargo tools are subject to the applicable workspace rules.

## Terminology

The development pin is the stable toolchain used for project development and CI. The minimum supported Rust version (MSRV) is the compiler floor declared by each ecosystem package. A fresh consumer is a separate Cargo project resolving dependencies without the Pouch workspace lockfile, settings, or other selected members.

## Standards

- **Layout.** The root MUST be a virtual Cargo workspace with explicit relative member paths and resolver `"3"` under [ADR-0022](../decisions/ADR-0022-workspace-and-versioning-strategy.md). Ecosystem packages MUST live under `crates/` and match the [ARCH-0001 roster](../architectures/ARCH-0001-pouch-ecosystem-architecture.md#component-responsibilities). A member's shipped sources and build inputs MUST be available from its package and declared dependencies. Repository-only tooling MUST remain outside consumer dependency graphs.
- **Toolchain and profiles.** Follow [ADR-0021](../decisions/ADR-0021-rust-toolchain-strategy.md) for the development pin, required components, and Rust Analyzer configuration. Ecosystem members MUST explicitly inherit the workspace edition and MSRV. The initial edition is 2024, the development pin is 1.101.0, and the MSRV is 1.85.0. Workspace build profiles MUST be declared exclusively in the root `Cargo.toml` and follow ADR-0022 and the ordered configuration approved in [POUCH-00012](https://github.com/forgebyd-io/pouch/issues/12). Do not duplicate the tables in Cargo configuration or member manifests. Additional profiles and package-specific overrides require reproducible benchmark evidence. Member manifests MUST keep explicit version ownership local under ADR-0022.
- **Dependencies.** Shared dependency requirements MUST use `[workspace.dependencies]` and explicit inheritance in the appropriate member dependency table. For shared entries, verify the inherited features as well as the member's additional features. Set disabled defaults at the root when any inheriting use needs them disabled and keep optionality at member sites, as specified by ADR-0022. Keep single-member dependencies local. Publishable internal dependencies MUST carry a local path and a compatible registry version under ADR-0022.
- **Graph boundaries.** Normal, build, development, and target-specific dependency declarations MUST use their applicable Cargo tables. Verify permitted ecosystem directions against ARCH-0001 and dependency selection against [ADR-0009](../decisions/ADR-0009-dependency-management.md). Development dependencies MUST NOT supply features required by the consumer build. Optional capabilities and runtime integrations MUST be enabled only where a selected feature or operation needs them. For example, a workspace check that happens to unify a Tokio feature from another member cannot substitute for checking a standalone package.
- **Shared lints.** The root MUST set `workspace.lints.rust.unsafe_code`, `workspace.lints.rustdoc.broken_intra_doc_links`, and `workspace.lints.clippy.correctness` to `deny` under ADR-0022. Each member MUST opt in with `[lints]` and `workspace = true`. Source-level lint exceptions follow the owning standard. The Rust Coding Standard governs Rust and Clippy checks, and the Code Documentation Standard governs documentation checks.
- **Compatibility coverage.** Record each member's supported targets and feature combinations as support is introduced or changed. Verification MUST include the default build, the no-default-features build where supported, and each supported optional capability in isolation where selectable. Check supported combinations affected by the change, including all features where that combination is supported, on applicable targets. Package code, manifests, and required dependencies MUST build at the declared floor. Keep standalone verification separate from multi-package checks to expose unintended feature unification.

## Exceptions

Repository-only tools MAY use the development pin as their compiler floor under ADR-0021 if they remain outside the consumer graph. Any exception requiring a change to the accepted toolchain or workspace strategy requires owner approval under [AGENTS.md](../../AGENTS.md).

## Enforcement

- Inspect root and member manifests and compare `cargo metadata --no-deps --format-version 1` with the approved member roster, edition, and MSRV. Check lint tables, opt-in, dependency inheritance, profile configuration, and independent versions in the manifests. After workspace or toolchain setup changes, verify the actual toolchain and installed components from the root, validate the analyzer configuration, and verify the root manifest profile order and values, absence of duplicate declarations, and effective settings in verbose dev and release builds.
- Run `cargo check --workspace` and separate `cargo check -p <crate>` invocations on both the development pin and declared MSRV, using the same workspace lockfile with `--locked` once generated. For affected targets and feature selections, add the corresponding `--target`, `--no-default-features`, or `--features` options to the per-package checks. Compile applicable package targets as needed to verify their support. Preserve the repository-only tool exception when selecting MSRV checks.
- Inspect selected graphs with `cargo tree -p <crate> -e normal,build,features` or equivalent metadata and verify target, development, and feature declarations separately. For changes affecting independent consumption, check affected fresh consumer builds and inspect their resolved graphs at the MSRV. A query-only consumer MUST be able to use PostgreSQL execution without the facade, migration, or workflow. A migration-only consumer MUST be able to use PostgreSQL migration without the facade, query capability, or workflow. Check affected composed graphs when composition changes.
- For changes to package layout or publishable dependency declarations, verify packaging and inspect the normalized manifest and included sources. Use `cargo package -p <crate>` when registry dependencies are resolvable, then build a fresh consumer against the unpacked package at the MSRV. For unpublished sibling dependencies, use the applicable staged registry setup and record missing registry access as a validation blocker when it prevents a required package verification. M04 uses a representative dependency-free member to validate initial packaging.

## References

- [PRD-0001](../requirements/PRD-0001-pouch-ecosystem-requirements.md), NFR-001, NFR-003, and C-04.
- [ADR-0012](../decisions/ADR-0012-async-runtime-strategy.md), runtime dependency ownership.
- [M04 Cargo Workspace Setup](../roadmaps/ROADMAP-0001-project-foundation.md#m04-cargo-workspace-setup) and [M05 Development Tooling](../roadmaps/ROADMAP-0001-project-foundation.md#m05-development-tooling), implementation ownership.
- [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [resolver](https://doc.rust-lang.org/cargo/reference/resolver.html), and [Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html).
- [Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html), [metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html), and [package](https://doc.rust-lang.org/cargo/commands/cargo-package.html).
