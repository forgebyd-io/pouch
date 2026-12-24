# ADR-0010: RLS-First Architecture

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-24 |
| Updated At | 2026-12-24 |

## Context

The first PostgreSQL application workflow includes tenant-scoped reads and writes. Schema administrators need privileges that application operations must not inherit.

## Decision Drivers

PRD-0001 NFR-002 and C-01 require PostgreSQL row policies to govern access to protected data and require a denied write to leave protected data unchanged.

## Considered Alternatives

- Enforcing tenancy in application filters would depend on every caller and query path supplying the right predicates.
- Sharing a privileged connection for administration and application access would simplify configuration but could let application operations bypass row policies.

## Decision

Treat PostgreSQL row policies as the authority for reads and writes on RLS-protected data. Run supported application operations under a PostgreSQL role subject to those policies and keep schema administration on a distinct access path with separate privileges. Composed and standalone application paths must preserve this boundary.

## Rationale

Database enforcement applies the policy regardless of which Pouch application path issues a supported operation. Separating privileges keeps policy-management access away from tenant application operations.

## Consequences

The architecture and later implementation must preserve the application role through connection reuse and composed operations. Product verification will exercise allowed and denied reads and writes across two tenants and verify that denied writes leave protected rows unchanged. Subsequent roadmaps will define configuration and role-management mechanisms.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [Native Database Drivers](ADR-0008-native-database-drivers.md)
