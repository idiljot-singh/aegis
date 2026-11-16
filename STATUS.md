# AEGIS build status

Read this first in every session. Full plan: `docs/PLAN.md`.

Status values: `todo`, `doing`, `done`, `blocked`. Update after every work package.

## Blockers

- Rust toolchain and Visual Studio C++ Build Tools are not installed (checked 2026-11-16). Blocks 0.3 verification, 0.4, and everything in phase 1 onward.
- Docker Desktop is installed but was not running. Needed for Postgres, Keycloak and MinIO in dev.

## Phase 0: Foundations

| WP | Work | Agent | Status | Notes |
|---|---|---|---|---|
| 0.1 | Prerequisites, git init, STATUS.md, memory note | Orchestrator | done | git, Node 24, npm 11, Docker 29 present. Rust and MSVC missing (see Blockers). ATLAS 2026.10 pinned in data/atlas |
| 0.2 | ADRs, workspace and crate boundaries | Architect | doing | started 2026-11-16 |
| 0.3 | Cargo workspace, lint config, docker-compose, CI | DevOps builder | todo | |
| 0.4 | `aegis-data` ATLAS loader and tests | Backend builder | todo | |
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
