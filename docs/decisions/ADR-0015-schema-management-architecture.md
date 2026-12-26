# ADR-0015: Schema Management Architecture

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

A database maintainer needs to apply and track schema changes. Schema inspection supports separate tooling and may be useful without applying changes.

## Decision Drivers

PRD-0001 FR-002, FR-003, and NFR-001 require repeatable migration adoption, independently and through `pouch`. C-01 separates schema administration from application access. Introspection and code generation are deferred beyond the MVP.

## Considered Alternatives

- Combining migration and introspection in one crate would offer one schema toolkit but force users to adopt both capabilities.
- Deriving and applying changes automatically from inspected schemas would couple observation to mutation and introduce schema inference into the first migration workflow.

## Decision

`pouch-migrate` owns applying declared migrations and tracking their application. An unchanged migration set can be rerun without reapplying completed migrations. `pouch-introspect` owns read-only inspection and description of existing database schemas and metadata. `pouch-codegen` owns generating Rust code from database definitions and can consume inspection results when needed. Each capability remains independently consumable. Standalone migration requires neither introspection nor the application query API, ORM, workflow, or unified entry point.

Database-specific migration and inspection behavior stays in the matching database crate. Schema administration uses a distinct access path and privileges. Inspection uses privileges appropriate to its read-only purpose. Composing migrations and application queries against one database preserves the separation between their access paths.

## Rationale

The boundary lets operators adopt migration on its own and lets tooling describe schemas without changing them. Separating administrative authority protects application operations when both capabilities share a database.

## Consequences

Implementation roadmaps will specify migration input, history, concurrency and recovery semantics, and inspection and code-generation interfaces. MVP validation covers standalone migrations and an unchanged rerun on PostgreSQL using Tokio, plus composed query and migration adoption.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008](ADR-0008-native-database-drivers.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0011](ADR-0011-database-implementation-strategy.md)
- [ADR-0012](ADR-0012-async-runtime-strategy.md)
