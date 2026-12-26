# STD-0009: Error Handling Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines how Rust code represents, propagates, and exposes operation failures under [ADR-0020](../decisions/ADR-0020-error-handling-architecture.md).

## Goals

Give callers stable ways to distinguish significant outcomes and preserve actionable diagnostics within the relevant data-handling boundary.

## Non-Goals

Concrete error taxonomies, choice of error libraries, retry or transaction algorithms, and operational telemetry configuration.

## Scope

Pouch libraries and executable boundaries, including errors from drivers, capabilities, facade composition, workflows, mocks, and diagnostic output.

## Terminology

A source error is an underlying cause that may be exposed through `std::error::Error::source`. A policy-limited success is a successful PostgreSQL operation whose visible or affected rows are restricted by row policy.

## Standards

- **Representation.** Recoverable failure MUST be reported with `Result` or represented explicitly as failure when a contract returns a multi-step outcome. Use `Option` for absence where absence is a valid outcome. Invalid caller input, I/O, engine errors, and policy failures MUST NOT trigger an intentional panic. Errors exposed by public Rust library APIs MUST carry a typed distinction for outcomes that callers need to handle differently and implement `std::error::Error`. Callers MUST be able to branch on that contract without parsing messages.
- **Ownership and propagation.** Apply ADR-0020's ownership boundaries. Database crates MUST interpret native engine outcomes and map to shared semantics at the shared contract boundary. Capabilities MUST preserve the relevant caller-visible meaning while adding their own context. Facade and workflow boundaries MUST keep failures observable, including failed steps in a report. Mocks MUST model the same contract semantics, and telemetry MUST preserve the operation's reported outcome.
- **Policy outcomes.** Preserve the database's distinction between an explicit failure and a successful result limited by policy. For example, a successful PostgreSQL update reporting zero affected rows MUST retain that outcome. It conveys neither confirmation that a protected row exists nor evidence that permission was explicitly denied. An actual engine error MUST remain observable as failure. Follow [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md#security) for privilege boundaries.
- **Sources and disclosure.** Preserve relevant causes with `Error::source` where they are safe for the receiving boundary. If the original cause contains sensitive data, supply a safe representation or omit the public source and retain the original only within its permitted boundary. Public fields, accessors, `Display`, `Debug`, source chains, CLI output, and emitted diagnostics MUST protect credentials, bound values, row contents, and other sensitive data. Attach operation context that helps callers diagnose the failure without disclosing those values.
- **Handling.** Each caught error MUST be propagated, handled according to the operation contract, or reported at its responsible boundary. Cleanup or observation failures MUST preserve the visibility of the primary operation failure. Error messages serve as diagnostics. An error's caller-visible categories and guarantees follow the [Public API Standard](STD-0008-public-api-standard.md).

## Exceptions

Tests and examples MAY use assertions or explicit panic on failure when the panic makes a failed expectation observable. In production code, a panic MUST be confined to an internal invariant violation or a documented caller precondition under the [Code Documentation Standard](STD-0010-code-documentation-standard.md). Review MUST establish that recoverable failures and untrusted input have a typed failure path.

## Enforcement

- For changed error paths, trace a representative native or local failure to the public caller, through composition if affected. Check the typed outcome and relevant safe source, and verify workflow and telemetry behavior when those boundaries participate. Review intentional panic sites and implicit panics from indexing or conversion on touched failure paths.
- Exercise public fields, accessors, formatted output, source chains, and emitted diagnostics with representative sensitive markers inserted at the origin, including a marker from a row outside RLS protection. Verify the markers are absent from every exposed surface. Where PostgreSQL policy handling changes, verify explicit failure and policy-limited success against the real driver and database under [ADR-0023](../decisions/ADR-0023-testing-infrastructure-strategy.md). Verify protected data remains unchanged where required by PRD-0001.

## References

- [PRD-0001](../requirements/PRD-0001-pouch-ecosystem-requirements.md), FR-001 through FR-003 and NFR-002.
- [ADR-0010](../decisions/ADR-0010-rls-first-architecture.md), policy authority and administration access.
- [ADR-0020](../decisions/ADR-0020-error-handling-architecture.md), outcome and diagnostic ownership.
- [Rust error trait](https://doc.rust-lang.org/std/error/trait.Error.html) and [Rust guidance on panic and recovery](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html).
