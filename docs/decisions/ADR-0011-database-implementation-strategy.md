# ADR-0011: Database Implementation Strategy

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-24 |
| Updated At | 2026-12-24 |

## Context

The foundation describes the full ecosystem, while the product MVP validates one database end to end. Later databases have distinct capabilities and integration needs.

## Decision Drivers

PRD-0001 FR-001 through FR-003 and C-02 place query execution, migration, and composed adoption on PostgreSQL first. Its Non-Goals defer functional MySQL and SQLite support beyond the MVP.

## Considered Alternatives

- Building all three drivers in parallel would exercise shared abstractions sooner but spread effort across databases before the MVP is verified.
- Setting a common database feature subset first would simplify initial uniformity but could hide PostgreSQL behavior needed by the MVP and obscure engine-specific ownership.

## Decision

Implement and validate the MVP workflows on PostgreSQL first, including standalone query execution, standalone migrations, unified composition, and protected application access. Preserve ownership of engine-specific behavior in the corresponding database crates. Defer functional MySQL and SQLite support beyond the MVP and follow ADR-0008 for their architectural direction.

## Rationale

PostgreSQL-first delivery grounds shared capabilities in a real end-to-end workflow while leaving each database crate responsible for its own behavior. The sequencing preserves the broader foundation roster.

## Consequences

Later roadmaps will determine the order, scope, and verification of MySQL and SQLite delivery. Each database will need its own capability and compatibility validation as support expands.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [Native Database Drivers](ADR-0008-native-database-drivers.md)
- [RLS-First Architecture](ADR-0010-rls-first-architecture.md)
