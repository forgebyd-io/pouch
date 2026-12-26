# ARCH-0001: Pouch Ecosystem Architecture

| Metadata | Value |
|---|---|
| Status | Approved |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Pouch provides database capabilities that Rust consumers can adopt separately or compose through the `pouch` facade. This design defines which crate owns each capability, how capabilities connect, and where database behavior and access controls are enforced. The product MVP proves standalone query execution, standalone schema migration, and unified adoption on PostgreSQL and Tokio.

## Goals

- Support independent adoption of query execution and migration and let applications use both against the same database.
- Preserve database-enforced PostgreSQL row access in every supported application path.
- Map all 16 foundation crates to responsibilities and acyclic dependency directions, including capabilities deferred beyond the MVP.

## Non-Goals

- Concrete APIs, feature names, AST layouts, protocols, algorithms, and component implementation plans.
- Functional MySQL and SQLite support, additional async runtimes, advanced ORM mapping, schema introspection, code generation, dedicated mock and telemetry features, a CLI, and general-purpose workflow orchestration in the product MVP.

## Constraints

- **C-01 — RLS-first.** PostgreSQL policies govern access to protected rows. Application operations use policy-subject access. Schema administration has a separate privilege boundary.
- **C-02 — PostgreSQL-first.** Validate the first product workflows on PostgreSQL. Each database crate owns its dialect, connectivity, and execution behavior, including engine-specific support for schema operations.
- **C-03 — Tokio-first.** Standalone and composed MVP operations use the application's Tokio runtime. Runtime dependencies belong to crates that need async capabilities. Later async access to blocking native operations must keep that work off Tokio's async executor threads.
- **C-04 — Crate independence.** Consumers choose their capabilities directly or through a feature-gated facade. Shared contracts stay small, and cross-capability workflow coordination belongs to `pouch-workflow`.

## System Context

Rust application developers and library authors consume query execution and other runtime capabilities. Database maintainers apply migrations using separately authorized access. Tooling consumers can inspect metadata and generate Rust code as those capabilities become available. Test consumers can select contract doubles, and applications may connect observations to telemetry.

The application supplies the Tokio runtime and selects the database and access paths. Pouch owns its database-facing Rust code. PostgreSQL and MySQL servers and the embedded SQLite C engine sit beyond the native driver boundaries. PostgreSQL owns policy evaluation, even when several Pouch capabilities target the same database.

## Architecture Design

The thin `pouch` facade exposes the selected capabilities through one entry point. Feature selection controls which capability crates are pulled in. Consumers can also compose those crates themselves. `pouch-workflow` coordinates multi-step operations, including ordering and outcome reporting, through the same capability boundaries. The MVP query-and-migration facade composition works without `pouch-workflow`.

`pouch-core` contains shared database contracts, the types needed by those contracts, and their error semantics. Query intent belongs to `pouch-query`. Native execution, session behavior, dialect interpretation, and engine diagnostics remain in each database crate. Pooling, mapping, schema management, tooling, test doubles, and observability have their own owners.

The following table traces the approved product requirements to architectural responsibilities. The verification column describes future product evidence.

| Requirement | Responsible boundary | Verification |
| --- | --- | --- |
| FR-001 | `pouch-query` builds structured intent with separate bound values. `pouch-pgsql` validates and executes it and returns result rows or the write outcome. | Insert with a bound parameter, check the write outcome, and read back the expected row. |
| FR-002 | `pouch-migrate` applies declared changes and tracks history. `pouch-pgsql` provides PostgreSQL-specific migration behavior. | Apply to an empty schema and rerun the unchanged set. Verify the schema, history, and absence of reapplication or duplicate history. |
| FR-003 | `pouch` exposes query execution and migration together with separate application and administrative access. | Use the facade to migrate a database and query the resulting table in that database. |
| NFR-001 | The capability and driver boundaries support standalone query and migration adoption. | Run separate consumers and inspect both dependency graphs for the excluded facade and unrelated capability. |
| NFR-002 | PostgreSQL enforces RLS. `pouch-pgsql` preserves policy-subject execution, including when a connection is acquired through `pouch-pool`. | Verify permitted tenant A reads and writes, blocked tenant B reads and writes, and administrative readback of B's unchanged row. |
| NFR-003 | Async execution in the driver and participating capabilities uses Tokio. | Run PostgreSQL query and migration operations in one Tokio application with no second runtime. |

## Component Responsibilities

The last column lists allowed direct Pouch dependencies, read from the owning crate toward its dependencies. Entries identify permitted directions. Each consumer enables only the edges its selected capabilities need.

| Crate | Ownership | Allowed direct Pouch dependencies |
| --- | --- | --- |
| `pouch` | Unified entry point and feature-gated composition. | `pouch-core` and the selected library capabilities in this table. |
| `pouch-core` | Minimal shared database contracts, supporting types, and shared error semantics. | None. |
| `pouch-pgsql` | Native Rust PostgreSQL wire protocol, dialect and execution, engine-specific session behavior and schema operations. | `pouch-core`. `pouch-query` when structured query integration is enabled. |
| `pouch-mysql` | Native Rust MySQL wire protocol and MySQL-specific database behavior. | `pouch-core`. `pouch-query` when structured query integration is enabled. |
| `pouch-sqlite` | Direct integration with the SQLite C engine through a safe Rust API and a confined unsafe FFI boundary. | `pouch-core`. `pouch-query` when structured query integration is enabled. |
| `pouch-pool` | Connection acquisition, reusable connection lifecycle, and enforcement of reuse eligibility through shared contracts. | `pouch-core`. |
| `pouch-query` | Query construction and the prepared AST representation of query structure and parameter requirements. | `pouch-core` where query operations need shared contracts. |
| `pouch-orm` | Translate Rust model operations into query intent and map returned records to models. | `pouch-query` and `pouch-core` where needed. |
| `pouch-derive` | Derive macros for database types and models. | None required by the architecture. Generated code targets the contracts adopted by its consumer. |
| `pouch-codegen` | Generate Rust code from database definitions, optionally using inspection results. | `pouch-introspect` for inspection integration. |
| `pouch-migrate` | Apply declared migrations and track their application. | `pouch-core` and the selected database crate when directly integrating its migration capability. |
| `pouch-introspect` | Read and describe schema and metadata. | `pouch-core` and the selected database crate when directly integrating its inspection capability. |
| `pouch-mock` | Optional test doubles for shared contracts and their caller-visible outcomes. | `pouch-core`. |
| `pouch-telemetry` | Optional observability integration over observations exposed by components. | `pouch-core` where shared outcome semantics are needed. |
| `pouch-cli` | Command-line entry point for database development tasks. | Selected task capabilities, such as `pouch-migrate`, `pouch-introspect`, and `pouch-codegen`, and the selected database crate as needed. |
| `pouch-workflow` | Multi-step coordination, step ordering, and reporting step and workflow outcomes. | `pouch-core` and participating capabilities, such as `pouch-query`, `pouch-migrate`, `pouch-orm`, and `pouch-pool`. |

No capability depends on `pouch` or the CLI. Coordination depends on capabilities, with no reverse edge. Drivers can be used without a pool, and the pool depends on shared contracts instead of a particular driver. The optional driver-to-query direction lets the driver consume the AST without a query-to-driver edge. A migration-only PostgreSQL consumer can select the driver without structured query integration or the application query API. A query-only consumer can select the query crate and PostgreSQL execution without adopting migration, ORM, or workflow. Schema migration and inspection have no required dependency on each other.

## Interfaces and Contracts

| Boundary | Guarantee |
| --- | --- |
| Query intent to driver | The prepared AST carries structure and parameter requirements. The driver validates the dialect and supported capabilities and preserves the distinction between query structure and bound data through native execution. Server-side statement preparation is a later implementation choice. |
| Driver to consumer | The driver supplies native results and write outcomes through the applicable contracts. ORM interprets records at the model boundary. |
| Pool to driver | The pool manages acquisition and lifecycle. The driver determines engine-specific connection and session suitability for the receiving access context. |
| Schema capabilities to driver | Migration owns declared changes and applied history and skips completed changes on an unchanged rerun. Introspection reads schema and metadata under read-only privileges. The driver performs engine-specific work for both. Code generation can consume an inspection result or independently supplied definitions. |
| Entry points and workflow to capability | The facade exposes selected capabilities, and the CLI invokes selected tasks. Workflow invokes step operations in order and adds step and workflow context. The component performing each operation retains its access boundary and owns its outcome. Workflow transaction and failure semantics belong to later design. |
| Test and observation extensions | Consumers select doubles for shared contracts in tests and telemetry for optional observation. Real databases and native drivers provide verification of dialect behavior, migration effects, and RLS. Telemetry absence or failure preserves operation behavior and the reported result. |

Contracts describe ownership and observable behavior. Concrete types, signatures, and integration mechanisms belong to later roadmaps.

## Data Flow

The arrows below show calls and data handoffs. Package dependency directions are defined in the component table.

```text
Application (directly or through pouch)
  -> pouch-query: structured intent and bound values
  -> pouch-pgsql: validation, preparation and execution
  -> PostgreSQL: policy-subject application access
  <- rows or write outcome through pouch-pgsql

Maintainer (directly or through pouch)
  -> pouch-migrate: declared migration set and applied history
  -> pouch-pgsql: engine-specific migration execution
  -> PostgreSQL: separately privileged schema administration
  <- migration outcome through pouch-migrate
```

Both paths can target the same database. Each selects its own access context before execution. If a pool participates, it acquires an eligible connection for that context. ORM can build intent and interpret the returned records. A later workflow can sequence operations across the paths while preserving each step's access boundary.

The inspection path reads metadata through the matching driver and can supply it to code generation. Optional telemetry receives permitted observations from the operation boundaries.

## Security

- PostgreSQL policies are authoritative for protected rows. Application queries, ORM operations, and application steps in a workflow use roles subject to the relevant policies. Application filters can shape queries while policy enforcement remains in PostgreSQL.
- Schema and policy administration use separate privileges and access paths. Application access excludes administrative sessions. Read-only introspection receives metadata privileges appropriate to that purpose.
- Connection reuse preserves the receiving operation's role and policy-relevant session state. The pool must exclude a connection when suitability is unknown, including administrative connections and application connections carrying another tenant's context.
- Values stay separate from query structure through driver preparation and execution. Error and telemetry exposure must protect credentials, bound values, row contents, and other sensitive data. Diagnostic correlation respects application and administrative access boundaries.
- SQLite's native boundary must document and enforce handle ownership and validity, data lifetimes, thread access, and cleanup on normal completion, partial initialization, failure, and teardown. Later SQLite work must verify those invariants before exposing safe callers to the integration.

## Error Handling

`pouch-core` defines error semantics for shared contracts. Individual capabilities own operation-specific errors. Drivers interpret engine errors and map them to shared semantics where applicable. Relevant source diagnostics remain available within the appropriate data-handling boundary.

Preserve both explicit failures and successful PostgreSQL outcomes with policy-limited row visibility or affected-row counts. A denied write leaves protected data unchanged. Facade composition preserves outcomes, and workflow adds context while keeping step failures observable. Mock outcomes follow the applicable contract semantics, and telemetry observes outcomes without changing them.

## Performance

Use Tokio for async database work, limit dependencies to the selected capabilities, and keep the facade thin. Optional connection reuse can reduce connection acquisition overhead subject to the same security checks as new connections. For later native integration that offers async access over blocking calls, keep blocking work off the async executor. Numerical targets and benchmark workloads belong to later component roadmaps.

## Dependencies

M02 builds on the approved PRD and the accepted architectural decisions listed below. Product validation requires a Tokio consumer, a supported PostgreSQL deployment, separate application and administration credentials, and an RLS test schema. MySQL server support and the SQLite C-engine integration are deferred.

Pouch owns database-specific functionality and does not wrap external Rust drivers or database frameworks for it. General-purpose dependencies may be used when justified, with features limited to the consuming crate's needs. Later component work validates its dependency graphs and engine compatibility.

## Risks

| Risk | Mitigation |
| --- | --- |
| A composed path or reused session carries elevated privileges or stale tenant state. | Test both permitted and denied operations with separate roles and verify protected row contents after a denied write. Exercise reuse across access contexts in pool validation. |
| Optional integrations make the core grow or pull unrelated capabilities into standalone adoption. | Check the graph for cycles and validate separate query-only, migration-only, and composed consumers. Keep engine and capability behavior with its owner. |
| An outcome loses policy or failure semantics across composition. | Trace policy-filtered results and explicit failures through each participating contract, including workflow reporting where applicable. |
| Native integration introduces protocol or resource-management defects. | Validate server compatibility and, for SQLite, review safety invariants and verify cleanup on failure and supported concurrent access. |

## References

- [PRD-0001 — Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 — System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [Project crate roster](../../README.md#ecosystem)
- [ADR-0007 — Modular Ecosystem Architecture](../decisions/ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0008 — Native Database Drivers](../decisions/ADR-0008-native-database-drivers.md)
- [ADR-0009 — Dependency Management](../decisions/ADR-0009-dependency-management.md)
- [ADR-0010 — RLS-First Architecture](../decisions/ADR-0010-rls-first-architecture.md)
- [ADR-0011 — Database Implementation Strategy](../decisions/ADR-0011-database-implementation-strategy.md)
- [ADR-0012 — Async Runtime Strategy](../decisions/ADR-0012-async-runtime-strategy.md)
- [ADR-0013 — Prepared AST Query Architecture](../decisions/ADR-0013-prepared-ast-query-architecture.md)
- [ADR-0014 — ORM Architecture](../decisions/ADR-0014-orm-architecture.md)
- [ADR-0015 — Schema Management Architecture](../decisions/ADR-0015-schema-management-architecture.md)
- [ADR-0016 — Connection Pool Architecture](../decisions/ADR-0016-connection-pool-architecture.md)
- [ADR-0017 — Telemetry Architecture](../decisions/ADR-0017-telemetry-architecture.md)
- [ADR-0018 — Mock Testing Architecture](../decisions/ADR-0018-mock-testing-architecture.md)
- [ADR-0019 — Workflow Orchestration Architecture](../decisions/ADR-0019-workflow-orchestration-architecture.md)
- [ADR-0020 — Error Handling Architecture](../decisions/ADR-0020-error-handling-architecture.md)
