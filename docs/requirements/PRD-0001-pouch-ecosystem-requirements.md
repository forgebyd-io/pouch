# PRD-0001: Pouch Ecosystem Requirements

| Metadata      | Value      |
| ------------- | ---------- |
| Status        | Proposed   |
| Supersedes    | None       |
| Superseded By | None       |
| Created At    | 2026-12-24 |
| Updated At    | 2026-12-24 |

## Overview

Pouch is a composable Rust database ecosystem. The proposed product MVP lets Rust teams run PostgreSQL queries and manage schema changes, either by adopting individual capabilities or through the unified `pouch` entry point. It targets backend application developers, library authors, and maintainers responsible for database changes.

## Problem Statement

Rust teams need different amounts of database functionality. A library may need only query execution, while an application may need query execution and schema migrations together. Adopting a capability should let teams keep the rest of their database stack. Applications that isolate tenants also need PostgreSQL to enforce row access throughout supported data operations.

## Goals

- Let consumers adopt query execution or schema migration independently and combine them as their needs grow.
- Support a first end-to-end application workflow on PostgreSQL and Tokio with database-enforced row access.
- Give M02 a traceable set of product requirements for assigning responsibilities and dependency directions.

## Non-Goals

- Defer functional MySQL and SQLite support and support for other async runtimes beyond the product MVP.
- Defer advanced ORM mapping, schema introspection and code generation, dedicated mock and telemetry features, a CLI, and general-purpose workflow orchestration beyond the product MVP. The foundation roadmap still covers the full planned crate roster.
- Keep this milestone focused on the requirements document. Detailed component APIs, implementation mechanisms, product code, and crate publication belong to later work.

## Use Cases

| ID | User | Workflow |
| --- | --- | --- |
| UC-01 | Rust application developer or library author | Adds PostgreSQL query execution to a Tokio project while retaining the project's existing migration workflow. |
| UC-02 | Database or application maintainer | Applies and tracks PostgreSQL schema migrations without adopting the Pouch application entry point or query API. |
| UC-03 | Backend application developer | Adopts query execution and migrations through the unified Pouch entry point for the same PostgreSQL application. |
| UC-04 | Multi-tenant application developer | Reads and updates permitted tenant rows through Pouch while PostgreSQL enforces access to protected rows. |

## Functional Requirements

| ID | Requirement | Trace |
| --- | --- | --- |
| FR-001 | Execute PostgreSQL queries with bound parameters and return result rows or the outcome of a write to the caller. | UC-01, UC-03, C-02 |
| FR-002 | Apply PostgreSQL schema migrations and track applied migrations so an unchanged migration set can be rerun without reapplying completed migrations. | UC-02, UC-03, C-02 |
| FR-003 | Offer query execution and migration together through the unified `pouch` entry point, with both capabilities usable against the same PostgreSQL database. | UC-03, C-04 |

## Non-Functional Requirements

| ID | Requirement | Trace |
| --- | --- | --- |
| NFR-001 | Keep planned crates independently consumable. Standalone adopters can use query execution or migration without depending on the unified `pouch` entry point or adopting the other capability. | UC-01, UC-02, C-04 |
| NFR-002 | Preserve database-enforced row-level security for supported application reads and writes. Application operations on RLS-protected data must run under a PostgreSQL role subject to the applicable policies. A denied write must leave protected data unchanged. | UC-04, C-01, C-02 |
| NFR-003 | Support the MVP async database operations from a Tokio application without requiring consumers to start a second async runtime. | UC-01, UC-03, C-03 |

## Constraints

- **C-01. RLS-first.** Treat PostgreSQL row policies as the authority for protected row access. Separate schema administration from application access so the administration privileges needed to manage policies cannot bypass them on the application path.
- **C-02. PostgreSQL-first.** Use PostgreSQL as the first supported database and keep PostgreSQL-specific behavior in the responsible database crate.
- **C-03. Tokio-first.** Design asynchronous database operations around Tokio.
- **C-04. Crate independence.** Preserve independent consumption and composition. The unified `pouch` entry point composes ecosystem capabilities. Workflow orchestration belongs to `pouch-workflow`.

## Dependencies

- Product verification requires a PostgreSQL environment and Tokio-based Rust consumers. RLS verification requires a protected schema, an application role subject to policy, and separate schema administration credentials.
- M02 uses these requirements to map the MVP behaviors and constraints to component responsibilities and allowed dependencies. It must cover all planned crates in the foundation roster, including crates whose functionality is deferred.

## Acceptance Criterions

These checks define evidence for future product implementation. M01 verifies the requirements document and its traceability.

| Requirement | Verification criterion |
| --- | --- |
| FR-001 | Use a bound parameter to insert a row and read it back from PostgreSQL. Verify the write outcome and that the query returns the expected row. |
| FR-002 | Run a migration set against an empty schema containing no application tables. Verify the expected schema and migration history, then rerun the same set and verify that no migration is reapplied and the history has no duplicate entries. |
| FR-003 | In a consumer using the unified entry point, apply a migration and query the resulting table in the same PostgreSQL database. Verify that both operations complete through that entry point. |
| NFR-001 | Build separate query-only and migration-only consumer projects, run their respective PostgreSQL workflows, and inspect their dependency graphs. Verify that neither graph contains the unified entry point or requires the other capability. |
| NFR-002 | Seed rows for two tenants under a separate administration role. As the application role for tenant A, verify that A can read and update its own row, cannot read tenant B's row, and cannot update it. Verify with the fixture administrator that B's row is unchanged. |
| NFR-003 | Run the async PostgreSQL query and migration workflows in one Tokio application and verify that both complete without configuring or starting a second async runtime. |

## Risks

- A privileged connection can invalidate RLS evidence. Verify the application role and both permitted and denied operations in the same fixture.
- Composition can pull unrelated capabilities into standalone consumers. Verify the standalone dependency graphs alongside the composed workflow.
- The foundation crate roster can be mistaken for the first functional release scope. Trace the complete roster in M02 and use the MVP requirements above to identify the product capabilities needed first.

## References

- [Project design principles and ecosystem roster](../../README.md#design-principles)
- [Project constraints](../../AGENTS.md#constraints)
- [ROADMAP-0001 M01 Product Requirements](../roadmaps/ROADMAP-0001-project-foundation.md#m01-product-requirements)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
