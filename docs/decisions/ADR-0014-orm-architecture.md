# ADR-0014: ORM Architecture

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Consumers may want Rust models mapped to records while retaining access to the underlying query capability. Model mapping adds responsibilities beyond the MVP query workflow.

## Decision Drivers

PRD-0001 FR-001, NFR-001, and NFR-002 require query execution to work independently and preserve PostgreSQL row policies. Advanced ORM mapping is deferred beyond the MVP.

## Considered Alternatives

- Combining mapping with the query layer would centralize query construction and mapping but impose model concerns on query-only consumers.
- Owning database-specific execution in the ORM would give it direct control of persistence but duplicate driver responsibilities and create another path to audit for RLS.

## Decision

`pouch-orm` owns mapping between Rust models and database records, including translating model operations into query intent and interpreting returned records. It uses the query architecture in ADR-0013 and relies on the matching database crate for database-specific preparation and execution. Model operations preserve policy-subject application access. Schema management remains with the components defined in ADR-0015.

Dependencies flow from model mapping toward required query or shared database contracts. Query consumers can adopt query construction and execution independently of ORM and its supporting tooling.

## Rationale

Keeping mapping above the query and database boundaries makes model-based access subject to the same security rules as standalone query access.

## Consequences

The ORM implementation roadmap will define mapping APIs and the scope of model features. Model-based application reads and writes must satisfy the same PostgreSQL policy checks as other application paths.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008](ADR-0008-native-database-drivers.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0013](ADR-0013-prepared-ast-query-architecture.md)
- [ADR-0015](ADR-0015-schema-management-architecture.md)
