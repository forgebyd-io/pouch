# STD-0010: Code Documentation Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines requirements for Rust API documentation, examples, and implementation comments.

## Goals

Make each crate understandable on its own and keep documented contracts aligned with executable behavior.

## Non-Goals

Repository document templates, tutorial structure, and component API design.

## Scope

Rustdoc for ecosystem crates, code examples in that documentation, and maintenance comments in Pouch Rust source.

## Terminology

An intra-doc link refers to a Rust item by its path. A doctest is a code block that rustdoc compiles, runs, or expects to fail compilation according to its attributes.

## Standards

- **Crate entry points.** Each ecosystem crate MUST have crate-level rustdoc describing its purpose, its minimal supported usage, and any relevant features, runtime prerequisites, and database or privilege requirements. Link to the owning documentation for shared and re-exported contracts.
- **Public items.** Public items and externally usable trait items MUST have rustdoc that states their purpose and documents applicable inputs, outputs, and observable guarantees. For re-exports and trait implementations, documentation MAY come from the original item or trait when it accurately covers the exposed behavior. Add context when the entry point changes how consumers configure or use the item.
- **Applicable sections.** Document fallible operations under `# Errors`, reachable intentional panic conditions under `# Panics`, and caller obligations of public unsafe APIs under `# Safety`. Describe circumstances and caller-visible effects. Document relevant cancellation, resource ownership, or partial effects for operations that have those guarantees or risks. Follow the [Public API Standard](STD-0008-public-api-standard.md) and [Error Handling Standard](STD-0009-error-handling-standard.md) for the contracts themselves.
- **Examples.** Each crate and each newly documented usage pattern that requires setup or sequencing MUST show a minimal representative example. Rust examples MUST be doctests when their behavior can be verified in the supported test environment. Use `compile_fail` for an intended compile-time rejection. Use `no_run` for a compilable example requiring live infrastructure or another documented execution prerequisite. Examples MUST use synthetic values or configuration placeholders and preserve the applicable access boundary. For example, a PostgreSQL application example requiring a live server can use `no_run` and describe the policy-subject credentials it expects.
- **Links and maintenance.** Use intra-doc links for reachable Rust items and keep links valid for the feature selections where they appear. Code comments MUST explain non-obvious invariants, ordering, or platform constraints that maintenance depends on. Update affected docs and examples with a behavioral or contract change.

## Exceptions

Use `text` for conceptual fragments that are intentionally illustrative and label their purpose. Use `ignore` on a Rust example only when it cannot be compiled as a doctest, with a reason and an applicable alternative verification method next to the example. Document and review each such exception.

## Enforcement

- On the development pin, run `cargo doc --workspace --no-deps` and `cargo test --workspace --doc` for applicable library targets. Run per-package variants for relevant documented feature and target selections supported by the commands. The [Workspace Standard](STD-0011-workspace-standard.md) defines the shared broken-link lint and the supported build matrix. A broken link or failing doctest MUST be fixed before acceptance.
- Inspect rendered docs for new or changed public items, re-exports, and crate entry points. Verify coverage, section accuracy, and exception rationale by comparing with the contract and implementation. Run applicable alternate example checks when a doctest cannot verify the stated behavior. For a live database example, execute its behavior through the applicable integration verification when that infrastructure is available.

## References

- [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md), interfaces and component ownership.
- [Rust API Guidelines on documentation](https://rust-lang.github.io/api-guidelines/documentation.html).
- [Rustdoc tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html) and [intra-doc links](https://doc.rust-lang.org/rustdoc/write-documentation/linking-to-items-by-name.html).
- [Cargo doc](https://doc.rust-lang.org/cargo/commands/cargo-doc.html) and [Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html).
