# Phase 2b gate (WP 2b.5)

Run inline by the orchestrator, 2026-11-24, against the phase 2b handoff Part G and Part Z. Catalogue `capability-map` 1.0.0 is signed (WP 2b.2b), so every capability path was exercised.

## Done

| Check | Result |
|---|---|
| Canary (Part G, required) | Pass. `phase2b_exit_and_canary` (aegis-api, Docker): `AEGIS-CANARY-<random>` in `env`, `headers` and `args` values and in an invalid-JSON upload; after confirm, `pg_dump --data-only` of the whole database, every API reply of the test and the log capture at `trace` contain no canary. Browser version (`e2e/phase2b-exit.spec.ts`) also checks the imports page. |
| Exit test (Part Z) | Pass, API form and browser form on the dev stack. The agent's profile gains techniques once the tools list maps `execute_command` to `shell_exec`; badges show file name and SHA-256; `credentials_in_configuration` true only on the stdio server. |
| Hostile files | 1 MiB + 1 byte refused before parsing (413, API and parser); nesting 200 deep refused; 10 000 servers `too_many_items`; duplicate keys, `__proto__`, bidi and zero-width characters parsed as plain names with invisible characters dropped; names truncated to 200 and descriptions to 5000 characters (`long_strings_truncated`, added at the gate); prompt-injection and `<script>` in tool descriptions shown as text (vitest review-queue test, browser exit test). |
| Upload path (`routes/imports.rs`) | Body capped at 1 MiB + 16 KiB before multipart parsing; file part needs a name, cleaned with the evidence cleaner and cut to 120 characters; only five named parts, each once, text parts 1 to 200 characters; empty file refused; file content never stored or logged. |
| Tenant isolation | `import_runs` and `import_proposals` are in the RLS suite (`aegis-db/tests/isolation.rs`); cross-tenant read and decide are 404 in the exit test. |
| Sets only grow | `aegis-scan` `sets_only_grow` and `aegis-db` `create_decide_cascade_union_reconfirm_audit` (a manual value added between upload and confirm is kept). |
| Fuzz (Part G) | Four targets (`detect`, `mcp_config`, `tools_list`, `oauth_scopes`) type-check; CI job `fuzz-scan` added (seeded corpora, 60 s each, `fuzz_seconds` on dispatch for the 1-hour run). Not run locally (Linux nightly). |
| Web | No `dangerouslySetInnerHTML`; file names, descriptions, annotations and notes are text nodes. Accessibility (axe, both themes) includes `/imports`: 0 violations. XSS spec passes. |
| Full checks | Workspace 163 passed, 0 failed (`-j 2`, `--include-ignored`, Docker suites included); fmt, clippy `-D warnings`, cargo deny, OpenAPI fresh, workspace tests including Docker, web lint, typecheck, vitest 27/27, build. |

## Fixed at the gate

| ID | Severity | Finding | Fix |
|---|---|---|---|
| G2b-1 | Medium (test gap) | The exit test's "profile gains" check could never pass: the test agent had no untrusted input, which every agent rule on `effective_capabilities` needs. Hidden while the catalogue was unsigned. | Test agent gets `reads_untrusted_input` and `autonomy: autonomous` (found at 2b.2b). |
| G2b-2 | Low (test gap) | No test for name and description truncation. | `long_strings_truncated` in `aegis-scan/tests/scan.rs`. |
| G2b-3 | Low (CI gap) | The fuzz job ran only the engine targets. | New `fuzz-scan` job. |
| G2b-4 | Low (CI red since 333cd5c) | `authz_matrix` used one session per role for all 82 operations; on a fast runner that passes the per-credential burst (60) and answers 429 where 403 is expected. Local runs were slow enough to pass. | Fresh session per operation (CI push run 45388957830 failed here; every other job, `fuzz-scan` smoke included, green). |

## Open

| ID | Item |
|---|---|
| O1 | Smoke done: CI push run 45395343899 green on every job, `fuzz-scan` 60 s per target included. Open: 1-hour dispatch run 45389001233 (started before G2b-4, so its `rust` job may fail; only the fuzz jobs count). The gate closes when its fuzz jobs pass. |
| O2 | `phase2-exit.spec.ts` heatmap "defended" step flaked once (passed on re-run); likely re-score timing after "Mark implemented". |
| O3 | Running all e2e specs back to back hits the sign-in rate limit; run them one by one. |
| O4 | Catalogue providers hard-coded in the upload form (`ponytail:` comment). |
