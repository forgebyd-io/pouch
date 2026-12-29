# STD-0017: Versioning and Changelog Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-29 |
| Updated At | 2026-12-29 |

## Overview

Defines how Pouch classifies consumer-facing changes, versions each crate, and prepares, authorizes, and verifies crate releases.

## Goals

Preserve independent crate releases and give consumers enough information to evaluate upgrades, including changes that affect multiple crates.

## Non-Goals

Crate publication for this ticket, release automation, tooling configuration, and Cargo workspace initialization.

## Scope

Pouch ecosystem crate versions and registry releases, and repository and crate changelogs.

## Terminology

The public contract includes the documented API, behavior, feature selections, and support commitments of a crate. A release candidate is the exact crate version and source revision presented for release approval. A compatibility line is a series of versions within a Cargo-compatible version range, such as `1.x` or `0.2.x` for caret requirements.

## Standards

### Versioning

- Each crate MUST own an explicit `[package].version` and start at `0.1.0` as specified in ADR-0022. Assess every affected crate against its previous released public contract under STD-0008, including re-exports, feature defaults, dependency compatibility, and changes to the declared Rust floor.
- A stable crate MUST use a major increment for incompatible changes and a minor increment for public deprecations. Before 1.0, an incompatible change MUST start a new compatibility line. At any version, a compatible addition MUST use `Added` and require a minor increment, and a compatible correction MUST use `Fixed` and require a patch increment. A pre-1.0 minor increment MUST disclose when existing Cargo requirements cannot select it. Each crate MUST apply the highest increment required by its changes. Unaffected crate versions MUST stay unchanged.
- Breaking changes MUST use both commit markers required by STD-0001 and the pull request marker and impact description required by STD-0005. The crate changelog MUST identify the previous contract, the affected consumers, and the migration path or available alternatives. Document MSRV changes with the previous and new floors and the consumer impact.
- Published crate versions MUST be immutable. Correct a published package with a new version selected using the same compatibility rules. If a release is yanked, record the reason and any replacement version.

### Changelogs

- The root `CHANGELOG.md` and each crate's `CHANGELOG.md` beside its manifest MUST be generated with [git-cliff](https://git-cliff.org/docs/). The root file MUST cover notable changes across the repository, including project-wide changes, and use repository releases for its release sections. Each crate file MUST cover notable changes affecting that crate, including changes made outside its directory, and use the crate's own release history and package versions.
- Each changelog MUST follow [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/). Start with `# Changelog` and identify the format and use of Semantic Versioning for crate versions. Keep `## [Unreleased]` above a section for each release in the file's scope, most recent first. Use `## [<version>] - YYYY-MM-DD` for each released version and append ` [YANKED]` to the heading if that version is yanked.
- When a changelog has a released version, link `Unreleased` to the comparison from its latest release to the current development revision. Link each release heading to the comparison with the preceding release in the same changelog. Link the first release heading to its release or source revision. When finalizing a release, move its pending entries under the matching version and release date, update the links, and preserve earlier release sections.
- Changelog generation MUST use the STD-0001 `Changelog` trailer to group entries under the applicable headings `Added`, `Changed`, `Removed`, `Fixed`, `Deprecated`, and `Security`. These cover new capability, changed behavior, removed capability, corrections, deprecations, and security changes, respectively. Use the breaking change markers and compatibility assessment to determine the bump regardless of heading.
- Each entry MUST state the consumer-visible change and reference the originating ticket or commit where disclosure is permitted. Consolidate related commits into one entry per consumer-visible change in each applicable changelog. A `Skip` commit creates no entry or version increment by itself. Use `Skip` for changes without release notes, including integration merge commits. Follow STD-0013 for sensitive security details.

### Release lifecycle

1. **Prepare.** Identify the crate versions, candidate revision, consumer impact, and affected dependency graph. Verify explicit member versions and compatible registry requirements alongside local paths under ADR-0022 and STD-0011. Inspect packaged contents and normalized manifests. Verify each affected crate through fresh consumer resolution and supported builds at its declared MSRV, including affected standalone and composed graphs. Use a suitable staging registry when required sibling versions are unpublished and record any validation blocker.
2. **Approve.** Stable release PRs MUST go from `develop` to `main` and satisfy STD-0005, including independent final integration review and recorded owner approval. Before any stable upload, maintainers MUST confirm successful integration under STD-0005 and verify that `main` contains the authorized release contents. Before publishing any candidate, maintainers MUST obtain explicit owner authorization covering the exact crate names, versions, candidate revision, and target registry. Maintainers MUST renew authorization if any of these change.
3. **Publish.** Maintainers MUST publish required sibling versions before their dependents. Before each upload, they MUST verify that the target registry exposes compatible, usable versions satisfying the packaged dependency requirements, including required features. Maintainers MUST stop the dependent release if a required sibling is unavailable or a prerequisite publication fails. Staging verification does not satisfy target registry availability.
4. **Verify.** Maintainers MUST confirm that each published version is available from the target registry and resolves and builds in an applicable fresh consumer. Maintainers MUST record the crate, version, source revision, registry, authorization, and verification result. If publication is interrupted, reconcile registry state before retrying and stop dependent uploads until their prerequisites are verified.

## Exceptions

Not applicable.

## Enforcement

During implementation and PR review, compare the contract and changelog for each affected crate with its release baseline. Review applicable generated root and crate entries for coverage, format, and trailer classification. Check breaking change disclosures and version and dependency choices. During release review, verify the matching changelog version and date, release links, candidate packages, consumer evidence, dependency order, and applicable approvals. Block publication when required checks or explicit publication authorization are missing.

## References

- [ADR-0022](../decisions/ADR-0022-workspace-and-versioning-strategy.md), independent crate versions and publishable dependencies.
- [ADR-0021](../decisions/ADR-0021-rust-toolchain-strategy.md), toolchains and minimum supported Rust versions.
- [STD-0001](STD-0001-commit-convention.md), commit trailers and breaking change markers.
- [STD-0005](STD-0005-pull-request-convention.md), release PR review and integration.
- [STD-0008](STD-0008-public-api-standard.md), consumer contract checks.
- [STD-0011](STD-0011-workspace-standard.md), workspace, packaging, and isolated consumption.
- [STD-0012](STD-0012-dependency-standard.md) and [STD-0013](STD-0013-security-standard.md), dependency and security obligations.
- [POUCH-00010](https://github.com/forgebyd-io/pouch/issues/10) and [ROADMAP-0001 M03](../roadmaps/ROADMAP-0001-project-foundation.md#m03-engineering-standards).
