# ADR-0009: Dependency Management

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-24 |
| Updated At | 2026-12-24 |

## Context

Independent adoption depends on which dependencies consumers inherit from each crate. Native driver ownership also constrains which responsibilities can be delegated.

## Decision Drivers

PRD-0001 NFR-001 and C-02 through C-04 require independent adoption, database-specific ownership, and Tokio-first async operation. Project policy prioritizes security and correctness before performance, maintainability, and developer experience.

## Considered Alternatives

- Broad dependency reuse would reduce initial implementation work but could introduce unrelated features, additional runtimes, or delegated database functionality.
- Avoiding all external dependencies would reduce third-party surface area but require Pouch to maintain general-purpose infrastructure already available in established libraries.

## Decision

Each crate declares dependencies required for its own capabilities. Reuse general-purpose dependencies where justified by the project's priorities. Keep dependency features limited to what the crate needs and keep unrelated capabilities out of standalone dependency graphs. Preserve Pouch ownership of database-specific functionality under ADR-0008.

## Rationale

A crate-level dependency policy lets Pouch use established general-purpose libraries while preserving capability boundaries and control of database-specific behavior.

## Consequences

Dependency additions require a rationale and review of their security, correctness, maintenance, and effect on the consuming graph. M03 will define enforceable dependency standards. Standalone adoption checks will inspect consumer graphs.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [Native Database Drivers](ADR-0008-native-database-drivers.md)
