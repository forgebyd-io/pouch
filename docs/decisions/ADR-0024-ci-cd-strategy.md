# ADR-0024: CI/CD Strategy

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-29 |
| Updated At | 2026-12-29 |

## Context

Pouch needs consistent validation for its Cargo workspace and independently consumable crates. GitHub already hosts the repository, pull requests, and branch protections. The foundation roadmap assigns shared validation tooling to M05, reproducible test infrastructure to M06, and GitHub automation and enforcement to M07.

## Decision Drivers

- Give contributors on Linux and WSL the same workspace validation entry point used in CI.
- Verify independent builds, supported features and compiler floors, and affected native database guarantees under the accepted workspace and testing strategies.
- Keep contribution attestations, pull request approval, and publication authorization enforceable at the points where they apply.
- Preserve repository protections and independent crate release decisions.

## Considered Alternatives

- **GitHub Actions with validation defined in workflow files.** Integrates with pull requests and branch protection. Local reproduction would require maintaining equivalent commands or reproducing the workflow runner.
- **External CI with centralized validation.** Can share the same local entry point and offer different runner options. Adds a service, credentials, and an integration for publishing trusted check results.
- **GitHub Actions with centralized validation.** Shares the workspace checks with contributors and uses GitHub's pull request and ruleset enforcement. GitHub runner setup and repository checks still need dedicated configuration.

## Decision

Use GitHub Actions for CI. Run workspace quality gates through `cargo xtask ci` locally and in Actions. Keep check selection, execution, and failure propagation in `xtask`. Actions owns orchestration and reports the result to GitHub. Retain separate GitHub and procedural verification for branch routing, DCO, reviews, and integration under STD-0001, STD-0002, and STD-0005.

Use Dependabot to propose Cargo and GitHub Actions dependency updates. Require applicable validation and authorized ticket-based integration for these changes. Follow STD-0017 for independently versioned crates and explicit approval of each publication candidate.

## Rationale

One entry point keeps validation behavior reproducible across contributor and CI environments. Centralized checks can verify standalone consumers and run the applicable database suites with the isolation defined by ADR-0023. GitHub can enforce reviewable integration on protected branches, while the owner and independent reviewers verify the evidence and authorization tied to the candidate revision.

## Consequences

M05 implements the commands, M06 supplies the test environments, and M07 configures Actions, DCO enforcement, Dependabot, and repository checks. M07 verifies that each check is available and reliable before requiring it in a ruleset. Authorized integration continues under the applicable existing protections and evidence requirements during rollout. Passing CI establishes workspace validation for the tested revision. Publication remains separately authorized under STD-0017.

## References

- [STD-0018 CI/CD Standard](../standards/STD-0018-ci-cd-standard.md), enforcement requirements.
- [ARCH-0001 Pouch Ecosystem Architecture](../architectures/ARCH-0001-pouch-ecosystem-architecture.md), component and dependency boundaries.
- [ADR-0021 Rust Toolchain Strategy](ADR-0021-rust-toolchain-strategy.md), [ADR-0022 Workspace and Versioning Strategy](ADR-0022-workspace-and-versioning-strategy.md), and [ADR-0023 Testing Infrastructure Strategy](ADR-0023-testing-infrastructure-strategy.md).
- [STD-0005 Pull Request Convention](../standards/STD-0005-pull-request-convention.md) and [STD-0017 Versioning and Changelog Standard](../standards/STD-0017-versioning-and-changelog-standard.md).
- [POUCH-00011](https://github.com/forgebyd-io/pouch/issues/11) and [ROADMAP-0001](../roadmaps/ROADMAP-0001-project-foundation.md).
