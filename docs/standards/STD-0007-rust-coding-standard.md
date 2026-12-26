# STD-0007: Rust Coding Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines how to write and review Rust code in Pouch.

## Goals

Keep code safe, correct, efficient, and straightforward to maintain and use.

## Non-Goals

Public API contracts, error semantics, documentation content, workspace configuration, and the separate security, unsafe Rust, testing, and performance policies.

## Scope

Handwritten Rust source in the Pouch repository, including build scripts, repository tools, tests, examples, and benchmarks. Generated Rust MUST satisfy the applicable compilation, lint, and safety requirements when built or distributed.

## Terminology

An invariant is a property that must hold for an operation or value to be valid. An abstraction gives multiple callers a shared contract, such as a helper, type, or trait.

## Standards

- **Decision order.** When requirements compete, changes MUST prioritize security, correctness, performance, maintainability, and developer experience in that order. The change description MUST explain material trade-offs in that order and cite the evidence used to assess them.
- **Ownership.** Modules MUST keep a coherent responsibility and preserve the component ownership defined in [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md). Share implementation of the same invariant within its owning boundary. A new abstraction MUST have a concrete caller need, such as enforcing an invariant, eliminating duplicated behavior, or implementing an approved substitution boundary. Prefer the simplest implementation that meets that need. For example, keep parsing in a function when its callers use the same implementation and have no need to supply their own parser.
- **Types and lifetimes.** Use Rust ownership to make resource lifetimes apparent. Code MUST preserve invariants at construction and mutation boundaries. Use checked arithmetic or conversions where input-dependent overflow, truncation, or sign changes would violate the contract. Borrow inputs where ownership is unnecessary and the borrow does not needlessly restrict the caller. Give nontrivial clones, allocations, or shared synchronization on a performance-sensitive path a reason tied to the operation.
- **Resource state.** A resource-owning path MUST account for cleanup or safe invalidation after partial initialization, early return, and applicable cancellation. When an async operation moves through a state transition, review the state left at each suspension point before the transition completes. Apply the [Error Handling Standard](STD-0009-error-handling-standard.md) to failure paths and the applicable connection lifecycle contract to reuse.
- **Async execution.** Code MUST follow [ADR-0012](../decisions/ADR-0012-async-runtime-strategy.md). In Tokio async code, keep synchronous blocking I/O, blocking native calls, and long blocking computations off executor threads. A synchronous lock guard MUST be released before suspension. Review other guards held across suspension for lock ordering and progress.
- **Formatting and lints.** Handwritten Rust MUST pass rustfmt on the approved development pin. Rust and Clippy checks MUST pass the configured lint levels on that pin. The [Workspace Standard](STD-0011-workspace-standard.md) owns shared lint configuration and toolchain selection. Suppression MUST follow the exception rules below.

## Exceptions

Unsafe Rust requires prior owner authorization under [AGENTS.md](../../AGENTS.md) and compliance with the applicable unsafe Rust policy. Compiler and lint exceptions for approved unsafe code are governed there. Other Rust or Clippy lint suppressions MUST identify the individual lint, use the narrowest applicable source scope, and record the reason beside the suppression. The reviewer MUST verify why compliance is unsuitable and why the exception preserves the contract. A suppression MUST NOT bypass a security or correctness requirement.

Generated formatting MAY be excluded by documented generator ownership when the source is reproducible and changing the generator is the durable way to change its output. The formatter check MUST still cover handwritten Rust.

## Enforcement

- Run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets` on the development pin. Run the applicable per-package feature and target checks from the [Workspace Standard](STD-0011-workspace-standard.md) for conditional code. Resolve failed checks and address warnings in changed code or record a reviewed exception.
- In review, trace module ownership, ownership transfers, checked operations, and resource release on the touched paths. For async changes, trace blocking work, guards, and cancellation at each affected suspension point. Require focused verification when a change introduces or modifies an invariant. The applicable testing and performance policies govern test and measurement design.

## References

- [Project instructions](../../AGENTS.md), decision order, Rust safety, and review requirements.
- [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md), component ownership, resource contracts, and runtime constraints.
- [ADR-0021](../decisions/ADR-0021-rust-toolchain-strategy.md), toolchain selection.
- [Rust Style Guide](https://doc.rust-lang.org/style-guide/) and [rustfmt checks](https://github.com/rust-lang/rustfmt#checking-style-on-a-ci-server).
- [Rust ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [destructors](https://doc.rust-lang.org/reference/destructors.html), and [Clippy usage](https://doc.rust-lang.org/clippy/usage.html).
- [Tokio guidance on shared state](https://tokio.rs/tokio/tutorial/shared-state#holding-a-mutexguard-across-an-await), blocking and lock scope.
