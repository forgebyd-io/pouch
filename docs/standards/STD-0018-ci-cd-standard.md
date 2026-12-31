# STD-0018: CI/CD Standard

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-29 |
| Updated At | 2026-12-31 |

## Overview

Defines the checks and evidence required for workspace validation, protected branch integration, dependency updates, and publication authorization.

## Goals

Give contributors and CI the same workspace validation behavior. Make each integration gate verifiable and preserve independent crate releases.

## Non-Goals

Implementing commands or workflows, configuring Dependabot, changing live repository protections, or publishing crates.

## Scope

Pouch workspace validation on Linux and WSL, GitHub Actions, dependency update proposals, and pull requests targeting `develop` or `main`.

## Terminology

A workspace quality gate verifies a property of the candidate contents through `xtask`. A required status check is a GitHub ruleset condition tied to a check reported by an approved source. Integration evidence also includes the commit, review, and authorization records required by STD-0005.

## Standards

### Workspace validation

- Contributors MUST run `cargo xtask ci` from the workspace root before delivery once the command is available. Use the component commands for focused checks. Use the development pin and, where required, the declared MSRV under [ADR-0021](../decisions/ADR-0021-rust-toolchain-strategy.md).
- GitHub Actions MUST run `cargo xtask ci` for PR validation on `develop` and `main`, including when the candidate changes. Actions MUST provision the runner and pass the command result through to the PR check. Keep gate selection, invocations and success criteria in `xtask` to avoid a second implementation in workflow files.
- `cargo xtask ci` MUST execute every applicable workspace quality gate below. The command MUST return non-zero with actionable diagnostics for a failed gate or missing prerequisite of a required gate. It MUST identify failed gates and document any supported conditional coverage. A skipped, stale, cancelled, missing or failed required result cannot satisfy integration. Record the validated revision, toolchain, applicable configurations and results.

| Gate | Entry point | Verification |
|---|---|---|
| Formatting | `cargo xtask fmt` | Check handwritten Rust with rustfmt without modifying the checkout. Apply the generated-source rules in [STD-0007](STD-0007-rust-coding-standard.md). |
| Rust and Clippy lints | `cargo xtask lint` | Verify configured Rust and Clippy levels on the development pin, including shared lint inheritance and applicable source exceptions under STD-0007 and [STD-0014](STD-0014-unsafe-rust-standard.md). |
| Compilation and compatibility | `cargo xtask check` | Check the workspace and standalone packages on the development pin and MSRV, using the lockfile where required. Verify affected supported targets and feature selections, and obtain applicable graph, fresh-consumer and packaging evidence under [STD-0011](STD-0011-workspace-standard.md). Apply its repository-tool exception. |
| Tests | `cargo xtask test` | Run applicable unit and integration suites, including required real-engine and security coverage under [STD-0013](STD-0013-security-standard.md) and [STD-0015](STD-0015-testing-standard.md). An explicitly selected database suite must fail if its environment is unusable. Use the isolation and cleanup defined by [ADR-0023](../decisions/ADR-0023-testing-infrastructure-strategy.md). |
| Documentation | `cargo xtask doc` | Build rustdoc with the shared broken-link lint and run doctests, with applicable package and feature coverage under [STD-0010](STD-0010-code-documentation-standard.md). |
| Dependency audit | `cargo xtask audit` | Check resolved Rust dependencies against current RustSec advisories and check license terms within automated coverage under [STD-0012](STD-0012-dependency-standard.md). Fail on unresolved violations within that coverage, stale or unavailable required data, and expired exceptions. |

- Authors and reviewers MUST record the applicable evidence beyond automated coverage. This includes Red–Green–Refactor and risk-based coverage under STD-0015, API and error contracts under [STD-0008](STD-0008-public-api-standard.md) and [STD-0009](STD-0009-error-handling-standard.md), security and unsafe-code review under STD-0013 and STD-0014, performance evidence under [STD-0016](STD-0016-performance-standard.md), project documentation conformance under [the documentation conventions](../README.md#convention), and versioning and changelog evidence under [STD-0017](STD-0017-versioning-and-changelog-standard.md). Missing mandatory evidence blocks integration under its governing standard.
- Validation of PR code MUST use minimum token permissions and disposable test resources. Keep production data, publication secrets and write-capable credentials outside PR validation jobs. Keep privileged reporting or integration tasks isolated from PR code and its writable resources. Verify workflow permissions, triggers, checkout credential handling and action provenance during review.

### CI platform coverage

- Full pull-request and routine branch validation MUST run natively on Linux x64, Windows x64, and Intel macOS. The Intel macOS job MUST also check the locked Apple Silicon workspace and its packages on the development pin and MSRV, run Clippy against `aarch64-apple-darwin`, compile and link tests, and compile benchmarks without executing the target artifacts. Record this evidence as cross-validation. Linux-only workspace validation may be used for conclusively prose-only development PRs.
- Native Apple Silicon validation MUST pass on the exact candidate for stable release PRs and for changes affecting unsafe Rust, SQLite FFI, native database drivers, architecture-specific behavior, memory layout or alignment, atomics, platform I/O, native dependencies, and relevant shared infrastructure. Unknown or ambiguous change scope requires native validation. PR inspection MUST use the trusted target branch inspector or the protected `develop` inspector while bootstrapping the stable route. Candidate tests MUST remain separate from authoritative classification. Stable branch push validation includes native Apple Silicon.
- Routine `develop` push validation and positively classified portable PRs MAY omit native Apple Silicon. A manual native run reports its actual execution result. Optional runner provisioning MUST stay outside the required PR gate. A required native or cross check that fails, is skipped, is cancelled, or has missing or stale evidence MUST block integration.

### Dependency updates

- Maintainers MUST perform and record a dependency audit at least weekly once the workspace has dependencies, on relevant advisory notifications, and before integration of applicable dependency changes. Verify current advisory and licensing evidence for affected resolved configurations. Cover native, vendored and other inputs outside the automated audit with the upstream and license evidence required by STD-0012. Apply only the temporary vulnerability exceptions allowed by that standard.
- M07 MUST configure Dependabot version updates for the Cargo workspace and GitHub Actions from the default branch, `develop`, on a weekly schedule. Enable Dependabot alerts and security updates where supported. Maintainers MUST triage advisories and proposals, including updates that automation cannot produce, under STD-0012.
- Dependabot PRs are update proposals and MUST remain outside integrated history. Verify their origin from GitHub author metadata. A maintainer MUST route accepted proposals through an authorized implementation ticket and its correctly named branch from `develop` under [STD-0002](STD-0002-branch-convention.md) and [STD-0006](STD-0006-issue-convention.md). Review the proposed dependency and resolution changes, apply them in conforming commits the contributor can genuinely attest, and retain the proposal reference. Use the standard PR gates. Record the disposition of superseded proposals and close them without merging. A bot's commit signature does not establish a DCO attestation.

### DCO and protected branches

- Contributors MUST use genuine DCO sign-offs under [STD-0001](STD-0001-commit-convention.md). M07 MUST provide a GitHub DCO check covering every incoming commit in the PR. A missing or invalid sign-off blocks integration. Integration MUST also verify the required metadata and genuine sign-off of the merge commit under STD-0001 and STD-0005.
- Protect `develop` and `main` with PR-only, merge-commit-only integration, deletion and force-push prevention, stale review dismissal, approval for unattributed changes where required by GitHub, and resolution of review threads. Preserve the existing no-bypass rulesets and all applicable native requirements. Verify implementation PRs target `develop` and stable release PRs go from `develop` to `main`.
- Apply [STD-0005](STD-0005-pull-request-convention.md) to exact reviewed inputs. Both approval paths require independent final review for the exact head SHA and explicit owner integration authorization. Contributor-authored PRs also require eligible non-author approval recorded on GitHub for that revision. Apply the contributor path when owner authorship is unverified. Owner-authored PRs follow the owner path and any applicable native approval requirements. Verify current evidence before the serialized, head-conditioned GitHub merge request and reconcile the recorded merge afterward under STD-0005.
- M07 MUST require the trusted workspace validation and DCO checks on both protected branches once those checks exist and are verified on the applicable PR routes. Verify that the configured checks run for new and updated PRs, identify the intended revision and reporting source, and block integration when required evidence is missing or failing. Cover skipped checks that could otherwise appear successful in GitHub. Before rollout, apply the existing protections and verify applicable evidence under the governing standards. Do not configure placeholders for unavailable checks or waive existing native requirements.

### Publication

- Keep versions and release candidates independent per crate. Follow STD-0017 for changelogs, packaging and fresh-consumer checks, stable branch routing, compatible sibling publication order, and registry verification.
- Publication MUST require explicit owner authorization for the exact crate names, versions, candidate revision and target registry. Confirm stable integration and the authorized contents on `main` for stable releases. Renew authorization when those inputs change. A merge, tag or passing validation run alone cannot trigger publication.

## Exceptions

Only exceptions defined by the governing standards apply. Document their authorization, scope, and evidence where required. Deployment of enforcement follows the M05–M07 roadmap, with current integration obligations in force throughout.

## Enforcement

- Check the recorded local result before delivery and the trusted CI and DCO results before integration once deployed. Compare revision and coverage to the candidate and the checks above. Review the applicable manual evidence, commit metadata, branch routing, approval records and limits under the governing standards. Resolve gate failures and rerun affected checks.
- During M05, exercise passing validation and a representative failed mandatory gate, and verify exit codes and diagnostics. During M07, inspect live rulesets and test passing and blocked PRs for each protected route, including a failed workspace check, missing or skipped check, and missing sign-off. Verify correct treatment of new candidate revisions, the two approval paths and a representative Dependabot proposal that stays blocked from direct merge while its authorized adoption follows normal integration. Verify the workflow sends no publication credentials to PR code and that publication requires the STD-0017 authorization record.

## References

- [ADR-0024 CI/CD Strategy](../decisions/ADR-0024-ci-cd-strategy.md), governing decision.
- [ADR-0025 macOS ARM64 Validation](../decisions/ADR-0025-macos-arm64-validation.md), platform validation policy.
- [POUCH-00011](https://github.com/forgebyd-io/pouch/issues/11), planning and implementation.
- [M05 Development Tooling](../roadmaps/ROADMAP-0001-project-foundation.md#m05-development-tooling), [M06 Testing Infrastructure](../roadmaps/ROADMAP-0001-project-foundation.md#m06-testing-infrastructure), and [M07 CI/CD Infrastructure](../roadmaps/ROADMAP-0001-project-foundation.md#m07-cicd-infrastructure).
- [GitHub Actions secure use](https://docs.github.com/en/actions/reference/security/secure-use) and [GitHub status checks](https://docs.github.com/en/pull-requests/reference/status-checks).
- [Dependabot options](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference) and [Dependabot security updates](https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-security-updates).
