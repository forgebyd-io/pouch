# ADR-0016: Connection Pool Architecture

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Consumers may reuse database connections to manage connection resources. A reused connection can carry privileges or session state from a previous operation.

## Decision Drivers

PRD-0001 NFR-001 through NFR-003 require independently usable capabilities, policy-subject application operations, and Tokio-first async execution. ADR-0010 requires separation of schema administration and application access through connection reuse.

## Considered Alternatives

- Giving each driver its own pool would keep it close to engine-specific behavior but duplicate generic connection lifecycle management.
- Reusing connections through an undifferentiated pool would simplify configuration but could expose application operations to administrative privileges or another access context.

## Decision

`pouch-pool` owns reusable connection lifecycle and acquisition. It works through shared database contracts owned by `pouch-core`. The matching database crate owns engine-specific connection, session, and reuse-suitability behavior. Drivers remain usable without the pool.

Connection reuse must preserve the role and access context appropriate for the receiving operation, including any session state that affects policy evaluation. Application acquisition must exclude administrative access. If suitability for the receiving context cannot be established, the connection is ineligible for that operation. Standalone and composed paths follow the same boundary.

## Rationale

A common pool can manage reuse while the driver retains knowledge of engine-specific state. Eligibility based on access context protects the authority of PostgreSQL row policies across reuse.

## Consequences

The pool and driver roadmaps will specify reuse safeguards, resource limits, transaction and cancellation behavior, and validation. Future verification will cover administrative and application separation and tenant context isolation on reused connections.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008](ADR-0008-native-database-drivers.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0012](ADR-0012-async-runtime-strategy.md)
