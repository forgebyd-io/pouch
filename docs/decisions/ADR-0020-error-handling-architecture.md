# ADR-0020: Error Handling Architecture

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Callers need meaningful outcomes across shared database contracts and composed capabilities. Drivers and capability crates hold different kinds of diagnostic information.

## Decision Drivers

PRD-0001 FR-001 through FR-003 and NFR-001 require meaningful operation outcomes and independent adoption. NFR-002 requires preservation of PostgreSQL policy semantics. ADR-0007 calls for explicit shared contracts.

## Considered Alternatives

- Using unrelated error semantics in each component would preserve local detail but make shared contracts and composition hard to interpret.
- Using one ecosystem-wide error definition for every operation would centralize classification but couple shared contracts to capability-specific and engine-specific concerns.

## Decision

`pouch-core` owns error semantics for its shared database contracts. Capability crates own errors specific to their operations and preserve the meaning of underlying outcomes at their boundaries. Database crates own interpretation of engine-specific errors and any mapping to shared contracts. Preserve relevant source diagnostics within the applicable data-handling boundary. Exposed error details must protect credentials and sensitive operation data.

Preserve PostgreSQL policy outcomes, including failures and successful outcomes where policy limits visible or affected rows. A failure must remain observable as a failure through composition or workflow reporting. Mock outcomes use the applicable contract semantics, and telemetry observes outcomes without redefining them.

## Rationale

Shared semantics give consumers interoperable outcomes while local ownership keeps engine and capability details within their responsible crates. Preserving policy outcomes lets callers reason about access without attempting to recreate PostgreSQL's authorization logic.

## Consequences

Component implementation roadmaps will define concrete error types, classification and diagnostic exposure, and failure behavior. Verification will trace representative failures and policy-filtered outcomes through standalone and composed paths.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008](ADR-0008-native-database-drivers.md)
- [ADR-0009](ADR-0009-dependency-management.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0017](ADR-0017-telemetry-architecture.md)
- [ADR-0018](ADR-0018-mock-testing-architecture.md)
- [ADR-0019](ADR-0019-workflow-orchestration-architecture.md)
