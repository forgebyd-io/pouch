# ROADMAP-0001: Project Foundation

| Metadata      | Value      |
| ------------- | ---------- |
| Status        | Active     |
| Supersedes    | None       |
| Superseded By | None       |
| Created At    | 2026-12-24 |
| Updated At    | 2027-01-02 |

## Overview

Establish the product requirements, ecosystem architecture, engineering standards, and development infrastructure that Pouch needs before component implementation begins. The foundation is complete when contributors can build and validate a minimal workspace and take authorized work through the repository workflow.

## Goals

- Approve a product and architecture baseline for independently consumable crates, with RLS-first, PostgreSQL-first, and Tokio-first design and database-specific behavior owned by the corresponding crates.
- Establish engineering standards that prioritize security, correctness, performance, maintainability, and developer experience in that order.
- Give contributors a reproducible workspace, test infrastructure, and a common set of quality checks for Linux, WSL, and CI.
- Verify the operational workflow in order: `plan → implement → delivery → integrate → cleanup`. Apply TDD with Red–Green–Refactor where applicable.

## Non-Goals

- Database functionality, speculative interfaces, crate publication, and product-level performance optimization.
- Detailed component specifications, exact APIs, algorithms, and product implementation mechanisms. Subsequent roadmaps will address these.
- Database-specific development commands and advanced automation until a later milestone needs them.

## References

- [Project instructions](../../AGENTS.md) and [contribution guide](../../CONTRIBUTING.md) for workflow, review, and authorization.
- [Project README](../../README.md#ecosystem) for the planned crate roster.
- [Accepted decisions](../decisions/README.md) and [active standards](../standards/README.md) for the approved repository conventions.
- [Common documentation conventions](../README.md#convention) and [document templates](../templates/README.md) for naming, metadata, and indexes.
- [Milestone Convention](../standards/STD-0004-milestone-convention.md) and [Issue Convention](../standards/STD-0006-issue-convention.md) for assigning and closing tracked work.

## Dependencies

- Complete Project Scaffolding and verify that the repository policies, documentation templates, GitHub templates, and operational skills are ready for ticket-driven work.
- Initialize Git and establish the GitHub repository with `develop` for development and `main` for stable releases. Verify the baseline GitHub settings required to track, review, and integrate authorized work, including the approved label catalog and private vulnerability reporting before public intake opens. M07 establishes and verifies the foundation quality gates and their branch protection requirements.
- Verify these prerequisites and obtain project owner approval before activating the roadmap. Once active, associate each implementation ticket with exactly one GitHub milestone under the milestone standard.
- Allocate PRD, ARCH, ADR, and STD identifiers when each document is created, continuing the relevant series from the existing index. Maintain the affected indexes as documents are added.

## Milestones

| ID  | Milestone                                             | Dependencies                      | Status  |
| --- | ----------------------------------------------------- | --------------------------------- | ------- |
| M01 | [Product Requirements](#m01-product-requirements)     | Not applicable                    | Completed   |
| M02 | [System Architecture](#m02-system-architecture)       | M01                               | Completed   |
| M03 | [Engineering Standards](#m03-engineering-standards)   | M02                               | Completed |
| M04 | [Cargo Workspace Setup](#m04-cargo-workspace-setup)   | M02, M03                          | Completed |
| M05 | [Development Tooling](#m05-development-tooling)       | M04                               | Completed   |
| M06 | [Testing Infrastructure](#m06-testing-infrastructure) | M04, M05                          | Completed   |
| M07 | [CI/CD Infrastructure](#m07-cicd-infrastructure)      | M05, M06                          | In Progress |
| M08 | [Foundation Validation](#m08-foundation-validation)   | M01, M02, M03, M04, M05, M06, M07 | Pending |

### M01: Product Requirements

#### Objective

Define the product outcomes and constraints that guide ecosystem design.

#### Deliverables

- PRD — Pouch Ecosystem Requirements

#### Acceptance Criterions

- The approved PRD identifies target users and use cases, states ecosystem goals and exclusions, and defines verifiable acceptance criterions for the stated requirements.
- The requirements reflect the confirmed design principles and establish a scope that M02 can trace to architectural responsibilities.

#### Issues

- [POUCH-00001 — Establish Ecosystem Requirements](https://github.com/forgebyd-io/pouch/issues/1)

### M02: System Architecture

#### Objective

Define the ecosystem boundaries and record the architectural decisions that guide component work.

#### Deliverables

- ARCH — Pouch Ecosystem Architecture
- ADR — Modular Ecosystem Architecture
- ADR — Native Database Drivers
- ADR — Dependency Management
- ADR — RLS-First Architecture
- ADR — Database Implementation Strategy
- ADR — Async Runtime Strategy
- ADR — Prepared AST Query Architecture
- ADR — ORM Architecture
- ADR — Schema Management Architecture
- ADR — Connection Pool Architecture
- ADR — Telemetry Architecture
- ADR — Mock Testing Architecture
- ADR — Workflow Orchestration Architecture
- ADR — Error Handling Architecture

#### Acceptance Criterions

- The approved ARCH traces its design to the PRD and maps all 16 crates in the README roster to their responsibilities and allowed dependency directions. It distinguishes `pouch` as the unified entry point that composes the ecosystem from `pouch-workflow` as the crate that owns workflow orchestration.
- The architecture preserves independent crate consumption and database-specific ownership and shows how RLS-first, PostgreSQL-first, and Tokio-first constraints apply.
- All 14 ADRs are accepted, linked from the architecture, and consistent with the PRD and confirmed project decisions.

#### Issues

- [POUCH-00002 — Establish Core Architectural Decisions](https://github.com/forgebyd-io/pouch/issues/2)
- [POUCH-00003 — Establish Component Architectural Decisions](https://github.com/forgebyd-io/pouch/issues/3)
- [POUCH-00004 — Establish Ecosystem Architecture](https://github.com/forgebyd-io/pouch/issues/4)

### M03: Engineering Standards

#### Objective

Establish the engineering policies and enforcement criteria required to build and maintain the foundation.

#### Deliverables

- ADR — Rust Toolchain Strategy
- ADR — Workspace and Versioning Strategy
- ADR — Testing Infrastructure Strategy
- ADR — CI/CD Strategy
- STD — Rust Coding Standard
- STD — Public API Standard
- STD — Dependency Standard
- STD — Security Standard
- STD — Unsafe Rust Standard
- STD — Error Handling Standard
- STD — Testing Standard
- STD — Performance Standard
- STD — Code Documentation Standard
- STD — Workspace Standard
- STD — Versioning and Changelog Standard
- STD — CI/CD Standard

#### Acceptance Criterions

- All four strategy ADRs are accepted and all 12 standards are active. Each standard defines its scope, required practices, and how those practices are verified.
- The standards align with the architecture and current repository conventions. The testing standard preserves Red–Green–Refactor where applicable, and the CI/CD standard defines the mandatory quality gates that M05 and M07 will enforce.

#### Issues

- [POUCH-00005 — Establish Toolchain and Workspace Strategy](https://github.com/forgebyd-io/pouch/issues/5)
- [POUCH-00006 — Establish Testing Infrastructure Strategy](https://github.com/forgebyd-io/pouch/issues/6)
- [POUCH-00007 — Establish Rust Engineering Standards](https://github.com/forgebyd-io/pouch/issues/7)
- [POUCH-00008 — Establish Security and Dependency Standards](https://github.com/forgebyd-io/pouch/issues/8)
- [POUCH-00009 — Establish Testing and Performance Standards](https://github.com/forgebyd-io/pouch/issues/9)
- [POUCH-00010 — Establish Versioning and Changelog Standard](https://github.com/forgebyd-io/pouch/issues/10)
- [POUCH-00011 — Establish CI/CD Conventions](https://github.com/forgebyd-io/pouch/issues/11)
- [POUCH-00030 — Protect reviewed merge inputs on develop](https://github.com/forgebyd-io/pouch/issues/30)

### M04: Cargo Workspace Setup

#### Objective

Provide a minimal, consistent Cargo workspace that matches the approved ecosystem design.

#### Deliverables

- Cargo workspace and all 16 minimal crate foundations with a consistent structure.
- Configured Rust edition, toolchain, and minimum supported Rust version (MSRV).
- Shared dependency and lint configuration.

#### Acceptance Criterions

- Cargo workspace metadata matches the approved architecture roster by crate name. Each of the 16 ecosystem crates checks individually and the workspace checks as a whole under the configured toolchain and declared MSRV.
- Manifests and crate structure follow the approved workspace, dependency, and lint requirements. The foundations contain only the scaffolding needed for the workspace and independent crate consumption.

#### Issues

- [POUCH-00012 — Initialize Cargo Workspace](https://github.com/forgebyd-io/pouch/issues/12)

### M05: Development Tooling

#### Objective

Give contributors and CI a common command interface for workspace validation.

#### Deliverables

- Cargo aliases and centralized `xtask` infrastructure, with the `xtask` alias configured in `.cargo/config.toml`.
- Formatting, Clippy, dependency auditing, and changelog tooling.
- The following minimum command interface.

| Command             | Responsibility                          |
| ------------------- | --------------------------------------- |
| `cargo xtask fmt`   | Formatting                              |
| `cargo xtask lint`  | Clippy and lint checks                  |
| `cargo xtask check` | Workspace compilation checks            |
| `cargo xtask test`  | Test execution                          |
| `cargo xtask doc`   | Documentation generation and validation |
| `cargo xtask audit` | Dependency security and license checks  |
| `cargo xtask ci`    | Execute all mandatory quality gates     |

#### Acceptance Criterions

- From the workspace root on Linux and WSL, all seven commands run through the configured alias and perform their listed responsibilities. Changelog tooling supports the approved classification convention.
- The commands use consistent argument conventions, help output, error reporting, and exit codes. Verify a successful run returns zero and representative invalid input and failed checks return non-zero with actionable errors.
- `cargo xtask ci` runs every mandatory workspace quality gate defined in M03 and propagates a failing gate to the caller with a non-zero exit code. CI/CD can call the same commands directly.

#### Issues

- [POUCH-00013 — Establish Development Tooling](https://github.com/forgebyd-io/pouch/issues/13)
- [POUCH-00014 — Establish Centralized Command Infrastructure](https://github.com/forgebyd-io/pouch/issues/14)

### M06: Testing Infrastructure

#### Objective

Make integration tests and benchmark runs reproducible and isolated.

[ADR-0023](../decisions/ADR-0023-testing-infrastructure-strategy.md) defines the strategy for this milestone.

#### Deliverables

- Docker-based database testing environments.
- Test isolation and environment lifecycle management.
- Shared fixtures and integration testing infrastructure.
- Reproducible benchmarking infrastructure.

#### Acceptance Criterions

- A clean checkout can start the documented database test environments, run a representative integration smoke test with shared fixtures, and tear down the environments.
- Repeated runs start from clean state, concurrent runs keep their test state isolated, and a failed run can be cleaned up and rerun.
- A benchmark smoke run can be repeated with the same documented inputs and settings and produces results with enough recorded configuration to compare runs.

#### Issues

- [POUCH-00015 — Establish Database Testing Infrastructure](https://github.com/forgebyd-io/pouch/issues/15)
- [POUCH-00016 — Establish Benchmarking Infrastructure](https://github.com/forgebyd-io/pouch/issues/16)

### M07: CI/CD Infrastructure

#### Objective

Enforce the approved quality and contribution gates on GitHub.

#### Deliverables

- GitHub Actions workflows with automated quality gates that reuse the centralized `xtask` commands.
- DCO enforcement, dependency automation, and branch protection following approved repository standards.

#### Acceptance Criterions

- Workflows invoke the same `xtask` commands used locally. Validation logic is maintained in `xtask`, and a failed command fails its CI check.
- Required checks and branch protection enforce the approved branch routing, review, DCO sign-off, and merge conventions. Verify that missing required checks or missing sign-offs block integration.
- Dependency automation is enabled and submits changes through the same applicable review and quality gates.

#### Issues

- [POUCH-00017 — Establish CI/CD Infrastructure](https://github.com/forgebyd-io/pouch/issues/17)
- [POUCH-00018 — Establish Repository Rulesets](https://github.com/forgebyd-io/pouch/issues/18). See the [protected branch procedures and acceptance evidence](../../CONTRIBUTING.md#protected-branch-integration).
- [POUCH-00041 — Revise macOS ARM64 Validation Policy](https://github.com/forgebyd-io/pouch/issues/41), integrated in [PR #42](https://github.com/forgebyd-io/pouch/pull/42).
- [POUCH-00043 — Verify and populate the native macOS ARM64 CI cache](https://github.com/forgebyd-io/pouch/issues/43). This M07 maintenance follow-up does not block POUCH-00017 closeout.
- [POUCH-00044 — Record the M07 ARM64 cache follow-up](https://github.com/forgebyd-io/pouch/issues/44), integrated in [PR #45](https://github.com/forgebyd-io/pouch/pull/45).

### M08: Foundation Validation

#### Objective

Verify that the documentation, workspace, infrastructure, and operational workflow are ready for subsequent roadmaps.

#### Deliverables

- Validation evidence for documentation completeness and consistency, architecture conformance, and engineering standards compliance.
- Validation evidence for the workspace, local development and test infrastructure, centralized commands, and GitHub CI/CD.
- An end-to-end record of the operational skill workflow for a representative authorized foundation ticket.

#### Acceptance Criterions

- Verify that all 32 documentation deliverables are present in their required lifecycle states, follow their templates, use valid links, and appear in their corresponding indexes. Resolve inconsistencies with the approved requirements, architecture, decisions, and standards.
- Verify the 16 crate foundations and reproducible test and benchmark smoke runs. Record results for all seven centralized commands on Linux and WSL and confirm that mandatory CI checks pass on a valid change and block a change that fails a required gate.
- Trace a representative ticket through `plan → implement → delivery → integrate → cleanup`. Verify recorded plan review and owner authorization, implementation validation and independent review, pull request delivery, final integration review and owner approval, ticket closure after a successful merge, and branch cleanup.

#### Issues

Pending creation through `plan`.

## Risks

- Incomplete bootstrap settings can prevent ticket assignment, reviews, or integration. Verify activation prerequisites before starting milestone work.
- Overlapping orchestration responsibilities can blur crate boundaries. Verify the respective ownership of ecosystem composition and workflow orchestration in M02 before setting up the workspace.
- Local and CI checks can diverge if validation is duplicated. Keep validation in `xtask` and verify the same checks and failure propagation across Linux, WSL, and CI.
- Shared database state or inconsistent benchmark inputs can make failures difficult to reproduce. Verify clean setup, isolation, cleanup, and repeatability with recorded inputs.
- Early component APIs can turn provisional designs into dependencies. Review architecture deliverables for clear boundaries and keep crate foundations minimal.

## Completion Criterions

- M01 through M08 are completed, with evidence that every milestone acceptance criterion was satisfied and the associated implementation tickets were integrated and synchronized under the approved workflow.
- The 32-document baseline, all 16 minimal crate foundations, and the local and CI quality gates are verified together. M08 records the results and resolves any blocking findings.
- The project owner confirms completion. The roadmap and its index entry reflect the completed status.
