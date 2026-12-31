# Contributing to Pouch

All contributors are expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Reports and proposals

When public intake is open, use the appropriate [issue form](.github/ISSUE_TEMPLATE) for bug reports, feature proposals, and documentation feedback. Describe the problem, the outcome you want, and any context that would help maintainers assess it. Send vulnerability reports through the [private reporting channels](SECURITY.md).

## Development workflow

1. **Plan.** Before starting ticket-driven work, confirm there is an assigned implementation ticket with an independently reviewed plan and recorded owner authorization. See the [issue standard](docs/standards/STD-0006-issue-convention.md).
2. **Implement.** Work directly in `pouch/` on the ticket’s branch from `develop`. Keep changes within the approved scope, validate the result, and obtain independent implementation review. See the [branch standard](docs/standards/STD-0002-branch-convention.md).
3. **Deliver.** Open a pull request against `develop` using the matching template. Reference the authorized ticket and include validation evidence. See the [pull request standard](docs/standards/STD-0005-pull-request-convention.md) for title, label, and milestone requirements.
4. **Integrate and clean up.** Maintainers verify the integration gates, obtain recorded owner approval, and merge using the approved merge convention. After successful integration, they synchronize the ticket and remove the merged branch. The stable release branch is `main`.

See [AGENTS.md](AGENTS.md) for the workflow stages and the exception for explicitly authorized scaffolding when ticket or Git infrastructure is unavailable. The [standards index](docs/standards/README.md) is the authoritative reference for project conventions.

## Testing and quality gates

Where test-driven development applies, follow Red–Green–Refactor. Add a test and confirm it fails for the expected reason. Make the smallest change that passes it, then refactor and rerun the relevant checks.

Run the required checks for the change and record their results. For Rust changes, run the applicable formatting, lint, and test checks once a Cargo workspace is available. For documentation changes, check links and follow the [documentation conventions](docs/README.md#convention) where applicable. Update affected documentation and indexes.

Integration requires satisfied ticket acceptance criteria, passing validation, completed independent implementation review, DCO compliance, fulfilled documentation and changelog obligations, and resolution of blocking findings. Final integration review and recorded owner approval are required before merging. See the [pull request standard](docs/standards/STD-0005-pull-request-convention.md).

### Local tooling

Run these commands from the workspace root on Linux, WSL, native Windows, or macOS. Rustup selects Rust 1.101.0 and its Rustfmt and Clippy components. Install the compatibility toolchain with `rustup toolchain install 1.85.0 --profile minimal`. Install the verified CLI versions with `cargo install --locked cargo-deny --version 0.21.0` and `cargo install --locked git-cliff --version 2.14.2`, or use equivalent binaries for your platform.

```sh
cargo xtask --help
cargo xtask ci
```

Use [individual xtask commands](xtask/README.md) for focused checks. Rustfmt uses the Rust 2024 style with LF line endings. Clippy uses each manifest's declared Rust floor, checks test code against it, and flags functions with seven or more arguments for review. Lint levels remain defined in the workspace manifest.

The audit fetches current RustSec data and checks the locked graph with all features, including development and target-specific dependencies. It checks license expressions, duplicate versions, wildcard requirements, driver bans under ADR-0008, and dependency sources. Crates.io is the approved registry in the configuration. Git dependency sources require explicit approval. For a failed check, follow the dependency path in the diagnostic and record the resolution under the [Dependency Standard](docs/standards/STD-0012-dependency-standard.md). The allowlist starts with MIT and Apache-2.0. Review additional SPDX terms and their actual obligations before extending coverage. Any supported exception must identify its affected package or advisory and link to its approval and rationale. Vulnerability exceptions also require affected versions and configurations, compensating controls, ownership, and an expiry under STD-0012.

Record the graph revision, RustSec source and revision, audit date, findings, and dispositions. Audit at least weekly once dependencies are present, on relevant advisory notifications, and before applicable integrations. The online command is the routine check. An explicitly offline check fails when the advisory cache is unavailable or older than seven days. Cover native and vendored inputs, license notices, and distribution obligations through the separate evidence required by STD-0012. See the [CI/CD audit cadence](docs/standards/STD-0018-ci-cd-standard.md).

### GitHub Actions validation

Pull requests against `develop` and `main` receive a `CI Gate` check. The workflow verifies incoming DCO trailers and tests GitHub's candidate merge revision. Full validation runs `cargo xtask ci` natively on Linux x64, Windows x64, and Intel macOS. Linux also runs the disposable database suites. Intel macOS runs `cargo xtask platform check macos-arm64` with Xcode to check and lint Apple Silicon code, compile and link its tests, and compile its benchmarks. The all-target native tests exercise Criterion in test mode.

PRs to `main` and platform-sensitive development PRs also require native Apple Silicon. The inspector compares complete incoming and candidate diffs. It allows the portable tier only for audited Query, ORM, and Mock library roots that remain dependency-free and contain simple functions over fixed-width integers or Booleans in both revisions. Unknown paths, changes to relevant infrastructure, and ambiguous scope require native Apple Silicon. A confirmed prose-only edit to existing regular Markdown under `docs/guides/` or `docs/roadmaps/` runs all six quality gates on Linux for PRs to `develop`.

GitHub Actions runs the standard-library Python inspector from the trusted target revision against the exact candidate. An earlier inspector without platform classification selects full validation with native Apple Silicon. The first stable release can use the protected `develop` inspector if `main` has yet to receive the bootstrap. Candidate inspector tests run in a separate step. This lets the job select runners before setting up Rust or building `xtask`. Workflow and inspection-script changes select full validation. Unexpected inspection failures block `CI Gate`. Python is required only for this Actions bootstrap and its tests. Workspace, database, and benchmark validation use `cargo xtask`. See the [approved CI bootstrap exception](https://github.com/forgebyd-io/pouch/issues/17).

Before integration, match the workflow's base, head, and tested revisions to the current candidate. Refresh evidence when the head or target changes and obtain applicable extended results on the current candidate. Follow the review and authorization requirements in the [pull request standard](docs/standards/STD-0005-pull-request-convention.md). Fork contributors may need a maintainer to authorize the Actions run. Record WSL and native Windows or macOS Docker results separately when applicable.

The Validation workflow runs on pushes to `develop` and `main` and by manual dispatch. Pushes to `main` include native Apple Silicon. To add a native Apple Silicon run to a development ref, select **Also run native macOS ARM64 workspace validation** during manual dispatch. Record the exact ref and revision checked. Select **Run validation without restoring a Rust cache** for a cold run. For a comparable warm run, use the same ref and revision with that option off. Record the cache restore log, exact-hit status, and job and workflow durations for each native runner. Trusted pushes to `develop` populate the cache. Every run executes the applicable checks. To collect full Criterion measurements, explicitly enable **Run full Criterion measurements and upload the report**. Reports are available for 14 days and validation failure diagnostics for 7 days.

Dependabot proposes weekly updates to Cargo and GitHub Actions dependencies. Review the proposal and apply accepted changes through an authorized Pouch ticket and the standard PR gates. Reference the proposal and close it after recording its disposition. See the [dependency update procedure](docs/standards/STD-0018-ci-cd-standard.md#dependency-updates).

### Database infrastructure tests

Use the [database testing guide](.docker/README.md) to start, inspect, test, and clean up the disposable PostgreSQL, MySQL, and SQLite environments. Run the smoke with `cargo xtask db-smoke` and the lifecycle suite with `cargo xtask db-test`.

### Changelog previews

Generate a candidate on standard output and review it alongside the existing changelog. The config reads the conventional commit's `Changelog` trailer for classification, omits Skip and unclassified historical commits, and links the ticket or commit. Check each new commit's single required trailer under [STD-0001](docs/standards/STD-0001-commit-convention.md). Review each candidate for consumer impact, breaking-change migration details, and duplicate entries, then incorporate it into the appropriate Unreleased or release section under [STD-0017](docs/standards/STD-0017-versioning-and-changelog-standard.md). Preserve edited entries and prior releases.

```sh
git-cliff --offline --no-exec --config cliff.toml
```

The default tag pattern selects repository tags such as `v1.0.0`. For a crate, select only its release tags, illustrated here with `pouch-query-v0.1.0`. Use the full history to resolve those tag boundaries before filtering commit IDs. This retains tags placed on shared release or merge commits. The example uses Bash and `jq`.

```bash
(
    set -e
    crate=pouch-query
    preview=$(mktemp -d)
    trap 'rm -r -- "$preview"' EXIT

    git log --full-history --no-merges --format=%H HEAD -- "crates/$crate/" > "$preview/ids"
    # Append any reviewed out-of-directory changes affecting this crate by full commit ID.
    # Remove path matches whose effects do not belong in this crate's changelog.

    git-cliff --offline --no-exec --config cliff.toml --context \
        --tag-pattern "^${crate}-v[0-9]+\\.[0-9]+\\.[0-9]+([+-][0-9A-Za-z.+-]+)?\$" \
        > "$preview/all.json"
    jq --rawfile ids "$preview/ids" '
        ($ids | split("\n")) as $selected
        | map(.commits |= map(select(.id as $id | $selected | index($id) != null)))
    ' "$preview/all.json" > "$preview/crate.json"
    git-cliff --offline --no-exec --config cliff.toml --from-context "$preview/crate.json"
)
```

For each affected crate, review changes to shared configuration and sibling crates as well as its own path. When a tag has been yanked, verify the `[YANKED]` marker against registry status when incorporating the candidate. The template recognizes a tag annotation whose text is `YANKED`. The preview commands only read release history and render Markdown.

## Developer Certificate of Origin

Sign off every commit, including merge and scaffolding commits, with your own name and email. Use `git commit --signoff` (or `git commit -s`) when creating a commit to add the `Signed-off-by` trailer. By signing off, you attest to the [Developer Certificate of Origin 1.1](https://developercertificate.org/), including your right to submit the contribution under the applicable license.

Follow the [commit standard](docs/standards/STD-0001-commit-convention.md) for commit structure and metadata.
