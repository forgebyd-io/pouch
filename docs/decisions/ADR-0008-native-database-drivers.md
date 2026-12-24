# ADR-0008: Native Database Drivers

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-24 |
| Updated At | 2026-12-24 |

## Context

Pouch needs to own database-specific behavior while integrating both client-server databases and an embedded database. PostgreSQL and MySQL have wire protocols. SQLite supplies an embedded C engine.

## Decision Drivers

PRD-0001 FR-001, NFR-002, and C-02 require PostgreSQL query execution, preservation of database-enforced row access, and ownership of PostgreSQL-specific behavior. Crate independence requires each driver to keep its engine-specific behavior within its own boundary.

## Considered Alternatives

- Wrapping external Rust database drivers or frameworks would reduce initial development effort but make Pouch depend on them for database-specific behavior.
- Using native client libraries for PostgreSQL and MySQL would reuse their protocol implementations but would move wire protocol ownership outside Pouch.
- Reimplementing the SQLite engine in Rust would avoid a C boundary but would add engine implementation and compatibility work.

## Decision

- `pouch-pgsql` implements the PostgreSQL wire protocol natively in Rust.
- `pouch-mysql` implements the MySQL wire protocol natively in Rust.
- `pouch-sqlite` prefers direct integration with the native SQLite C engine through unsafe Rust FFI and exposes a safe Rust API.
- Pouch must not rely on external Rust database drivers or frameworks for database-specific functionality.

The SQLite implementation must confine unsafe operations to justified boundaries with explicit safety invariants. It must specify ownership, lifetimes, thread access, and validity of native handles and data crossing the boundary. Resource management must cover acquisition, transfer where applicable, and release on success, partial initialization, errors, and teardown. Safe callers must be able to rely on these guarantees without upholding undocumented native preconditions.

## Rationale

Rust ownership of the server protocols gives the matching crates control over database behavior. Direct SQLite integration reuses the engine and makes Pouch responsible for enforcing Rust safety at the native boundary.

## Consequences

Pouch owns server protocol maintenance and compatibility validation. SQLite work must justify each unsafe boundary and validate its invariants with appropriate review and tests, including resource cleanup on failure and any supported concurrent access. Subsequent roadmaps will define exact FFI bindings, linking strategies, protocol implementation details, and API signatures.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [Dependency Management](ADR-0009-dependency-management.md)
