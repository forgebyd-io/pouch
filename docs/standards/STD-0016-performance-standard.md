# STD-0016: Performance Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-27 |
| Updated At | 2026-12-27 |

## Overview

Defines how Pouch measures performance, identifies regressions, and evaluates optimizations.

## Goals

Produce comparable measurements for component and end-to-end workloads. Direct optimization toward measured bottlenecks while preserving security, correctness, and crate independence.

## Non-Goals

Select a benchmark harness or profiler, implement workloads or runners, set product-wide targets, or wire automated gates. The [foundation roadmap](../roadmaps/ROADMAP-0001-project-foundation.md#m06-testing-infrastructure) assigns runners and smoke measurements to M06 and CI wiring to [M07](../roadmaps/ROADMAP-0001-project-foundation.md#m07-cicd-infrastructure). Representative workloads and numerical targets belong to later component work.

## Scope

Performance claims, benchmarks, profiling, and performance-sensitive changes affecting Pouch crates, standalone consumers, or composed workflows.

## Terminology

A workload specifies the operation, inputs, and execution conditions being measured. A baseline is the recorded result for a known reference revision under documented conditions. A performance regression is a reproducible, materially adverse change relative to a comparable baseline or an approved workload budget.

## Standards

### Workload design and execution

- **Representative boundaries.** Authors MUST identify the user or component behavior, measured boundary, and relevant metrics and units. Use crate-local workloads for work owned by one crate and end-to-end workloads for claims about native database or composed execution. Cover affected standalone entry points and the facade where the change affects them. State whether connection acquisition, preparation, execution, or result decoding is included. Database workloads MUST use the intended native driver, engine, privileges, and Tokio runtime for async paths. Measure policy-subject operations under policy-subject roles with the relevant policies enabled.
- **Dedicated measurement.** Use stable Cargo benchmark targets with a development-only harness. Preserve the measured crate's supported features and dependency boundaries. A database benchmark MUST use a dedicated, freshly provisioned test environment without unrelated tests or benchmarks. Keep startup, fixture creation, verification, and teardown outside timed samples unless a step is expressly part of the workload. Define warmup, cache state, sample collection, and the reset or progression of mutable data. Validate expected results and record errors or incomplete work before using the measurements to support a claim.
- **Reproduction record.** For every reported comparison, retain the exact commands, workload identity and timed boundary, revision and lockfile identity, Rust toolchain, profile and features, benchmark tool and parameters, host and resource limits, and relevant environment settings. For database workloads, also record engine version and settings, policy and fixture identity, dataset size and distribution, seeds, topology, concurrency, and pool configuration. Report metrics with units, sample counts, observed variability, and raw samples or harness output. The record MUST let another contributor repeat the run without access to credentials or production data. Apply [STD-0013](STD-0013-security-standard.md) to samples, profiles, plans, and diagnostics.

### Regression detection

- **Comparable baseline.** Changes expected to affect a performance-sensitive path MUST identify that path and compare a relevant workload on the candidate and reference revisions. Match conditions that materially affect the result. For intentional workload, environment, or tool changes, record the differences and limit claims to what the comparison can establish. Re-run the baseline under candidate measurement conditions when needed to isolate the code effect.
- **Decision rule.** Before evaluating the result, document the affected metrics and how repeatability and materiality will be judged. Base the rule on workload impact, measured variability, and any approved workload-specific budget. A single observation, an unexplained percentage difference, or timing from a functional test cannot establish a regression or an improvement. Repeat noisy or borderline comparisons under controlled conditions and report inconclusive results when the evidence cannot distinguish signal from variation.
- **Disposition.** Record the baseline and candidate summaries, the change in relevant metrics, and the resulting decision. Resolve confirmed material regressions before integration unless the project owner explicitly accepts a measured trade-off that preserves all mandatory guarantees. A failed approved budget remains a failed gate until it is met or formally revised through its governing process.

### Profiling and optimization

- **Evidence first.** A change justified by performance MUST identify a measured bottleneck or workload constraint. For a bottleneck claim, profile the affected path using a method suited to the metric, such as CPU sampling, allocation or wait analysis, or a database execution plan. Record the profiler, revision, command, workload settings, and observations. Collect profiles separately from comparative timing when instrumentation affects the metric. Run execution-capable database profiling on disposable test data under the intended role and account for side effects.
- **Verify trade-offs.** Compare the focused change with the baseline using the same workload and check related costs where material, such as latency, throughput, memory, or connection use. Run the applicable correctness and security checks from the [Testing Standard](STD-0015-testing-standard.md). Apply the [Rust Coding Standard](STD-0007-rust-coding-standard.md) decision order. Preserve RLS, role and tenant context, transaction semantics, diagnostic redaction, and Tokio executor isolation on the affected paths. Unsafe Rust remains governed by [STD-0014](STD-0014-unsafe-rust-standard.md).

## Exceptions

For documentation and other changes with no affected performance-sensitive execution path or performance claim, record the reason measurements are inapplicable. An explicitly accepted performance trade-off MUST name the affected workload and metrics, provide comparative evidence, and meet the disposition requirements above. Security and correctness requirements remain mandatory.

## Enforcement

- Reviewers MUST verify whether measurement is required and trace each performance claim to its workload, reproducible baseline, comparable candidate results, and decision rule. A repeatable smoke benchmark verifies workload execution and result capture. Product performance claims require representative evidence.
- Integration MUST be blocked by missing required measurements, unsupported claims, unresolved material regressions, or failures of security or correctness evidence. Apply the relevant repository review gates and retain the evidence for the revision under review.

## References

- [POUCH-00009](https://github.com/forgebyd-io/pouch/issues/9) and [ROADMAP-0001 M03 Engineering Standards](../roadmaps/ROADMAP-0001-project-foundation.md#m03-engineering-standards).
- [ARCH-0001 performance boundaries](../architectures/ARCH-0001-pouch-ecosystem-architecture.md#performance), [ADR-0023 Testing Infrastructure Strategy](../decisions/ADR-0023-testing-infrastructure-strategy.md), and [STD-0012 Dependency Standard](STD-0012-dependency-standard.md).
- [Cargo benchmark targets and invocation](https://doc.rust-lang.org/cargo/commands/cargo-bench.html) and [Criterion's measurement and baseline options](https://docs.rs/criterion/latest/criterion/struct.Criterion.html) as a reference for measurement controls.
- [Linux perf documentation](https://perfwiki.github.io/main/tutorial/) and [PostgreSQL EXPLAIN documentation](https://www.postgresql.org/docs/18/using-explain.html) as profiling references.
