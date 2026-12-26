# STD-0008: Public API Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines design and compatibility requirements for Rust interfaces that consumers use directly or through the Pouch facade.

## Goals

Support independent crate adoption and composition through small, predictable interfaces.

## Non-Goals

Concrete component API designs, command-line syntax, release procedures, and changelog classification.

## Scope

Externally usable Rust items, re-exports, public trait implementations, macro input and generated interfaces, Cargo features, and caller-visible behavior.

## Terminology

A public contract consists of the externally usable surface and its documented behavior and guarantees. A public dependency type is a type owned by another crate that consumers interact with through that contract.

## Standards

- **Visibility.** Items and fields MUST have the narrowest visibility that serves their intended consumers. Externally reachable items, including facade re-exports, MUST have a documented consumer purpose. Public construction and mutation MUST preserve type invariants. For example, keep a validated value's representation private when arbitrary field assignment would invalidate it.
- **Contract ownership.** Public APIs MUST follow the component and dependency boundaries in [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md). Preserve direct capability entry points when the facade exposes them. Keep shared contracts in `pouch-core` limited to cross-crate needs. Keep engine-specific types and behavior with the owning driver. The facade MUST preserve the contract of APIs it re-exports, and workflow orchestration belongs to `pouch-workflow`.
- **Boundary types.** Public signatures MUST express caller-relevant distinctions through types or documented contracts, including ownership and fallibility. New public traits MUST identify the consumer extension point or approved shared boundary, which party can implement the trait, and the invariants implementors must preserve. Public dependency types MUST have a justified role and count in compatibility review. Add generic bounds only where the contract requires them.
- **Features.** Each exposed feature MUST have a documented purpose and identify its implied features and behavior. Enabling a feature MUST preserve the existing contract of APIs available without it. Gate optional integrations at the owning boundary. New or changed defaults MUST be reviewed for consumer graph and compatibility impact under the [Workspace Standard](STD-0011-workspace-standard.md).
- **Behavior.** Public APIs MUST preserve the applicable access and runtime contracts in ARCH-0001. Document any caller requirements for Tokio, cancellation and partial effects where relevant, and operation-specific access privileges. Use the [Error Handling Standard](STD-0009-error-handling-standard.md) for fallibility and the [Code Documentation Standard](STD-0010-code-documentation-standard.md) for presenting contracts.
- **Compatibility.** Review each affected crate independently under [ADR-0022](../decisions/ADR-0022-workspace-and-versioning-strategy.md). Compare with the previous supported contract when one exists. Review paths, signatures, trait obligations and implementations, promised auto traits, exhaustive matching and construction, macro syntax and expansion, features and defaults, and documented behavior as applicable. An incompatible change MUST identify affected consumers and the intended compatibility line. Release execution and changelog requirements belong to the Versioning and Changelog Standard.

## Exceptions

Not applicable.

## Enforcement

- Review affected Rust visibility and re-exports with generated documentation and external consumer code. For new or changed contracts, compile a consumer that uses the intended imports, feature selection, and representative call or macro expansion. For facade or feature changes, verify both direct consumption and the affected composed entry point.
- Record the baseline, affected public surface, compatibility determination, and supporting evidence for each changed crate. Exercise changed behavior at the public boundary, including affected failure outcomes. For example, if callers could exhaustively match an exported enum, adding a variant requires an incompatible-change review even if all workspace consumers are updated together.
- Use the [Workspace Standard](STD-0011-workspace-standard.md) for feature and compiler compatibility evidence. Fix contract violations before accepting an API change.

## References

- [PRD-0001](../requirements/PRD-0001-pouch-ecosystem-requirements.md), FR-003 and NFR-001 through NFR-003.
- [ADR-0007](../decisions/ADR-0007-modular-ecosystem-architecture.md), independent adoption and shared contracts.
- [ADR-0019](../decisions/ADR-0019-workflow-orchestration-architecture.md), facade and workflow ownership.
- [Rust Reference on visibility](https://doc.rust-lang.org/reference/visibility-and-privacy.html), [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/), and [Cargo SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html).
- [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html), feature addition and unification.
