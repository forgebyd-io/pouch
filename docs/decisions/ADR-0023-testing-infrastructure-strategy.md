# ADR-0023: Testing Infrastructure Strategy

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

Pouch needs fast feedback for crate development and evidence for behavior that depends on a database engine. The foundation must give local development and CI the same way to start a clean environment, run tests concurrently, recover from failure, and repeat a benchmark. PostgreSQL is the first supported product database, and its native driver and row policies are part of the behavior under test.

## Decision Drivers

- Verify PRD-0001 FR-001 through FR-003 and NFR-001 through NFR-003 at the appropriate boundaries, including independent crate adoption and policy-subject operations on Tokio.
- Preserve engine-specific behavior in the native drivers and use real databases to verify behavior owned by the engine.
- Give M06 a repeatable lifecycle with bounded waits and cleanup scoped to resources owned by each run.
- Make benchmark settings and results comparable while preserving the approved stable Rust toolchain and crate dependency boundaries.

## Considered Alternatives

| Area | Alternatives and trade-offs |
| --- | --- |
| Environment | A manually managed database has low startup cost but allows version drift, persistent state, and accidental reuse. Provisioning a container per case, including from a Rust harness, gives a strong boundary at the cost of extra container starts and coupling tests to provisioning. A Docker Compose project per run gives local and CI runners a common service lifecycle that test code can consume. |
| PostgreSQL isolation | Transaction rollback is inexpensive but cannot contain committed work, other sessions, or sequence changes. Schema namespaces are lighter than databases but share database settings and require every connection to use the intended namespace. Fresh databases isolate database-local state, while dedicated instances cover cluster-wide changes. |
| Fixtures | Inline case data keeps intent visible but duplicates common schemas and role setup. A shared mutable database or opaque snapshot makes provenance and reset harder. Versioned fixture recipes retain common setup while creating fresh data for each case. |
| Benchmarks | Timing integration tests mixes setup, assertions, and scheduler noise with the workload. Nightly libtest benchmarking adds a toolchain requirement. Separate stable Cargo benchmark targets can state what they time and control their input and sampling. |

## Decision

### Testing layers

| Layer | What it verifies |
| --- | --- |
| Unit and documentation tests | Deterministic crate-local behavior and public examples. Run without database services and apply Red–Green–Refactor where applicable. |
| Contract and consumer tests | Exercise caller-visible results and failures with test doubles where useful, within the optional mock boundary in ADR-0018. Build standalone query and migration consumers and inspect their dependency graphs alongside the separately composed path. |
| Real-database integration and end-to-end tests | Exercise protocol, encoding, dialect and migration effects, policy enforcement, and session or pool behavior through the responsible native driver. Exercise standalone query, standalone migration, and composed product workflows as they become available. Use Tokio for async database paths. |
| Benchmarks | Measure component or end-to-end workloads through dedicated targets with documented inputs and measurement boundaries. |

Database-free tests run without Docker. Give real-database suites a documented invocation for local and CI use. Selecting such a suite with an absent or unusable environment fails the run with a diagnostic. Keep test support development-only and within the dependency directions in ARCH-0001. Run the standalone consumer checks with only their declared capabilities and features so workspace feature unification cannot mask a missing dependency or an unwanted facade edge.

### Environment and isolation

- M06 provides a disposable Docker Compose project for each PostgreSQL run. Give each project a unique run identity and private network and storage. Use dynamically assigned loopback endpoints when host access is needed. Pin the image by digest and record the database version and settings. The initial baseline and any compatibility matrix are downstream choices.
- Use a fresh database per stateful test case inside the run's PostgreSQL instance. A case may use several connections or commit transactions within that database. A group of steps verifying persistence or migration replay is one case with an explicit owner. Use dedicated instances for cases that change cluster-wide state, such as server settings or role semantics that would affect other cases. Namespace fixture roles per case since PostgreSQL roles are cluster-wide. Scope database access so application credentials cannot connect to another case's database.
- Put MySQL server testing and native SQLite testing under their respective driver roadmaps as those capabilities become supported. SQLite cases that need multiple connections or persistence should use a unique temporary database file unless shared in-memory behavior is itself under test. Plain `:memory:` is scoped to one connection.

### Lifecycle and fixtures

1. The environment runner claims a unique run identity, records the resources it owns, starts the selected services, and waits with a deadline for a database-level readiness check. Fixture setup then verifies authenticated access to the expected test database. Timeouts and partial setup failures produce actionable diagnostics.
2. The case runner provisions the case database and loads versioned, deterministic fixtures. Use explicit migrations, policy definitions, synthetic seed data, and stable identifiers or recorded seeds. Share fixture recipes across suites and let cases declare their variants and expected outcomes. Keep setup separate from assertions, and let migration tests choose their own starting version and apply migrations through the path under test.
3. The administrative path owns provisioning, schema changes, and policy setup. Open application connections separately under a non-owner, non-superuser role without `BYPASSRLS` or access to the administrative role. Seed two distinct tenants so a successful read and write, cross-tenant visibility, and a denied write can be distinguished. Assert the operation-specific outcome, such as zero affected rows or a policy error, and verify the protected rows are unchanged using a separate authorized observation. When testing pooled execution, exercise tenant context across connection reuse as specified in ADR-0016.
4. Release case tasks and close sessions and pools before deleting the case database from a separate maintenance connection. Remove case-owned roles when their database objects and dependencies are gone. The environment runner tears down its project and disposable storage on success, failure, or handled cancellation. Preserve sanitized diagnostics and the original failure alongside any cleanup failure. After interruption or partial teardown, provide idempotent cleanup keyed to verified run ownership. Reject arbitrary or unverified database and Docker targets for destructive cleanup. Report residual resources by run identity so removal can be retried without touching another run.

M06 may use PostgreSQL's own tooling to smoke-test provisioning and fixture loading before the Pouch driver exists. Product evidence for native driver, migration, and RLS behavior comes from the corresponding Pouch paths on a real engine.

### Reproducible benchmarking

- Use stable Cargo benchmark targets with a development-only harness. Select the harness and implement individual workloads downstream. Run database workloads against a dedicated, freshly provisioned environment with the intended native driver and role. Keep unrelated tests and benchmarks off the measurement environment.
- Define the operation under measurement and its reset policy. Keep service startup, data generation, verification, and teardown outside timed samples unless the workload explicitly measures them. Specify warmup, cache state, sampling, and how mutable workloads reset or advance data between measurements.
- Capture the revision, toolchain, dependency lockfile identity, build profile and features, host and resource limits, engine version and settings, fixture version and seed, dataset size, concurrency and pool settings, measurement parameters, units, and raw samples or harness output. Compare runs under matching or explicitly documented changed conditions. The smoke run verifies that the workload and result capture are repeatable under the same settings. Product performance thresholds and representative workloads belong to the Performance Standard and later component work.

## Rationale

The layers keep crate feedback fast while reserving claims about native execution, migrations, session reuse, and row policies for the engine and driver that implement them. One environment per run limits container startup overhead. Fresh databases separate committed case state, and dedicated instances handle changes PostgreSQL shares across databases. Deterministic fixture recipes reproduce the starting state and keep the two-tenant policy assertions explainable. Separate benchmark targets make comparison possible by controlling what is timed and recording conditions that affect the measurements.

## Consequences

- The Testing Standard can define layer selection, per-crate and composed checks, when infrastructure is required, fixture ownership, and expected RLS evidence. The Performance Standard can define benchmark reporting and comparison rules. M06 owns the environment configuration, fixture and lifecycle tooling, smoke tests, and benchmark runner. CI wiring is downstream.
- Fresh databases require provisioning and connection capacity. The M06 runner must bound parallelism and timeouts and report allocation or teardown failures. Dedicated instances carry extra startup cost for tests that need a separate cluster.

| M06 verification scenario | Evidence to collect downstream |
| --- | --- |
| Clean checkout and repeat | Start the pinned environment from documented prerequisites, await readiness, load a shared fixture, verify its known starting state through a representative integration smoke test, and remove the run's resources. Repeat from fresh state without data from the first run. |
| Concurrent runs and cases | Run two invocations on the same host, each with parallel cases using the same fixture names and different marker values. Verify separate endpoints and storage, case-local state and credentials, and continued operation of the other invocation after one tears down. |
| Failure recovery | Fail after partial provisioning and interrupt a run after case allocation. Verify that normal teardown or an explicit run-scoped cleanup clears owned databases, roles, and project resources as applicable. Repeat cleanup, verify a concurrent run is unaffected, then confirm a clean rerun succeeds. |
| Benchmark smoke | Run a small workload twice using the same pinned environment, workload, seed, and measurement settings. Check that both outputs have the workload identity, raw observations with units, and enough configuration to compare results. |

## References

- [POUCH-00006 — Establish Testing Infrastructure Strategy](https://github.com/forgebyd-io/pouch/issues/6)
- [ROADMAP-0001 M03 Engineering Standards](../roadmaps/ROADMAP-0001-project-foundation.md#m03-engineering-standards) and [M06 Testing Infrastructure](../roadmaps/ROADMAP-0001-project-foundation.md#m06-testing-infrastructure)
- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md) and [ARCH-0001 Pouch Ecosystem Architecture](../architectures/ARCH-0001-pouch-ecosystem-architecture.md)
- [ADR-0008 Native Database Drivers](ADR-0008-native-database-drivers.md), [ADR-0010 RLS-First Architecture](ADR-0010-rls-first-architecture.md), [ADR-0011 Database Implementation Strategy](ADR-0011-database-implementation-strategy.md), and [ADR-0012 Async Runtime Strategy](ADR-0012-async-runtime-strategy.md)
- [ADR-0016 Connection Pool Architecture](ADR-0016-connection-pool-architecture.md), [ADR-0018 Mock Testing Architecture](ADR-0018-mock-testing-architecture.md), [ADR-0021 Rust Toolchain Strategy](ADR-0021-rust-toolchain-strategy.md), and [ADR-0022 Workspace and Versioning Strategy](ADR-0022-workspace-and-versioning-strategy.md)
- PostgreSQL 18 reference behavior for [row security](https://www.postgresql.org/docs/18/ddl-rowsecurity.html), [roles](https://www.postgresql.org/docs/18/sql-createrole.html), [schema scope](https://www.postgresql.org/docs/18/ddl-schemas.html), [sequences](https://www.postgresql.org/docs/18/functions-sequence.html), and [database removal](https://www.postgresql.org/docs/18/sql-dropdatabase.html)
- Docker documentation on [project names](https://docs.docker.com/compose/how-tos/project-name/), [startup order and health checks](https://docs.docker.com/compose/how-tos/startup-order/), [published ports](https://docs.docker.com/engine/network/port-publishing/), [image digests](https://docs.docker.com/build/building/best-practices/#pin-base-image-versions), and [project teardown](https://docs.docker.com/reference/cli/docker/compose/down/)
- [SQLite in-memory databases](https://www.sqlite.org/inmemorydb.html) and [Cargo benchmark targets](https://doc.rust-lang.org/cargo/commands/cargo-bench.html)
