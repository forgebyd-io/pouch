# STD-0014: Unsafe Rust Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines the authorization, containment, and safety evidence required for unsafe Rust, including SQLite's C boundary.

## Goals

Keep unsafe code narrowly scoped, make each safety argument reviewable, and provide sound safe APIs over approved native boundaries.

## Non-Goals

SQLite bindings, native linking strategy, FFI implementation, and selection or installation of validation tools.

## Scope

All first-party Rust code, including tests, tooling, and generated bindings compiled by Pouch. Third-party dependencies are evaluated under the [Dependency Standard](STD-0012-dependency-standard.md).

## Terminology

A safety invariant is a condition required to avoid undefined behavior. A safety contract specifies the invariants a caller must uphold and the guarantees on which the caller may rely. FFI is the foreign function interface between Rust and native code.

## Standards

- **Justification and authorization.** Prefer safe Rust. Before introducing or expanding unsafe code, obtain and record project owner authorization under [AGENTS.md](../../AGENTS.md). Identify the boundary, the behavior that requires unsafe code, alternatives considered, and why a safe design is unsuitable. A performance justification MUST include measured evidence and preserve security and correctness. Reassess authorization and evidence when a change expands the approved scope.
- **Containment.** Inherit the workspace `unsafe_code = "deny"` setting under [STD-0011](STD-0011-workspace-standard.md). Limit any local allowance to the individual lint and the smallest applicable source scope. Record its rationale and approval reference next to the allowance. Unsafe operations MUST use explicit, minimal `unsafe` blocks, including in `unsafe fn`. Keep raw bindings and native handles behind the implementing crate's boundary and expose a safe SQLite API.
- **Safety arguments.** Every unsafe block, declaration, and implementation MUST have a nearby `SAFETY:` explanation identifying the relevant invariants and how code, types, synchronization, or a documented caller contract establish them. For an unsafe function or trait, document caller or implementor obligations at the declaration, using `# Safety` for public APIs under [STD-0010](STD-0010-code-documentation-standard.md). The change record MUST describe the invariants shared by multiple sites and the assumptions made about external code. Safe callers MUST be unable to violate those invariants through supported safe operations.
- **Native boundaries.** For SQLite or another authorized FFI boundary, cite upstream API contracts for supported native versions and configurations. Document and enforce ABI and type layout, handle validity and ownership, allocator pairing, pointer alignment and nullability, lengths and initialization, aliasing, encoding, and data lifetimes where applicable. Account for buffers and callbacks retained by the native library, concurrent access and thread affinity, callback lifetime and reentrancy, and allowed unwinding behavior. Justify any manual `Send` or `Sync` implementation against the effective native threading configuration and safe call paths. Specify resource acquisition, any transfer, and exactly which party releases each resource on normal completion, partial initialization, errors, and teardown.
- **Validation.** Map each affected invariant to code inspection and appropriate evidence. Exercise safe entry points for success, invalid inputs, and affected failure, cleanup, lifetime, or concurrency paths. For FFI, include tests against the real native library that cover the affected supported ABI, versions, and threading configurations. Use targeted analysis such as Miri for supported Rust-only cases or native sanitizers for compatible native paths when appropriate to the risk. Record tool coverage, limitations, and evidence used for remaining paths. Tests MUST exercise safe rejection of invalid states without inducing undefined behavior.

## Exceptions

Local lint allowances are permitted only within an owner-authorized boundary that satisfies this standard. Direct SQLite C integration under [ADR-0008](../decisions/ADR-0008-native-database-drivers.md) is eligible for such allowances. Each change still requires justification, safety documentation, validation, and independent approval.

## Enforcement

- The author MUST record the owner authorization, unsafe sites and lint allowances, relevant invariants, and validation evidence in the change record. Check applicable targets and features under workspace lint settings.
- Before integration, an independent reviewer other than the author MUST explicitly approve the safety of the current revision. The reviewer MUST inspect the unsafe operations, contracts, safe callers, applicable native assumptions, lint exceptions, and evidence. Changes that affect this safety argument or its evidence require a renewed approval. Missing authorization, missing or inadequate evidence, and unresolved safety findings block integration even when automated checks pass.

## References

- [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md#security), SQLite confinement and safety boundaries.
- [STD-0007](STD-0007-rust-coding-standard.md), coding and lint policy.
- [Rust Reference on undefined behavior](https://doc.rust-lang.org/reference/behavior-considered-undefined.html), [Rustonomicon FFI guidance](https://doc.rust-lang.org/nomicon/ffi.html), and [Rust 2024 explicit unsafe operations](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html).
- [SQLite binding and buffer lifetime contracts](https://www.sqlite.org/c3ref/bind_blob.html) and [SQLite threading modes](https://www.sqlite.org/threadsafe.html).
- [Miri supported operations and limitations](https://github.com/rust-lang/miri).
