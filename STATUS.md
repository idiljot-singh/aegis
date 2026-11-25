# AEGIS build status

Read this first in every session. Full plan: `docs/PLAN.md`.

Status values: `todo`, `doing`, `done`, `blocked`. Update after every work package.

## Resume here

Last updated 2026-11-24. WP 1.1 (Architect) is done and checked: `docs/architecture/phase-1-handoff.md` plus ADRs 0017 to 0021 (Proposed). The handoff SQL was applied to a throwaway PostgreSQL 16 container: all DDL runs, and with the B2 grants, tenant isolation, composite-key link checks and the append-only audit log all held.

WP 1.2 done 2026-11-17: rule set aegis-core 1.0.0 (97 rules, 165 of 221 techniques, 56 judged not decidable), vocabulary v1 (48 attributes), review sheet `docs/methodology/review-sheets/rules-1.0.0.md`, reference agents in `rules/reference-agents/`. Orchestrator cross-checked every ATLAS ID and attribute against the pinned file. Unsigned.

WP 1.2b done 2026-11-17: owner approved all of aegis-core 1.0.0. `aegis-cli rules fingerprint` printed the same value as the Curator (`cf0b5f70…0b628`); entry written to `rules/signoff.yaml`, CLI reports "signed". Golden snapshots updated for `signed: true` (only change).

WP 1.3 + 1.6 done and merged 2026-11-17 (eb5dece): engine and CLI. Orchestrator re-ran fmt, clippy, cargo deny, and all tests including the 16 database tests: pass. All 21 reference assets match the Curator's expected results. Not run: fuzz targets (need Linux and nightly). Builder deviations to carry: `Engine` trait implemented in aegis-cli (`BundledEngine`), the API needs the same or a shared home; `tenant create` accepts only 7 invite days and refuses in self-hosted mode until aegis-db gains two small functions; vocabulary values stored sorted, not in file order (phase 2 forms).

WP 1.4 done 2026-11-17 (merged eca31fa): `aegis-db`, migrations 0001-0008, 16 testcontainers tests on PostgreSQL 16 (isolation of every tenant table, append-only, exact privilege list, definer functions). Orchestrator re-ran fmt, clippy, all 48 tests, cargo deny and the session-SET grep. The engine is reached through the `aegis_db::engine::Engine` trait; builder A implements it.

WP 1.5 done and merged 2026-11-17 (cb0954d, b84b806): aegis-api and aegis-net. Orchestrator wired the real engine: the `Engine` adapter moved into `aegis-api/src/engine.rs` (programs may not depend on each other, ADR 0002); `aegis-cli/src/engine.rs` keeps a copy of `rule_set_info` only, which must stay identical. Re-ran fmt, clippy, cargo deny, OpenAPI freshness, and every test including the database and API suites: pass. OIDC uses `jsonwebtoken` 12 instead of `openidconnect` (RUSTSEC-2023-0071 in rsa 0.9), with the relying-party checks written in `crates/aegis-api/src/oidc.rs`; review this at the 1.7 gate.

WP 1.7 gate passed 2026-11-18 (orchestrator, inline): `docs/security/phase-1-gate.md`. No high or critical findings in shipped code. Fixed at the gate: C3 step 4 rule-set check (`aegis_db::atlas::rule_set_exists`), `tenant create --invite-days` and the self-hosted one-tenant check (`OwnerDb::create_tenant_with`, `tenant_count`), exit test on the real engine against the golden results, start-up refusal tests, CI OpenAPI freshness and fuzz smoke job, CI `npm audit` on shipped code only. CI green on every job (run 44293550724), fuzz smoke included, after two CI fixes (missing `forbid(unsafe_code)` in aegis-api main.rs; fuzz set-up moved to libFuzzer `init`). 1-hour fuzz per target passed (CI run 44295399411), G1 closed. After the gate: L1 and L2 fixed (ID token `azp` with several audiences, 10-minute `iat` age), L4 closed with no change (reason in the report), L3 open until picomatch has a fixed release. 1-hour fuzz run per target dispatched as CI run 44295399411 (first dispatch 44294929581 was cancelled by the shared concurrency group, fixed).

Full suite re-run 2026-11-18 after the gate fixes: 98 passed, 0 failed (`-j 2`; an earlier run was stopped by low memory). Next: phase 2, starting with WP 2.1 (Architect).

Sequencing (Architect): `rules/ruleset.yaml` and `rules/vocabulary.yaml` must exist before builders A and C can compile. Root `Cargo.toml` needs the dependencies in the handoff ground rules. CI needs OpenAPI freshness, session-SET grep, testcontainers and fuzz smoke steps.

Carried from the 0.6 gate: L1 no favicon (phase 2); L2 `IdChanges::resolve` compares release names as text (WP 1.2; engine does not depend on it); 7 moderate dev-only npm findings (1.7 gate).

Orchestrator rules: subagents use Sonnet 5.5 and Opus 5.5 only. Verify every agent report by re-running its checks before committing. Commit after each work package and update this file.

**Save rule (most important).** Nothing may exist only in a session. Every agent, the orchestrator included, commits work in progress at each finished step, at least every 5 minutes of work, and right away on any warning that the limit or session is closing. Builders commit to their own worktree branch with the message `WIP WP x.y: done <what>; next <what>`. The orchestrator updates this file before launching agents and when it learns anything new.

**Resume next session (2026-11-24):** WP 2b.1, 2b.2, 2b.3 done and merged. ADR 0032 accepted (platform coverage: tier 1 file import for Copilot Studio, Foundry, Bedrock, Vertex, OpenAI, Agentforce, ServiceNow, framework manifests, A2A cards in WP 5.3; tier 2 live connectors GitHub, Copilot Studio, Foundry, Bedrock, Vertex in 5.4b). Docs as DOCX: `review/docs-docx/` (gitignored), rebuild with `sh scripts/docs-to-docx.sh` (Mermaid rendered to PNG via npx mermaid-cli and local Chrome). OpenTelemetry GenAI trace import noted as future option in PLAN section 9. WP 2b.2b done (catalogue signed, exit test proves the profile gain). WP 2b.4 done (screens, browser exit test passes). WP 2b.5 gate: CI green (run 45395343899); 1-hour fuzz run 45389001233: no crashes, engine job timed out (fixed, re-dispatched). ADR 0031 still Proposed. History: WP 2.5 gate: every check done, report `docs/security/phase-2-gate.md`; the gate closes once the owner signs at least one crosswalk (WP 2.2b; review copies in `review/md` and `review/docx`, gitignored). Fixed at the gate: G2-1 CSP on 304 blanked the app after sign-in, G2-2 vocabulary links shape crashed the asset editor, G2-3 `.env.example` log format, G2-4 exit spec selectors, G2-5 PDF tall row, G2-6 heatmap accessible names (WCAG 2.5.3), G2-7 `url` 2.5.9 (RUSTSEC-2026-0592). New e2e: `a11y.spec.ts` (axe, 16 screens, both themes, 0 violations), `xss.spec.ts` (`AEGIS_E2E_XSS=1`, every stored text field, 14 screens). Orchestrator re-ran: fmt, clippy `-D warnings`, cargo deny, workspace tests and the 25 ignored Docker tests (0 failures), web lint, typecheck, vitest 25/25, build, Playwright exit, a11y and XSS on the dev stack. Dev-stack e2e: `deploy/.env` from example, `docker compose up -d`, `aegis-cli migrate`, `tenant create --name e2e --admin-email analyst@aegis.test`, `aegis-api serve` with `AEGIS_PUBLIC_URL=http://localhost:8080 AEGIS_OIDC_ALLOW_HTTP=true AEGIS_LISTEN=127.0.0.1:8080`, then in web `AEGIS_E2E_MINT=1 npx playwright test mint-token` and `AEGIS_E2E_TOKEN="$(< test-results/e2e-token)" npx playwright test phase2-exit`. After the gate: phase 2b (WP 2b.1 Architect).

**Demo (2026-11-23):** `marketing/demo/` holds a one-page professional AEGIS briefing centred on MITRE ATLAS (problem with ATLAS cases CS0037/CS0065, ATLAS chain, platforms Foundry/Bedrock/Vertex/Copilot Studio, self-check, live demo with ATLAS matrix, comparison). Edit `template.html`, rebuild `aegis-demo.html` by replacing `/*DATA*/` with `data.json` (escape `</`), republish to https://claude.ai/artifact/Tj3WrcQUKqHabUH2qAjpjd. To verify before external use: platform feature names, OWASP/EU AI Act claims.

Previous: WP 2.3, 2.3b, 2.4 done and merged 2026-11-21 (f34d50e and later). Orchestrator re-ran on main: fmt, clippy (workspace, all targets), cargo deny, OpenAPI fresh, every workspace test (incl. aegis-api Docker suites: authz matrix, phase2_exit Z1, evidence upload abuse) and the 25 aegis-db Docker tests: 0 failures; web lint, typecheck, vitest 25/25, build. `aegis-cli migrate` now records signed crosswalks via `OwnerDb::load_crosswalk_signoffs` (loader covered by B's testcontainers test; migrate itself not run against the compose DB). Next: (1) WP 2.2b, owner signs crosswalks (fingerprints printed by `aegis-cli crosswalks fingerprint`; check ISO 42001 item list against a licensed copy first); gate needs at least one signed. (2) WP 2.5 gate: run the Playwright exit test against the dev stack, harden the flaky vitest profile test, review C's own PDF writer and upload path, check the Navigator layer format against current `atlas-data` releases (C used deprecated atlas-navigator-data). Open contract gaps (not blocking): audit-log target filter, members lookup for owner picker, mitigation description on Control, LineChart break on scoring_changed; report appendix omits evidence titles, questions, clearing facts and per-rule lines.

Council decisions carried into WP 2.1 (owner, 2026-11-18): 18. Core is sound; weak spots are stale or convenient hand-entered facts, and long unordered technique lists (27 to 92 per reference agent). 19. Design a ranked "top controls to fix first" view and a go/no-go summary on top of the threat profile. 20. ADR on moving read-only discovery and config import (MCP manifests, tool schemas, OAuth scopes, cloud AI platforms) from phase 5 ahead of phases 6 and 7.

## Blockers

None. Rust 1.100.0 (MSVC toolchain, link test passed) and Docker 29.9.3 confirmed 2026-11-16. New shells may need the .cargo/bin folder in the user profile on PATH.

## Phase 0: Foundations

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 0.1 | Prerequisites, git init, STATUS.md, memory note | Orchestrator | done | git, Node 24, npm 11, Docker 29 present. Rust and MSVC were missing at first, installed later the same day. ATLAS 2026.10 pinned in data/atlas |
| 0.2 | ADRs, workspace and crate boundaries | Architect | done | 15 ADRs in docs/adr, 3 docs in docs/architecture. Adds 12th crate aegis-net (shared SSRF check). 5 owner questions open, see below |
| 0.3 | Cargo workspace, lint config, docker-compose, CI | DevOps builder | done | Compose validated and services ran healthy. MinIO is discontinued, replaced by SeaweedFS (S3-compatible). CI workflow is valid YAML but has never run (no GitHub remote yet). Workspace cannot build until crates/aegis-data exists; Cargo.lock to generate then |
| 0.4 | `aegis-data` ATLAS loader and tests | Backend builder | done | 28 tests pass against the pinned file, clippy and fmt clean (re-run by orchestrator). All handoff counts match. YAML library serde-saphyr 2.1.1. `data/atlas/id-changes.yaml` seeded with 8 entries, needs sign-off in WP 1.2 (AML.T0024.002 has no successor). cargo-deny not yet run |
| 0.5 | `web/` scaffold | Frontend builder | done | lint, typecheck, test, build re-run and passing. 0 production vulnerabilities; 7 moderate in dev-only lint tooling (minimatch via typescript-eslint).  shadcn components hand-written, jsx-a11y lint plugin absent (no ESLint 10 support) |
| 0.6 | Gate | Security and QA | done | Run inline by the orchestrator. Pass, no high or critical findings. CI on a clean runner not run (no remote). 18 Mermaid diagrams render, web app checked in a browser at desktop and phone width |

## Phase 1: Engine, tenancy and core API

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 1.1 | Schema, RLS, OpenAPI contract, rule format, scoring | Architect | done | Handoff plus ADRs 0017 to 0021. SQL verified on PostgreSQL 16. Per-tenant grants are given as a table (B2), builder B writes them as SQL |
| 1.2 | First rule set | Curator | done | 97 rules, 48 attributes, 56 techniques not decidable with reasons. `rules/signoff.yaml` is `[]` (unsigned) |
| 1.2b | Rule set review and user sign-off | Orchestrator + user | done | Owner approved all 2026-11-17; CLI fingerprint matched, `signoff.yaml` written |
| 1.3 | `aegis-engine` | Backend builder A | done | Merged eb5dece. 21/21 golden assets match the Curator. Fuzz not run |
| 1.4 | `aegis-db`, migrations, audit log, snapshots | Backend builder B | done | Runtime sqlx queries (no compile-time macros). No quota load tests yet (1.7 gate) |
| 1.5 | `aegis-api` | Backend builder C | done | Merged cb0954d, real engine wired b84b806. 49 operations in openapi.json |
| 1.6 | `aegis-cli` | Backend builder A | done | Merged eb5dece. No integration tests for migrate, tenant create, purge-expired |
| 1.7 | Gate | Security and QA | done | Passed 2026-11-18, `docs/security/phase-1-gate.md`, CI green. 1-hour fuzz passed |

## Phase 2: Web app, controls, heatmap, compliance

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 2.1 | UX flows, controls lifecycle, report structure | Architect | done | Include ranked fixes and go/no-go summary (decision 19); discovery ADR (decision 20) |
| 2.2 | Crosswalks | Curator | done | 3648481. 7 crosswalks v1.0.0, 7 review sheets, orchestrator re-ran cross-check: 0 errors. Not yet run through the real validator (`aegis-cli crosswalks check`, builder A). Fingerprint decided: SHA-256(file bytes CRLF->LF, then ATLAS hex). OWASP LLM is the 2026 edition. ISO 42001 item list from secondary sources, owner to check against a licensed copy |
| 2.2b | Crosswalk review and user sign-off | Orchestrator + user | done | `owasp-llm-top10` 1.0.0 signed 2026-11-24, CLI reports signed. Other six unsigned; ISO 42001 needs a licensed-copy check first |
| 2.3 | Controls, evidence, heatmap, reports API | Backend builders | done | Merged f34d50e (A f92ab80, B+C). 78 operations. aes-gcm 0.11.1, axum multipart; own small PDF writer instead of printpdf. Migration 0012 (token scope CHECK) added by C |
| 2.3b | Risk acceptance, trends | Backend builder | done | Merged f34d50e |
| 2.4 | Screens | Frontend builders | done | F1 c5dd38b, F2 c7ecc21. Client regenerated from wired OpenAPI. Playwright exit test written, not run |
| 2.5 | Gate | Security and QA | done | Passed 2026-11-24, docs/security/phase-2-gate.md |

## Phase 2b: Config import (ADR 0030, approved 2026-11-19)

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 2b.1 | Import model, review queue, limits | Architect | done | Inline by orchestrator 2026-11-24: `docs/architecture/phase-2b-handoff.md`, ADR 0031 (Proposed, owner to accept). Three kinds: mcp_config, tools_list, oauth_scopes; cloud CLI listings left to phase 5. Migration 0013, new crate aegis-scan |
| 2b.2 | Tool/scope to capability catalogue | Curator | done | ec8550e. 99 rows (52 tool_tokens, 3 schema, 44 scopes; 63 high, 33 medium, 3 low), all 13 capabilities covered, sources fetched 2026-11-24. Orchestrator re-checked: parses, ids unique, every row sourced, capabilities match vocabulary. Graph scopes in short form; builder told to strip the graph.microsoft.com prefix |
| 2b.2b | Catalogue review and user sign-off | Orchestrator + user | done | `capability-map` 1.0.0 signed 2026-11-24 (fingerprint 716fa45b…e725), CLI reports signed. Signing made the exit test's profile-gain check run; it failed because the test agent had no untrusted input (every agent rule on effective_capabilities needs it). Fixed the fixture (reads_untrusted_input, autonomy autonomous); exit test, aegis-scan and aegis-cli tests pass |
| 2b.3 | Parsers, `aegis-cli import`, `POST /imports` | Backend builders | done | Merged 2026-11-24. Orchestrator re-ran fmt, clippy -D warnings, cargo deny, OpenAPI fresh (82 operations), full workspace incl. Docker: 162/0. Fixed: exit test re-assesses after import; "profile gains" assert runs only with a signed catalogue (unsigned: profile unchanged). Fuzz targets written (4), not run (Linux nightly) |
| 2b.4 | Upload, review queue, provenance screens | Frontend builder | done | Orchestrator inline 2026-11-24. `web/src/routes/imports/` (upload panel on inventory list and asset page, `/imports`, `/imports/$id` review queue grouped by asset), `ProvenanceBadge` shows "Imported from <file> (<sha12>), <date>" with full `source_ref` on hover and focus (facts, read-only facts, clearing facts). Client regenerated. vitest 27/27, lint, typecheck, build. Dev stack: `phase2b-exit.spec.ts` passes, a11y (adds `/imports`) and XSS pass. e2e sign-in moved to `e2e/sign-in.ts` (handles the organisation chooser); mint-token now asks for `assets:write assessments:run assessments:read`. Gate notes: phase2-exit heatmap "defended" step flaked once (passed on re-run); running all specs back to back hits the sign-in rate limit; dev DB now has two tenants named e2e (orchestrator ran `tenant create` again; no delete command) |
| 2b.5 | Gate | Security and QA | doing | Inline 2026-11-24, `docs/security/phase-2b-gate.md`. All local checks pass (workspace 163/0 incl. Docker, canary, browser exit, a11y, XSS). Added `long_strings_truncated` and CI job `fuzz-scan`. CI push run 45395343899 green on every job (fuzz-scan smoke included) after G2b-4 (authz_matrix fresh session per operation). 1-hour run 45389001233 (2026-11-25 review): fuzz-scan 4 targets 1 h each, no crash; engine fuzz rule_bundle and offline_file 1 h, no crash, crosswalk_file cut off by the 150-min job timeout (3 x 60 min does not fit), raised to 210; its rust failure was the authz_matrix flake fixed in 0ef6731. Closes when re-dispatched 1-hour run 45566787650 passes |

## Phase 3: MCP server

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 3.1 | Tool contracts, scopes, limits | Architect | todo | |
| 3.2 | `aegis-mcp`, token screen | Backend + Frontend | todo | |
| 3.3 | Gate | Security and QA | todo | |

## Phase 4: Tailored CTI feed

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 4.1 | Pipeline design | Architect | todo | |
| 4.2 | Tagging rules, source list | Curator | todo | |
| 4.2b | Detection guidance, user sign-off | Curator + user | todo | |
| 4.3 | Connectors | Backend builder A | todo | |
| 4.4 | Tagging, review queue, matching, alerts, STIX | Backend builder B | todo | |
| 4.5 | Screens | Frontend builder | todo | |
| 4.6 | Gate | Security and QA | todo | |

## Phase 5: Validation

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 5.1 | Finding and importer models | Architect | todo | |
| 5.2 | Probe mappings, check catalogue | Curator | todo | |
| 5.3 | Config scanners | Backend builder A | todo | |
| 5.4 | Red-team importers | Backend builder B | todo | |
| 5.4b | Asset discovery connectors | Backend builder C | todo | ADR 0032 (Accepted 2026-11-24): adds Copilot Studio; tier 1 file import for all platforms in 5.3 |
| 5.5 | Screens | Frontend builder | todo | |
| 5.6 | Gate | Security and QA | todo | |

## Phase 6: Awareness, training and assistant

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 6.1 | Learning model, assistant design | Architect | todo | |
| 6.2 | Learning paths and quizzes | Curator | todo | |
| 6.3 | Courses API, assistant service | Backend builder A | todo | |
| 6.4 | `aegis-llm` | Backend builder B | todo | |
| 6.5 | Screens | Frontend builder | todo | |
| 6.6 | Gate | Security and QA | todo | |

## Phase 7: Integrations

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 7.1 | Integration design | Architect | todo | |
| 7.2 | Jira, ServiceNow, Slack, Teams | Backend builder A | todo | |
| 7.3 | SIEM export, SCIM | Backend builder B | todo | |
| 7.4 | Screens | Frontend builder | todo | |
| 7.5 | Gate | Security and QA | todo | |

## Phase 8: Hardening and launch

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 8.1 | Production and self-hosted design | Architect | todo | |
| 8.2 | Production containers, backups, monitoring | DevOps builder | todo | |
| 8.2b | Self-hosted package | DevOps builder | todo | |
| 8.3 | Onboarding, export, admin console, demo tenant | Backend + Frontend | todo | |
| 8.4 | Full audit | Security and QA | todo | |
| 8.5 | Final documentation, legal drafts | Documentation | todo | |

## Sign-offs

| Item | Version | Approved by | Date |
|---|---|---|---|
| Rule set aegis-core (all 97 rules) | 1.0.0, fingerprint `cf0b5f70…0b628` (CLI confirmed, in `rules/signoff.yaml`) | Diljot (product owner) | 2026-11-17 |

## Open decisions

- Target customer (leading candidate: small and mid-sized organisations). Revisit before phase 8.
- Licence: open source or proprietary. Before first public release.
- Hosting provider and production identity provider. WP 8.1.

## Owner decisions (2026-11-16)

1. "Undetermined" findings are shown in threat profiles.
2. Every rule-set edit, even wording, needs a new version and fresh sign-off in `rules/signoff.yaml`.
3. Hosted edition, phase 1: one identity provider per deployment; customer single sign-on connects through it.
4. Asset types: the owner asked the orchestrator to find what was missing. Added `pipeline` and `ml_platform` (ADR 0016), nine types in total.
5. Only permissively licensed dependencies (MIT, Apache, BSD) until the licence decision.
6. GitHub remote created, private for now.

Answered 2026-11-17 (ADR 0017 and the phase 1 handoff, all as the Architect recommended):
7. Technique score = severity (1-5) x ATLAS maturity (1-3) x data sensitivity (1-4); bands critical 40-60, high 20-39, medium 10-19, low 1-9.
8. Unanswered data sensitivity counts as the most sensitive level.
9. Undetermined techniques stay out of the main score, shown as "up to N more".
10. Deleted assets keep their past assessments (soft delete). Revisit for GDPR in WP 8.1.
11. Phase 2: a defence in place halves a technique score, a verified one quarters it. Revisit in WP 2.1.

Answered 2026-11-17, Curator judgement calls on rule set 1.0.0:
12. Keep the broad "untrusted content reaches it" condition (via linked agents and knowledge bases).
13. Count each technique family once at its highest score (ADR 0022). Reference results regenerated with `tools/rules-reference/curator.py`.
14. Control-like attributes (sandboxed, tool_definitions_pinned, artifacts_checked_before_use) stay as questions; resolve overlap with the defence factor in WP 2.1.
15. Keep R-0506 (sandbox escape, low).
16. AML.T0024.002 stays removed with no successor.
17. Sign-off by approving the whole rule set after skimming rule titles; the owner may still reject single rules.

Decided 2026-11-18 by the owner, after an AI council review (5 independent advisors) of whether AEGIS is a strong solution:
18. The core (deterministic, rule-named findings) is sound; the weak spot is hand-entered facts going stale or being answered conveniently, and long technique lists with no order (reference agents get 27 to 92 techniques each).
19. WP 2.1 must design a ranked "top controls to fix first" view and a go/no-go summary on top of the threat profile.
20. Architect to write an ADR on moving read-only discovery and config import (MCP manifests, tool schemas, OAuth scopes, cloud AI platforms) from phase 5 ahead of phases 6 and 7.
21. Validate before committing to phases 3 to 8: free threat profiles for 5 to 10 pilot organisations with the existing CLI; record which buyer (security, compliance, engineering) responds. Market research in `docs/market/research-2026-11.md`.
22. Customer explainer video in `marketing/video/` (v3, script in `script.md`): non-technical viewers, professional line icons, four-step flow (describe, check, report, defend), interactive AI assistant that explains but never decides, full-form AEGIS end card. Product vision, not "available today" (owner, 2026-11-18).

## Carry-over notes

- `.cargo/audit.toml` ignores RUSTSEC-2026-0459 (libsqlite3-sys, SQLite CVE): in Cargo.lock only as an unused optional sqlx backend, never compiled (`cargo tree -i libsqlite3-sys -e all` is empty). Re-check whenever sqlx features change.
- `deny.toml` ignores two unmaintained-crate advisories (no vulnerability): RUSTSEC-2026-0543 chrono (replacing it needs an ADR, revisit at the 1.7 gate) and RUSTSEC-2026-0440 astral-tokio-tar (dev-only via testcontainers).

- `docs/methodology/rules-and-signoff.md` still lists owner questions 1 and 2 as open and repeats the uncorrected R-0042 example (ADR 0019 corrects it). Documentation pass to fix.
- `web/README.md` "another origin" line and `VITE_API_BASE_URL` are wrong per ADR 0020. Phase 2 frontend task.

- Web app: add Vite dev proxy `/api` -> `http://localhost:8080` and the generated API client in phase 1 (handoff note for the frontend builder). No browser sign-in library, no `dangerouslySetInnerHTML`.
- Plan deviations recorded in ADRs: ATLAS updates are reviewed releases, not a worker sync (ADR 0007); shared product content tables are global, not per tenant (ADR 0004); phase 0 exit checks counts measured from the pinned file, since the manifest has none.
- Documentation phase 0 pass done 2026-11-16 (9 documents).
- For WP 3.1: MCP tools return ATLAS text that quotes real prompt-injection payloads into the customer's AI client. No ADR yet labels that output as untrusted data (threat A6 in docs/security/threat-model.md).
- For WP 1.1: decide where a user's role is stored (plan has `memberships(role)`, ADR 0004 implies one role on the user record).
- Web app to reconcile in phase 1: README mentions an API on another origin but ADR 0001 says same origin; CSP is `default-src 'none'`, stricter than ADR 0011.
- ADR 0008's worked rule example has a mismatch between its condition and its rationale ("human approves actions"). Fix when the Curator writes real rules (WP 1.2).
- Before release: read MITRE's ATLAS and ATT&CK terms of use; legal review of EU AI Act applicability and GDPR role.
