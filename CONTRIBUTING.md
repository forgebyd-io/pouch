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

## Developer Certificate of Origin

Sign off every commit, including merge and scaffolding commits, with your own name and email. Use `git commit --signoff` (or `git commit -s`) when creating a commit to add the `Signed-off-by` trailer. By signing off, you attest to the [Developer Certificate of Origin 1.1](https://developercertificate.org/), including your right to submit the contribution under the applicable license.

Follow the [commit standard](docs/standards/STD-0001-commit-convention.md) for commit structure and metadata.
