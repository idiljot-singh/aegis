# ADR 0013: Errors, logging and the audit log

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Applies to every crate from phase 0. The audit action catalogue grows with each phase.

## Context

Three different records are often confused:
- **Errors** tell the caller something went wrong and what they can do about it.
- **Logs** help operators find and fix problems. They are short-lived and may be sampled.
- **The audit log** is evidence of who did what, kept for customers and auditors. It must be complete and must not be changeable.

Each needs its own rules, shared by every crate, so that a customer's auditor and our own operators get consistent records.

## Decision

In plain words: errors say what went wrong without leaking internals. Logs are structured, carry a request ID to follow one request through the system, and never contain secrets. Every change to customer data writes an audit entry in the same database transaction as the change, so there is never a change without its record, and the database refuses to edit or delete audit entries.

Technical detail:

**Errors**
- Library crates define their own error enums with `thiserror`. They do not expose another crate's error type in their public API (for example `aegis-data` wraps the YAML library's error into its own variant with a message and location), so libraries can be swapped.
- `anyhow` is allowed only in binaries' start-up and command-line code.
- No panics in library code: `clippy::unwrap_used`, `expect_used`, `panic`, `todo` and `unimplemented` are denied outside tests (phase 0 handoff). Invariants that "cannot fail" return an error anyway.
- The API turns errors into Problem Details (ADR 0010). Database, network and parser internals are never sent to clients; the client gets a stable `code` and the `request_id`, and the full error goes to the log.
- Validation errors are collected and returned together where practical (rule validation, asset attributes), not one at a time.

**Logs**
- `tracing` everywhere. Output is JSON when `AEGIS_LOG_FORMAT=json` (production) and readable text otherwise; the level filter comes from `AEGIS_LOG` (same syntax as `RUST_LOG`, default `info`).
- Every request gets a fresh UUID v7 `request_id`, returned in `X-Request-Id`. An incoming `X-Request-Id` is logged as `upstream_request_id` (truncated to 64 characters), never trusted as ours.
- Standard fields on the request span: `request_id`, `method`, `route` (the route template such as `/api/v1/assets/{id}`, never the raw path), `status`, `latency_ms`, `tenant_id`, `user_id` or `token_id`. On job spans: `job_id`, `job_kind`, `tenant_id`.
- Levels: `error` needs operator action; `warn` is unusual but handled; `info` is one line per request or job; `debug` and `trace` are for development only.
- Never logged: passwords, session IDs, API tokens, LLM and integration keys, OIDC codes and tokens, cookies, `Authorization` headers, request or response bodies, uploaded file contents, LLM prompts and replies. Secret values are wrapped in `secrecy::SecretString` (or an equivalent newtype) whose debug output is `[REDACTED]`.
- Untrusted strings in logs are truncated and escaped (ADR 0011, rule 8).

**Audit log**
- Table `audit_log`, tenant-scoped with RLS. `aegis_app` has `INSERT` and `SELECT` only; a trigger also raises an error on `UPDATE` or `DELETE` so even a misconfigured grant cannot change history. Retention and deletion on tenant offboarding are designed in WP 8.1 (a controlled `aegis_owner` procedure).
- Written by one function in `aegis-db` (`audit::record`) inside the same transaction as the change. If the change rolls back, so does its entry; if the entry cannot be written, the change fails.
- Refused actions (`authz.denied`) and failed sign-ins are written in their own short transaction, because the main one is rolled back.
- Fields: `id` (UUID v7), `tenant_id`, `occurred_at` (database `now()`), `actor_type` (`user`, `api_token`, `system`, `scim`), `actor_id`, `token_id`, `action`, `target_type`, `target_id`, `outcome` (`success`, `denied`, `failed`), `request_id`, `ip`, `user_agent` (truncated to 200 characters), `details` (JSON: changed field names with old and new values for small fields, never secrets or file contents).
- `action` values come from one Rust enum in `aegis-db`, written as `<resource>.<verb>` in `snake_case`. Initial catalogue: `auth.login`, `auth.login_denied`, `auth.logout`, `authz.denied`, `tenant.create`, `tenant.update`, `member.invite`, `member.role_change`, `member.remove`, `token.create`, `token.revoke`, `asset.create`, `asset.update`, `asset.delete`, `asset_link.create`, `asset_link.delete`, `assessment.run`, `control.update`, `control.atlas_id_migrated`, `evidence.upload`, `evidence.download`, `risk.request`, `risk.approve`, `risk.reject`, `risk.expire`, `report.export`, `llm_connection.update`, `integration.update`, `settings.update`. New phases add values; renaming one is not allowed.
- Reads are not audited, except sensitive ones: evidence download, report export, audit log export.
- In phase 7 the audit log can be streamed to the customer's SIEM, which gives an independent copy.

## Consequences

Good:
- No customer data change can exist without its audit entry, by construction.
- Operators can follow one request across API, database and worker with `request_id`.
- A fixed action catalogue keeps SIEM mappings and auditor reports stable.

Bad:
- Audit writes add a little time to every write transaction.
- A database administrator with owner rights could still alter the table outside the application. Tamper evidence (a hash chain over entries) is not built now; add it if a customer's audit requires proof against administrator tampering, or rely on the SIEM copy.
- Storing IP addresses and user agents is personal data processing; retention must be set in WP 8.1 and stated in the privacy documents.

## Alternatives considered

- **Audit from application logs**: simpler, but logs are sampled, rotated and not transactional; entries could be lost while the change persists.
- **Database triggers that audit every row change**: complete, but cannot know the user, token, request ID or intent, and produce noisy entries.
- **Hash-chained audit log now**: tamper-evident, but needs per-tenant serialisation of writes. Deferred, as above.
- **A separate audit service or database**: stronger separation, but loses the single-transaction guarantee and adds infrastructure.
