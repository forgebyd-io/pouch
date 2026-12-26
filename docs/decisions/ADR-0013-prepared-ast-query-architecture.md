# ADR-0013: Prepared AST Query Architecture

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Applications need to build SQL queries with bound values and execute them against PostgreSQL. Query structure, database-specific preparation, and native execution have distinct owners.

## Decision Drivers

PRD-0001 FR-001 and NFR-001 require parameterized execution and standalone adoption. NFR-002 and C-02 require policy enforcement in PostgreSQL and ownership of PostgreSQL-specific behavior in its database crate.

## Considered Alternatives

- Treating SQL text as the only query representation would keep construction simple but lose the structural distinction between query expressions and parameter values during composition.
- Preparing executable SQL entirely in the query crate would centralize preparation but move dialect behavior out of the responsible database crates.

## Decision

Use a prepared abstract syntax tree (AST) as the architectural model for structured queries. `pouch-query` owns query construction and the structured representation of query intent, including the distinction between query structure and bound values. The matching database crate owns dialect interpretation, validation of database-specific capabilities, preparation for native execution, and execution. Preparation preserves the distinction between structure and data. A prepared AST conveys query intent and parameter requirements. Server-side statement preparation is a separate implementation choice.

Execute application queries under the policy-subject role required by ADR-0010. The application can use the query capability without ORM, migrations, workflows, or the unified `pouch` entry point.

## Rationale

A structural representation supports composition with explicit parameters while leaving database-specific validation and execution with the database crate. PostgreSQL remains responsible for deciding which protected rows an operation can access.

## Consequences

The query and driver roadmaps must specify the preparation boundary, AST representation, binding, and execution interfaces. PostgreSQL validation will cover parameter binding, result and write outcomes, and policy-subject execution. Async execution follows ADR-0012.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008](ADR-0008-native-database-drivers.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0011](ADR-0011-database-implementation-strategy.md)
- [ADR-0012](ADR-0012-async-runtime-strategy.md)
