# STD-0012: Dependency Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines how Pouch selects dependencies, checks their resolved security and licensing properties, and keeps them usable by independent crate consumers.

## Goals

Reuse established general-purpose libraries where justified. Keep each crate's dependency graph limited to its capabilities and verify the obligations that come with the code Pouch builds, links, ships, or requires consumers to resolve.

## Non-Goals

Cargo workspace layout, audit tooling and configuration, CI scheduling, and SQLite linking and packaging design.

## Scope

Pouch crates and repository tooling. Applies to direct and transitive Rust and native dependencies, including optional, target-specific, build, and development dependencies and vendored code.

## Terminology

The resolved graph consists of the versions, sources, features, and dependency paths selected for a supported build or consumer configuration. A native dependency is third-party code compiled, linked, loaded, or required by a Pouch component or tool outside Cargo's Rust package graph.

## Standards

- **Selection.** For each added dependency or materially changed dependency use, the change record MUST identify the consuming crate, purpose, dependency kind, source and version requirement, requested features, and alternatives considered, including existing project and standard-library capabilities. Justify the choice in order of security, correctness, performance, maintainability, and developer experience. Review maintenance and advisory history, source provenance, added transitive dependencies, and build-time code execution, including build scripts and procedural macros. For routine updates with unchanged use, review the version and resolved graph diff, upstream changes, and any new risks or obligations.
- **Ownership and compatibility.** Evaluate each dependency against [ADR-0008](../decisions/ADR-0008-native-database-drivers.md) and [ADR-0009](../decisions/ADR-0009-dependency-management.md). Pouch MUST own PostgreSQL and MySQL wire protocols and database-specific functionality. Direct integration with the SQLite C engine is permitted under ADR-0008 and the [Unsafe Rust Standard](STD-0014-unsafe-rust-standard.md). Dependency selection MUST preserve crate independence and Tokio-first async operation. Apply [STD-0011](STD-0011-workspace-standard.md) for manifest placement, feature selection, supported configurations, MSRV, and standalone verification. Review the resolved graph for each affected supported configuration and justify any added dependencies or enabled features.
- **Advisories.** Check the resolved graph against current RustSec advisories before integrating changes to dependency requirements, features, sources, or resolution, including automated updates. Check native or other uncovered dependencies against relevant upstream advisories, vendor security notices, or release records for the versions and sources in use. Maintainers MUST document the audit cadence, repeat checks on that cadence, and recheck affected configurations on notification of a relevant advisory. Audit evidence MUST identify the graph or native version range checked, sources, date, findings, and disposition. An unavailable or stale check MUST be resolved before passing the gate.
- **Remediation.** For each finding, record the affected versions, paths or native configurations, exposure, severity, responsible maintainer, and remediation. Review maintenance-related advisories for continued suitability. A vulnerability that affects a supported configuration MUST block integration of an affected dependency change until the dependency is upgraded, replaced, removed, or covered by an approved temporary exception. For an already integrated vulnerability, track remediation and prioritize it according to severity and exposure. Record evidence for any finding classified as inapplicable. Follow private handling under the [Security Standard](STD-0013-security-standard.md) when the finding exposes a non-public vulnerability.
- **Licensing.** Before integration, verify license terms and applicable obligations for each changed resolved component, including transitives, native code, and vendored files. Use the package's SPDX expression where available and reconcile missing, ambiguous, or conflicting metadata with the actual upstream terms. Record the license option selected for an `OR` expression, all obligations for an `AND` expression, and any applicable `WITH` exception. Verify obligations for the intended use and distribution, including linkage, notices, attribution, and source obligations. Preserve Pouch's [MIT or Apache-2.0 licensing choice](../../README.md#license) for Pouch code and honor separate dependency terms. Unknown terms or terms incompatible with the intended use or distribution MUST block integration.

## Exceptions

A temporary vulnerability exception requires recorded project owner approval before integration. It MUST identify the exact advisory and affected package versions and configurations, explain residual exposure and why remediation cannot be completed before integration, specify compensating controls and evidence, assign an owner and remediation deadline, and expire on a stated date. Reassess it on a change in exposure or dependency and resolve or reapprove it before expiration. An expired exception fails the gate. Exceptions cannot authorize unknown or incompatible license terms or override accepted architecture.

## Enforcement

- Reviewers MUST check the dependency rationale against manifest and resolution changes, compare affected standalone and workspace graphs, and verify the applicable workspace compatibility evidence. Include build, development, optional, target-specific, and native dependencies where present.
- Before integration of dependency changes, reviewers MUST verify advisory and license evidence and any applicable exception. Missing checks, unresolved license findings, and applicable vulnerabilities without an approved exception block integration. Record evidence from equivalent manual checks where automated coverage is absent.
- The dependency audit tooling planned in [ROADMAP-0001 M05](../roadmaps/ROADMAP-0001-project-foundation.md#m05-development-tooling) MUST fail on unresolved violations within its coverage. Record coverage gaps and the checks used to cover them.

## References

- [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md), crate boundaries and dependency directions.
- [ADR-0012](../decisions/ADR-0012-async-runtime-strategy.md), Tokio-first runtime constraints.
- [Cargo manifest format](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields) and [dependency graph inspection](https://doc.rust-lang.org/cargo/commands/cargo-tree.html).
- [RustSec Advisory Database](https://github.com/RustSec/advisory-db) and [SQLite release history](https://www.sqlite.org/changes.html).
- [SPDX license expressions](https://spdx.github.io/spdx-spec/v2.3.1/SPDX-license-expressions/) and [SQLite copyright and licensing](https://www.sqlite.org/copyright.html).
