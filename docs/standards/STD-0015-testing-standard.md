# STD-0015: Testing Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-27 |
| Updated At | 2026-12-27 |

## Overview

Defines which tests establish Pouch's behavior at crate, consumer, native driver, and database boundaries.

## Goals

Give contributors fast, deterministic feedback and require evidence for the security and correctness guarantees each capability exposes.

## Non-Goals

Implement test harnesses, fixtures, service provisioning, benchmark workloads, or automated gates. The [foundation roadmap](../roadmaps/ROADMAP-0001-project-foundation.md#m06-testing-infrastructure) assigns infrastructure to M06 and CI enforcement to [M07](../roadmaps/ROADMAP-0001-project-foundation.md#m07-cicd-infrastructure).

## Scope

Tests for Pouch crates, standalone consumers, composed workflows, and repository tooling. PostgreSQL is the first product database. Apply engine-specific requirements to each supported engine and affected configuration as its capabilities become available.

## Terminology

A test double supplies controlled outcomes at a contract boundary. A regression test reproduces a defect or guards a previously verified invariant. A real-database test executes through the responsible Pouch native driver against the supported server or embedded engine under test.

## Standards

### Test design and coverage

- **Red–Green–Refactor.** For new or changed testable behavior and reproducible defects, authors MUST first execute a focused test and verify that its failure demonstrates the missing behavior or defect. Make the smallest change that passes it, then refactor as needed and rerun the focused and affected suites. Record the expected Red failure and passing results. For a change with no testable behavior, record why TDD is inapplicable and what validation establishes correctness.
- **Unit and documentation tests.** Verify crate-owned logic and invariants with focused tests that cover applicable success, boundary, and failure cases. Validate executable public examples under the [Code Documentation Standard](STD-0010-code-documentation-standard.md). These tests MUST run without Docker or a database service.
- **Integration and consumer tests.** Exercise affected boundaries through caller-visible entry points and verify results, errors, and side effects under the [Public API](STD-0008-public-api-standard.md) and [Error Handling](STD-0009-error-handling-standard.md) standards. As capabilities become available, validate query-only and migration-only consumers separately with their declared features in isolation from workspace feature unification. Inspect their resolved dependency graphs for unintended facade, mock, runtime, or unrelated capability dependencies. Validate the composed workflow separately. Async database paths MUST run on Tokio.
- **Regression and security tests.** A defect fix MUST add or strengthen a focused regression test at the boundary that exhibits the defect. Use a real-database case whenever the failure depends on the engine. Changed security boundaries MUST cover permitted and denied behavior, including affected fail-closed paths, in accordance with [STD-0013](STD-0013-security-standard.md). Use synthetic markers and check affected diagnostics and artifacts for prohibited disclosure. Handle non-public vulnerability evidence through the private process in STD-0013.
- **Test doubles.** Use doubles for caller-visible contract results, deterministic failure injection, or orchestration checks at approved boundaries. Keep test support development-only and preserve the optional `pouch-mock` boundary defined by [ADR-0018](../decisions/ADR-0018-mock-testing-architecture.md). Mock or simulated-server results MUST NOT count as evidence for native protocol correctness, RLS, transaction isolation, or any other engine-specific guarantee.

### Real-database evidence

- **Native protocol and engine behavior.** A change that introduces or affects a database-dependent guarantee MUST exercise the responsible Pouch path on the real supported engine. Cover the relevant supported configurations and observable outcomes, such as connection and authentication, statement exchange, parameter and result encoding, dialect semantics, engine errors, constraints, migration effects, or session recovery. Provisioning smoke tests using engine tooling establish environment readiness. Product guarantees require evidence through Pouch.
- **Transactions.** Exercise changed transaction guarantees at the declared isolation level. For visibility, locking, or conflicting transactions, coordinate independent sessions with explicit ordering and bounded waits. Assert the engine-specific outcomes and persisted state as applicable, including effects of commit, rollback, or supported retry behavior. Use independent authorized observations for effects outside the issuing session.
- **PostgreSQL RLS.** Provision schema and policies with separate administrative access. Exercise affected application operations as a non-owner, non-superuser role without `BYPASSRLS` or access to the administrative role. Seed at least two synthetic tenants. Assert permitted reads and writes, policy-restricted reads, and the operation-specific outcome of denied writes, such as zero affected rows or a policy error. Confirm protected rows remain unchanged with separate authorized administrative readback. For changes affecting pool reuse or authorization context, exercise tenant transitions on reused sessions and verify rejection of unsuitable, missing, or invalid context, including prior administrative or unknown context where applicable.

### Determinism and isolation

- **Inputs and execution.** Tests MUST have explicit setup, observable assertions, and independent initial state. Use versioned fixture recipes, deterministic synthetic data, and explicit starting schema and policy state. Fix or report random seeds, control relevant clocks and environment settings, and order concurrent steps with synchronization. Require bounded waits with actionable diagnostics. Elapsed time or retries alone MUST NOT establish correctness.
- **Database resources.** Document the real-database suite invocation for local and CI use. An explicitly selected suite MUST fail with a diagnostic if its environment is missing or unusable. Follow [ADR-0023](../decisions/ADR-0023-testing-infrastructure-strategy.md) for run-scoped provisioning, authenticated readiness, and cleanup. PostgreSQL uses a disposable Compose project per run, a fresh database per stateful case, case-scoped roles and credentials, and a dedicated instance for cases that change cluster-wide state. As SQLite support arrives, use a case-owned temporary database file for persistence and multi-connection scenarios unless shared in-memory behavior is under test.
- **Resource ownership.** Each case MUST release its tasks, sessions, and pools before case resource removal. Tear down run-owned resources on success, failure, and handled cancellation. Preserve the original failure and report cleanup failures with sanitized diagnostics and run identity. Recovery MUST be idempotent and verify ownership before removing resources.

## Exceptions

Record the rationale and alternative evidence when a test layer or TDD step is inapplicable. Missing infrastructure, a skipped suite, and double-based coverage cannot satisfy mandatory real-database or security evidence.

## Enforcement

- Authors MUST record the revision, affected guarantees and test layers, commands or suite selections, relevant features and engine versions or settings, and pass, fail, or skip results. Include reproduction inputs for failures and the Red–Green–Refactor evidence where applicable.
- Reviewers MUST trace affected guarantees to assertions and required evidence, including independent consumer paths where applicable. Coverage is based on the changed contracts and risks. A coverage percentage does not establish any required guarantee.
- Integration MUST be blocked by missing or failing required evidence, unexplained skips, or failures of isolation, repeatability, or security. Resolve the failure and rerun the affected checks.

## References

- [POUCH-00009](https://github.com/forgebyd-io/pouch/issues/9) and [ROADMAP-0001 M03 Engineering Standards](../roadmaps/ROADMAP-0001-project-foundation.md#m03-engineering-standards).
- [PRD-0001](../requirements/PRD-0001-pouch-ecosystem-requirements.md), [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md), and [ADR-0023](../decisions/ADR-0023-testing-infrastructure-strategy.md).
- [ADR-0008 Native Database Drivers](../decisions/ADR-0008-native-database-drivers.md), [ADR-0010 RLS-First Architecture](../decisions/ADR-0010-rls-first-architecture.md), [ADR-0012 Async Runtime Strategy](../decisions/ADR-0012-async-runtime-strategy.md), and [ADR-0016 Connection Pool Architecture](../decisions/ADR-0016-connection-pool-architecture.md).
- [STD-0007 Rust Coding Standard](STD-0007-rust-coding-standard.md), [STD-0011 Workspace Standard](STD-0011-workspace-standard.md), and [STD-0014 Unsafe Rust Standard](STD-0014-unsafe-rust-standard.md).
- [Cargo test targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#tests) and [Tokio's test clock](https://docs.rs/tokio/latest/tokio/time/fn.pause.html).
- PostgreSQL reference behavior for the [frontend/backend protocol](https://www.postgresql.org/docs/18/protocol.html), [row security](https://www.postgresql.org/docs/18/ddl-rowsecurity.html), and [transaction isolation](https://www.postgresql.org/docs/18/transaction-iso.html). See also [SQLite in-memory database scope](https://www.sqlite.org/inmemorydb.html).
