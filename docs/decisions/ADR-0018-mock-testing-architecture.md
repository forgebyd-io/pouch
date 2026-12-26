# ADR-0018: Mock Testing Architecture

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Consumers need repeatable tests for their behavior around database operations. Database policies, dialect behavior, and native execution require validation against a real database.

## Decision Drivers

PRD-0001 NFR-001 and NFR-002 require independent consumption and PostgreSQL-enforced access. ADR-0008 assigns database-specific behavior to the native drivers. Dedicated mock tooling is deferred beyond the MVP.

## Considered Alternatives

- Using only real database tests would provide engine fidelity but make consumer tests for common outcomes more dependent on infrastructure.
- Simulating a full database in the mock crate would broaden apparent coverage but duplicate engine behavior and risk giving false assurance about RLS and native execution.

## Decision

`pouch-mock` owns optional test doubles for shared database contracts defined by `pouch-core`. Doubles can represent caller-visible successes and failures, using the error semantics in ADR-0020. Consumers select the double for their tests. Production capabilities can be used without a mock dependency.

Tests against the supported database and native driver provide evidence for dialect behavior, migration effects, and RLS enforcement. PostgreSQL policy verification uses separate administrative and application access and checks the protected rows after a denied write.

## Rationale

Contract-level doubles help consumers test behavior at their own boundaries. Real-database verification establishes the guarantees for which the engine and driver are responsible.

## Consequences

The mock roadmap will define test-double interfaces and supported outcomes. Product verification will maintain separate real PostgreSQL cases for allowed and denied operations.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008](ADR-0008-native-database-drivers.md)
- [ADR-0009](ADR-0009-dependency-management.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0020](ADR-0020-error-handling-architecture.md)
