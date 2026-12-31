# ADR-0025: macOS ARM64 Validation

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-31 |
| Updated At | 2026-12-31 |

## Context

The M07 rollout established a four-platform native matrix. Hosted Apple Silicon jobs were repeatedly cancelled in the runner queue during the cold and warm cache comparison. Pouch needs reliable validation for regular changes and native Apple Silicon evidence for changes with platform-dependent behavior and for stable releases.

## Decision Drivers

- Preserve native Linux x64, Windows x64 and Intel macOS validation for full runs.
- Detect Apple Silicon compilation, lint and linking failures in full validation.
- Require native Apple Silicon where runtime differences matter.
- Keep evidence tied to the exact revision and distinguish cross builds from native execution.

## Considered Alternatives

- **Require the four native runners for every full run.** This gives the widest runtime coverage and every change waits for Apple Silicon capacity.
- **Run Apple Silicon only by manual request.** This avoids routine queue delays and leaves required runtime coverage dependent on maintainers remembering to request it.
- **Require Intel-to-Apple Silicon cross-validation and select native coverage by risk and release route.** This maintains a mandatory Apple Silicon build gate and preserves native execution for sensitive changes and stable releases.

## Decision

Full validation runs natively on Linux x64, Windows x64 and Intel macOS. The Intel runner also uses the Apple SDK to check and lint `aarch64-apple-darwin`, compile and link tests, and compile benchmarks through `xtask`. The cross gate cannot satisfy a native runtime requirement.

Require native Apple Silicon for platform-sensitive and uncertain changes on pull requests, and for stable release validation. The risk scope includes unsafe Rust, SQLite FFI, native database drivers, architecture-specific behavior, memory alignment, atomic operations, platform-specific I/O, native dependencies, and shared infrastructure affecting those areas or their validation. GitHub Actions uses the approved PR bootstrap to classify the complete changes. Routine `develop` push validation uses the three native runners and the cross gate. Maintainers can request a separate native run through manual dispatch.

## Rationale

The Intel job can build and link Apple Silicon targets using its Xcode toolchain. A separate native requirement preserves execution evidence for platform risk and release candidates. A conservative allowlist makes uncertain changes require native execution and limits the effect of runner scarcity on regular pull requests.

## Consequences

Required Apple Silicon jobs still depend on GitHub-hosted runner availability. Provisioning, execution or validation failures in a required job block integration. The deferred native Apple Silicon cold/warm cache comparison and trusted manual cache population are tracked in [POUCH-00043](https://github.com/forgebyd-io/pouch/issues/43). ADR-0024 continues to govern centralized CI validation and rollout.

## References

- [ADR-0024 CI/CD Strategy](ADR-0024-ci-cd-strategy.md)
- [STD-0018 CI/CD Standard](../standards/STD-0018-ci-cd-standard.md)
- [POUCH-00017 rollout](https://github.com/forgebyd-io/pouch/issues/17) and [POUCH-00041 corrective implementation](https://github.com/forgebyd-io/pouch/issues/41)
- [Rust macOS target support](https://doc.rust-lang.org/rustc/platform-support/apple-darwin.html)
