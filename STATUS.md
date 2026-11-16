# AEGIS build status

Read this first in every session. Full plan: `docs/PLAN.md`.

Status values: `todo`, `doing`, `done`, `blocked`. Update after every work package.

## Resume here

Last updated 2026-11-16. Phase 0 build work is complete and committed: 0.1 to 0.5 plus the documentation pass.

Next step: run the 0.6 gate with a Security and QA agent (Opus 5.5, xhigh). It must:
1. Re-run `cargo build`, `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` (cargo is in the `.cargo/bin` folder of the user profile).
2. Install and run `cargo deny check` and `cargo audit` (neither has run on the real workspace yet).
3. Review `crates/aegis-data` for the purity, panic and untrusted-input rules in ADRs 0002, 0007, 0011.
4. Open the web app in a real browser (desktop and phone width) and render the Mermaid diagrams in `docs/`.
5. Write the gate report to `docs/security/` and fill the "Gate result" section of `docs/phases/phase-0.md`.
After the gate passes: mark the ADRs Accepted, then get the owner's answers to the five Architect questions below before starting phase 1 (WP 1.1, Architect).

The CI workflow has never run: there is no GitHub remote yet. Ask the owner whether to create one.

Orchestrator rules: subagents use Sonnet 5.5 and Opus 5.5 only. Verify every agent report by re-running its checks before committing. Commit after each work package and update this file.

## Blockers

None. Rust 1.100.0 (MSVC toolchain, link test passed) and Docker 29.9.3 confirmed 2026-11-16. New shells may need the .cargo/bin folder in the user profile on PATH.

## Phase 0: Foundations

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 0.1 | Prerequisites, git init, STATUS.md, memory note | Orchestrator | done | git, Node 24, npm 11, Docker 29 present. Rust and MSVC were missing at first, installed later the same day. ATLAS 2026.10 pinned in data/atlas |
| 0.2 | ADRs, workspace and crate boundaries | Architect | done | 15 ADRs in docs/adr, 3 docs in docs/architecture. Adds 12th crate aegis-net (shared SSRF check). 5 owner questions open, see below |
| 0.3 | Cargo workspace, lint config, docker-compose, CI | DevOps builder | done | Compose validated and services ran healthy. MinIO is discontinued, replaced by SeaweedFS (S3-compatible). CI workflow is valid YAML but has never run (no GitHub remote yet). Workspace cannot build until crates/aegis-data exists; Cargo.lock to generate then |
| 0.4 | `aegis-data` ATLAS loader and tests | Backend builder | done | 28 tests pass against the pinned file, clippy and fmt clean (re-run by orchestrator). All handoff counts match. YAML library serde-saphyr 2.1.1. `data/atlas/id-changes.yaml` seeded with 8 entries, needs sign-off in WP 1.2 (AML.T0024.002 has no successor). cargo-deny not yet run |
| 0.5 | `web/` scaffold | Frontend builder | done | lint, typecheck, test, build re-run and passing. 0 production vulnerabilities; 7 moderate in dev-only lint tooling (minimatch via typescript-eslint). Not yet checked in a real browser. shadcn components hand-written, jsx-a11y lint plugin absent (no ESLint 10 support) |
| 0.6 | Gate | Security and QA | todo | |

## Phase 1: Engine, tenancy and core API

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 1.1 | Schema, RLS, OpenAPI contract, rule format, scoring | Architect | todo | |
| 1.2 | First rule set | Curator | todo | |
| 1.2b | Rule set review and user sign-off | Orchestrator + user | todo | |
| 1.3 | `aegis-engine` | Backend builder A | todo | |
| 1.4 | `aegis-db`, migrations, audit log, snapshots | Backend builder B | todo | |
| 1.5 | `aegis-api` | Backend builder C | todo | |
| 1.6 | `aegis-cli` | Backend builder A | todo | |
| 1.7 | Gate | Security and QA | todo | |

## Phase 2: Web app, controls, heatmap, compliance

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 2.1 | UX flows, controls lifecycle, report structure | Architect | todo | |
| 2.2 | Crosswalks | Curator | todo | |
| 2.2b | Crosswalk review and user sign-off | Orchestrator + user | todo | |
| 2.3 | Controls, evidence, heatmap, reports API | Backend builders | todo | |
| 2.3b | Risk acceptance, trends | Backend builder | todo | |
| 2.4 | Screens | Frontend builders | todo | |
| 2.5 | Gate | Security and QA | todo | |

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
| 5.4b | Asset discovery connectors | Backend builder C | todo | |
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

## Open decisions

- Target customer (leading candidate: small and mid-sized organisations). Revisit before phase 8.
- Licence: open source or proprietary. Before first public release.
- Hosting provider and production identity provider. WP 8.1.

## Owner questions from the Architect (answer before phase 1)

1. Show "undetermined" findings (missing facts, "answer X so we can decide") in threat profiles, or hide them? Architect recommends showing them.
2. Every rule-set edit, even wording, needs a new version and fresh sign-off recorded in `rules/signoff.yaml`. Acceptable?
3. Hosted edition, phase 1: one identity provider per deployment with customer single sign-on connected through it, or customers connect their own directly from day one?
4. Asset types proposed: agent, application, model, dataset, tool, MCP server, knowledge base. Anything missing (for example training pipelines)?
5. Only permissively licensed dependencies (MIT, Apache, BSD) until the licence decision. Acceptable?

## Carry-over notes

- Web app: add Vite dev proxy `/api` -> `http://localhost:8080` and the generated API client in phase 1 (handoff note for the frontend builder). No browser sign-in library, no `dangerouslySetInnerHTML`.
- Plan deviations recorded in ADRs: ATLAS updates are reviewed releases, not a worker sync (ADR 0007); shared product content tables are global, not per tenant (ADR 0004); phase 0 exit checks counts measured from the pinned file, since the manifest has none.
- Documentation phase 0 pass done 2026-11-16 (9 documents). Mermaid diagrams were not rendered; check them at the 0.6 gate.
- For WP 3.1: MCP tools return ATLAS text that quotes real prompt-injection payloads into the customer's AI client. No ADR yet labels that output as untrusted data (threat A6 in docs/security/threat-model.md).
- For WP 1.1: decide where a user's role is stored (plan has `memberships(role)`, ADR 0004 implies one role on the user record). All 15 ADRs are still "Proposed", accept them after the 0.6 gate.
- Web app to reconcile in phase 1: README mentions an API on another origin but ADR 0001 says same origin; CSP is `default-src 'none'`, stricter than ADR 0011.
- ADR 0008's worked rule example has a mismatch between its condition and its rationale ("human approves actions"). Fix when the Curator writes real rules (WP 1.2).
- Before release: read MITRE's ATLAS and ATT&CK terms of use; legal review of EU AI Act applicability and GDPR role.
