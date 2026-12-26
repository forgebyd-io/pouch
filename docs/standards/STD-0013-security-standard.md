# STD-0013: Security Standard

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Overview

Defines security requirements at Pouch's database, privilege, and sensitive data boundaries.

## Goals

Preserve PostgreSQL policy enforcement, use least-privilege defaults, prevent sensitive data disclosure, and handle vulnerability reports privately.

## Non-Goals

Role provisioning, session reset implementation, transport and secret storage mechanisms, telemetry schemas, and audit configuration.

## Scope

Standalone crates, composed workflows, repository tooling, and project-controlled development, test, and diagnostic surfaces.

## Terminology

An application path performs operations with privileges subject to the relevant PostgreSQL row policies. An administrative path manages schema or policy with separately scoped privileges. Sensitive data includes secrets, credentials, credential-bearing connection details, bound values, row contents, and tenant identifiers or metadata when disclosure crosses an authorized boundary.

## Standards

- **RLS and privilege separation.** PostgreSQL policies MUST govern reads and writes on RLS-protected data across standalone and composed operations. Application connections MUST use a role subject to those policies for the protected relations. Exclude superusers, roles with `BYPASSRLS`, and effective ownership privileges that bypass enforcement. Schema or policy changes MUST use a distinct, explicitly selected administrative access path. Default application, introspection, and administrative access MUST each use only the privileges required for the operation. Application filters MAY narrow a result while PostgreSQL remains the authorization authority.
- **Secure defaults.** An application path MUST reject execution when its required authorization context is missing, invalid, or cannot be established. It MUST preserve the effective role and policy-relevant context through pool checkout, transaction boundaries, retries, and workflow composition. Reuse a connection only when it is verified suitable for the receiving operation. Treat unknown or mismatched context as unsuitable and disallow fallback to privileged access. Remote database connections MUST default to authenticated, encrypted transport and verify server identity. Under those defaults, failure to establish the protected connection MUST abort the connection attempt without a weaker fallback.
- **Input boundaries.** Preserve the separation of runtime values from executable query structure through preparation and execution under [ADR-0013](../decisions/ADR-0013-prepared-ast-query-architecture.md). Use the engine's parameter facility for data values. Validate and safely represent dynamic structural elements such as identifiers before execution.
- **Sensitive data.** Limit collection, access, copying, and retention to the intended operation or explicitly authorized purpose. Restrict credential access to the component or operator that requires it. Real credentials and production data MUST be excluded from repository content, examples, fixtures, and build artifacts. Use synthetic test markers or placeholders. Exclude secrets, bound values, and row contents from logs, traces, metrics, diagnostic exports, and debug output. Allow only diagnostic metadata safe for the recipient and the applicable tenant or administration boundary. Apply [STD-0009](STD-0009-error-handling-standard.md) to error contracts and [ADR-0017](../decisions/ADR-0017-telemetry-architecture.md) to optional telemetry.
- **Vulnerability handling.** Receive and handle non-public vulnerability reports through the private channel defined by [STD-0006](STD-0006-issue-convention.md). Keep sensitive report evidence and remediation discussion restricted to authorized participants. Record affected components and supported configurations, impact, remediation ownership, and verification evidence in the private record. If credentials are exposed, restrict further disclosure and coordinate revocation or rotation with the credential owner. Use the [Dependency Standard](STD-0012-dependency-standard.md) for advisory and dependency remediation checks.

## Exceptions

An emergency administrative operation MUST remain on the authorized administrative path with separately scoped access. There are no exceptions to RLS enforcement for application paths, privilege separation, sensitive data protection, or private handling of non-public reports.

## Enforcement

- For a change to a security boundary, reviewers MUST verify the documented defaults, privileges, authorization context, and protection of each affected data surface. Missing or invalid context and failed default transport verification MUST have negative coverage when their paths change.
- For changes affecting PostgreSQL policy enforcement, exercise the affected standalone or composed paths against real PostgreSQL using distinct application and administrative roles and at least two tenant contexts. Verify permitted reads and writes, policy-restricted reads, and denied writes with separate administrative readback confirming protected rows are unchanged. When connection reuse is affected, exercise tenant transitions and unsuitable connections, including prior administrative or unknown context as applicable.
- For changes to sensitive data handling, place distinct synthetic markers at the affected data origins and check emitted output and artifacts at each affected boundary. Verify error surfaces under STD-0009. A missing security check, privilege escalation, policy bypass, or prohibited disclosure MUST block integration.

## References

- [PRD-0001](../requirements/PRD-0001-pouch-ecosystem-requirements.md), protected application operations and validation outcomes.
- [ARCH-0001](../architectures/ARCH-0001-pouch-ecosystem-architecture.md#security), security boundaries.
- [ADR-0010](../decisions/ADR-0010-rls-first-architecture.md) and [ADR-0016](../decisions/ADR-0016-connection-pool-architecture.md), policy-subject execution and connection reuse.
- [PostgreSQL row security policies](https://www.postgresql.org/docs/18/ddl-rowsecurity.html).
- [PostgreSQL server identity verification](https://www.postgresql.org/docs/18/libpq-ssl.html#LIBQ-SSL-CERTIFICATES), transport security properties.
- [OWASP Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) and [Secrets Management Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html).
