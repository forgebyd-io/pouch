# ADR-0022: Workspace and Versioning Strategy

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-29 |

## Context

The approved ecosystem contains 16 crates that can be developed together and consumed independently. Cargo provides shared settings through explicit member inheritance and resolves dependencies across the workspace. Pouch needs to use these facilities while preserving the package boundaries and dependency directions defined by ARCH-0001.

## Decision Drivers

- Preserve separate query and migration adoption and the ability to compose capabilities under PRD-0001 NFR-001 and ARCH-0001.
- Keep PostgreSQL row policies authoritative, retain database-specific ownership, and attach Tokio only to the crates that need it. Follow ADR-0007 and ADR-0009 through ADR-0012 when adding edges or features.
- Centralize common settings while keeping each package's dependency selection and compatibility contract visible.

## Considered Alternatives

- Independent repositories or fully duplicated manifests give packages local control but make common validation and coordinated changes more costly.
- A workspace rooted in the unified `pouch` package offers convenient defaults for facade work. A virtual root gives every package the same workspace entry point and keeps the facade under `crates/` with its peers.
- Lockstep package versions simplify coordinated releases but tie unrelated crates to release decisions they did not require. Independent Semantic Versioning requires explicit review of cross-crate compatibility.

## Decision

- Use one virtual Cargo workspace with all 16 ARCH-0001 ecosystem packages under `crates/`, including `pouch` and `pouch-workflow`. List each member by its complete path relative to the workspace root in `[workspace].members`, such as `crates/pouch-query` and `crates/pouch-orm`. Wildcards such as `crates/*` are prohibited. Declare `resolver = "3"` in `[workspace]`. Inherit edition and MSRV as specified in ADR-0021.
- Put dependency sources and version requirements shared by members in `[workspace.dependencies]`. A member opts in with `workspace = true` in the applicable normal, build, development, or target-specific dependency table. Keep dependencies used by a single crate in that crate's manifest. Members own their optional dependency declarations and capability-specific feature selections. Keep the root feature list limited to features every inheriting use needs because member features are additive. If any inheriting use needs defaults disabled, set `default-features = false` in the root entry and let members opt in to the features they need. The Cargo 1.99 member-level override of workspace defaults is above the initial MSRV.
- Define shared lint settings under `[workspace.lints.rust]`, `[workspace.lints.rustdoc]`, and `[workspace.lints.clippy]`. Opt every member in using `[lints]` with `workspace = true`. Start with `unsafe_code = "deny"` for Rust, `broken_intra_doc_links = "deny"` for rustdoc, and `correctness = "deny"` for Clippy. The Rust Coding, Workspace, and Unsafe Rust standards will define additional lint levels and how approved exceptions are governed.
- Configure workspace build profiles exclusively in the root [Cargo.toml](../../Cargo.toml), with `[profile.dev]` followed by `[profile.release]` after the Rustdoc lint table. Set development optimization to 0 and enable debug information, debug assertions, integer overflow checks, and incremental compilation. Set release optimization to 3, disable debug information and debug assertions, enable integer overflow checks and Thin LTO, use 16 code generation units, keep panic unwinding, and disable incremental compilation. Declare each approved setting explicitly, including values that match Cargo defaults. Require reproducible benchmark evidence before adding profiles or package-specific overrides. Consumers choose build profiles in their own workspaces.
- Set an explicit `[package].version` in each ecosystem crate, starting at `0.1.0` for each M04 foundation. Version each crate independently using Semantic Versioning and review compatibility changes per crate. For example, a compatible fix to a `0.1.0` crate can become `0.1.1`, while an incompatible change to its pre-1.0 API requires a new compatibility line such as `0.2.0`. Coordinate changes across crates when their interfaces or declared dependency requirements require it. Keep member versions out of `[workspace.package]`.
- For internal dependencies intended to be published, specify a local `path` for workspace development and a compatible registry `version` requirement. Cargo checks the local package version against the requirement and rewrites the packaged manifest to use the registry requirement. Each dependency edge must follow ARCH-0001, including the direction from the facade to its capabilities and the ownership of orchestration by `pouch-workflow`.

## Rationale

A virtual workspace gives contributors a common build entry point and lockfile. An explicit member list makes roster changes visible in manifest review. Cargo's root manifest gives the workspace one canonical location for build policy. The development settings favor compilation speed and debugging. Release keeps integer overflow checks and panic unwinding, which preserves applicable destructor execution. Thin LTO balances cross-crate optimization with compilation cost, and 16 code generation units retain compilation parallelism. Release builds use optimization level 3 with incremental compilation disabled.

The owner approved this amendment and a one-time exception to the ADR lifecycle convention in [POUCH-00012](https://github.com/forgebyd-io/pouch/issues/12). The amendment preserves centralized workspace profile configuration and specifies the required release behavior.

Dependency inheritance centralizes requirements while each member chooses its edges. Resolver 3 prefers dependency versions compatible with declared Rust versions when resolving, but can choose an incompatible version if there is no compatible match. Individual builds and fresh consumer resolution therefore provide evidence beyond a workspace build. Per-crate versions let consumers track the contracts they use, including when a patch release affects only one capability.

## Consequences

- In M04, compare the explicit paths in `[workspace].members` and the workspace member names from `cargo metadata --no-deps --format-version 1` with the ARCH-0001 roster. Inspect manifests for the virtual root, resolver, version ownership, dependency inheritance where a dependency is shared, all three lint namespaces, and lint opt-in in every crate. Use ADR-0021's workspace and per-package checks on both toolchains. Exercise the documentation and Clippy lint settings with `cargo doc --workspace --no-deps` and `cargo clippy --workspace --all-targets` on the pinned toolchain.
- In M04, inspect both profile tables in the root manifest for the approved order and explicit settings. Verify that repository Cargo configuration and member manifests contain no duplicate profile declarations. Use verbose workspace builds for dev and release to confirm the effective compiler settings.
- In M04, inspect a representative individual dependency graph with `cargo tree -p <crate> -e normal,build,features`. Package a representative dependency-free member with `cargo package -p <crate>` and use the unpacked package as a path dependency in a fresh consumer at the MSRV. Check the normalized manifest for concrete package metadata and lint settings, and verify that the consumer resolves without the Pouch workspace root or its lockfile.
- As capability dependencies are introduced, verify fresh query-only and migration-only consumer graphs as well as the composed graph. A query-only consumer should resolve the required PostgreSQL and Tokio support without adopting the facade, migration, or workflow orchestration. Packaging a member with publishable sibling dependencies requires registry availability or a suitable staging registry. The Dependency, Workspace, and Versioning and Changelog standards will define broader checks and release procedures.

## References

- [POUCH-00005 — Establish Toolchain and Workspace Strategy](https://github.com/forgebyd-io/pouch/issues/5)
- [ROADMAP-0001 M03 Engineering Standards](../roadmaps/ROADMAP-0001-project-foundation.md#m03-engineering-standards) and [M04 Cargo Workspace Setup](../roadmaps/ROADMAP-0001-project-foundation.md#m04-cargo-workspace-setup)
- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md) and [ARCH-0001 Pouch Ecosystem Architecture](../architectures/ARCH-0001-pouch-ecosystem-architecture.md)
- [ADR-0007 Modular Ecosystem Architecture](ADR-0007-modular-ecosystem-architecture.md), [ADR-0009 Dependency Management](ADR-0009-dependency-management.md), [ADR-0010 RLS-First Architecture](ADR-0010-rls-first-architecture.md), [ADR-0011 Database Implementation Strategy](ADR-0011-database-implementation-strategy.md), and [ADR-0012 Async Runtime Strategy](ADR-0012-async-runtime-strategy.md)
- [ADR-0021 Rust Toolchain Strategy](ADR-0021-rust-toolchain-strategy.md)
- [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [resolver versions](https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions), and [dependency feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification)
- [Cargo build profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Cargo dependency specifications](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations), [package normalization](https://doc.rust-lang.org/cargo/commands/cargo-package.html), and [SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)
