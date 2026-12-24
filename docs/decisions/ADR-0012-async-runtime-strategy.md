# ADR-0012: Async Runtime Strategy

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-24 |
| Updated At | 2026-12-24 |

## Context

MVP users need to execute queries and migrations from a Tokio application using one runtime. Future embedded database integration may need to call blocking native operations.

## Decision Drivers

PRD-0001 NFR-003 and C-03 require Tokio-first async operations and a Tokio consumer that needs no second async runtime. Support for other async runtimes is outside the MVP.

## Considered Alternatives

- Supporting several runtimes from the start would broaden adoption but add integration paths beyond the MVP.
- Providing synchronous-only database operations would avoid runtime integration but would leave async scheduling and blocking isolation to callers.

## Decision

Design async database operations around Tokio. Standalone and composed MVP operations must run from the application's Tokio runtime without requiring a second async runtime. Keep runtime dependencies tied to crates that need async capabilities. When a later database integration offers async access over blocking native calls, keep that work off Tokio's async executor threads.

## Rationale

A single runtime matches how MVP applications already schedule work. Keeping runtime dependencies local preserves independent adoption and keeps synchronous components from inheriting unnecessary async dependencies.

## Consequences

Product validation will run PostgreSQL query and migration workflows in one Tokio application. Subsequent roadmaps will define blocking execution, cancellation, and resource behavior for later database integrations.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [Native Database Drivers](ADR-0008-native-database-drivers.md)
