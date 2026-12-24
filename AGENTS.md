# AGENTS.md

## Project

Pouch is a composable Rust database ecosystem.

Independent by design, whole by choice. Carry only what you need.

## Project Structure

- `crates/` — Independently consumable Rust crates.
- `docs/` — Authoritative project documentation.
  - `architectures/` — ARCH documents defining system design, component boundaries, interfaces, and data flows.
  - `decisions/` — ADR documents recording decisions, alternatives, rationale, and consequences.
  - `requirements/` — PRD documents defining product requirements, goals, and acceptance criterions.
  - `standards/` — STD documents defining mandatory conventions, rules, and enforcement.
  - `roadmaps/` — ROADMAP documents defining milestones, deliverables, dependencies, and progress.
  - `guides/` — Procedural and usage guidance; conventions deferred until needed.
  - `templates/` — Canonical document templates.
- `.agents/skills/` — Operational workflows.
- `.codex/agents/` — Codex subagent definitions.
- `.claude/agents/` — Claude Code subagent definitions.
- `.claude/skills/` — Claude Code discovery links to the operational workflows.
- `.github/` — GitHub templates and automation.
- `.cargo/` — Cargo configuration.
- `.docker/` — Development and testing infrastructure.
- `xtask/` — Workspace automation.
- `examples/` — Ecosystem usage examples.

## Subagents

- `researcher` — Investigates specifications, dependencies, alternatives, and risks.
- `reviewer` — Independently evaluates plans, implementations, and integration readiness.

## Skills

Execute the established workflow in order:

| Skill       | Responsibility                                                                                          | Status Label                                 | Issue Lifecycle            |
| ----------- | ------------------------------------------------------------------------------------------------------- | -------------------------------------------- | -------------------------- |
| `plan`      | Create, review, and authorize implementation tickets.                                                   | `status:open` → `status:ready`               | Backlog                    |
| `implement` | Implement, test, validate, and obtain review.                                                           | `status:in-progress`                         | In Progress                |
| `delivery`  | Commit, push, create PRs, and manage revisions and approval.                                            | `status:in-review` → `status:ready-to-merge` | In Review                  |
| `integrate` | Verify gates, record document lifecycle transitions, merge, and reconcile status.                       | `status:merged` or `status:blocked`          | Done upon successful merge |
| `cleanup`   | Synchronize `develop`, remove merged branches and temporary resources, and verify checkout cleanliness. | Unchanged                                    | Unchanged                  |

## Delegation Rules

- The primary agent owns task execution and coordination.
- Delegate technical uncertainties to the researcher.
- Require independent review during planning, implementation, and integration.
- Subagents operate read-only and must not modify repository files, Git state, or remote resources.
- For operational skills, run Codex subagents from a read-only parent session with integrations that cannot write. If the primary session can write, delegate from a separate read-only Codex session in the same checkout and provide the exact artifact and evidence. If read-only delegation is unavailable, report the blocker.
- Invoke skills explicitly unless consecutive stages are authorized.
- When consecutive stages are authorized and the client requires user invocation, read the next stage's canonical `SKILL.md` directly before proceeding.

## Lifecycle Management

### Issues and Pull Requests

- Maintain exactly one `status:*` label per issue and PR.
- Synchronize issue and PR status labels whenever both exist.
- Transition to `status:ready` only after plan approval.
- Retain `status:in-review` during PR discussions and revisions.
- Transition to `status:ready-to-merge` upon explicit PR approval and satisfaction of applicable gates.
- Return to `status:in-review` if subsequent changes invalidate approval.
- Apply `status:merged`, mark the issue Done, and close it only after successful merging.
- Apply `status:blocked` when mandatory progression gates fail, preserving the current issue lifecycle until resolution.
- Follow approved blocker recovery procedures.

### Documents

- Assess applicable document lifecycle obligations at every workflow stage.
- Consult the corresponding `docs/<category>/README.md` for authoritative lifecycle definitions.
- Use only defined statuses and report missing conventions as blockers.
- Synchronize metadata, supersession references, and documentation indexes.
- Persist approval-related lifecycle transitions during `integrate`, immediately before merging.
- Record lifecycle updates through dedicated atomic, DCO-signed commits that clearly describe the transition.
- Push and revalidate lifecycle commits before merging.

### Roadmap Milestones

- `Pending` — Default status upon roadmap creation.
- `In Progress` — Implementation of the first associated ticket has begun.
- `Completed` — All associated tickets are successfully integrated and milestone acceptance criterions are satisfied.

Maintain roadmap issue references, completion statuses, metadata, and indexes. Record milestone lifecycle updates through dedicated commits. For the final associated ticket, prepare the milestone completion update within its integration PR after verifying all other completion conditions.

Close the corresponding GitHub milestone only after successful integration.

### Cleanup

Cleanup may verify lifecycle completion but must never modify document, roadmap, issue, or PR lifecycle states.

## Constraints

### Always

- Prioritize security, correctness, performance, maintainability, and developer experience, in that order.
- Follow RLS-first, PostgreSQL-first, and Tokio-first architecture.
- Preserve crate independence and own database-specific functionality.
- Prefer safe, idiomatic Rust, KISS, DRY, and SOLID.
- Follow TDD using Red–Green–Refactor where applicable.
- Follow approved ADRs, STDs, and applicable requirements.
- Follow document templates, naming conventions, metadata, and lifecycle definitions.
- Verify repository state and preserve existing user changes.
- Report validation results, blockers, and unresolved risks accurately.

### Ask First

- Changing confirmed architectural decisions or standards.
- Expanding authorized scope.
- Introducing unresolved repository-wide policies.
- Introducing unsafe Rust.
- Merging pull requests or publishing releases.
- Performing destructive or irreversible operations.

### Never

- Compromise security or correctness.
- Bypass mandatory validation, review, or approval gates.
- Fabricate evidence, metadata, or validation results.
- Expose credentials or sensitive information.
- Modify unrelated files or discard existing user work.
- Duplicate authoritative documentation unnecessarily.
- Use undefined lifecycle statuses.
- Perform lifecycle updates during cleanup.
- Use Git worktrees.
- Treat proposed or deferred decisions as approved requirements.

## Boundaries

- The project owner retains final decision authority.
- Work directly within `pouch/` and within authorized scope.
- Use `develop` for development and `main` for stable releases.
- Do not progress beyond the authorized workflow stage.
- Follow authoritative standards and skill procedures for detailed operational requirements.
- During scaffolding, explicitly authorized bootstrap work may proceed without GitHub issues or unavailable workflow infrastructure.
