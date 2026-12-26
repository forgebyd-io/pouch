# ADR-0017: Telemetry Architecture

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Applications need to observe database operations across independently adopted and composed capabilities. Operational data can contain sensitive information about connections, queries, and tenants.

## Decision Drivers

PRD-0001 NFR-001 and NFR-002 require independence and database-enforced row access. Dedicated telemetry is deferred beyond the MVP. ADR-0009 keeps unrelated capabilities out of standalone dependency graphs.

## Considered Alternatives

- Requiring one telemetry integration in every component would make instrumentation uniform but impose observability dependencies on standalone users.
- Recording telemetry exclusively in the unified entry point would leave standalone consumers without the same operation visibility.

## Decision

`pouch-telemetry` owns optional observability integration. Components own the meaning of their operation outcomes and any observations they expose. Telemetry consumes observations across those boundaries without taking ownership of execution, authorization, or error classification. Its absence or failure must preserve the operation's behavior and reported result.

Telemetry output must protect credentials, bound values, row contents, and other sensitive data. Correlation and diagnostic details must respect application and administrative access boundaries.

## Rationale

Optional integration gives standalone and composed consumers control over observability dependencies. Preserving outcome semantics lets operators use telemetry without changing database behavior.

## Consequences

The telemetry roadmap will define observation contracts, data handling, and integration choices. Validation will cover optional adoption, sensitive data exposure, and behavior when telemetry is unavailable.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0009](ADR-0009-dependency-management.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0020](ADR-0020-error-handling-architecture.md)
