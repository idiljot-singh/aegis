# AEGIS: AI Exploit, Governance & Intelligence Shield

Complete build plan for a multi-tenant SaaS and MCP server built on MITRE ATLAS.

## 1. Context

Organisations building or running many AI agents have no tool that starts from *their own* agents and answers four questions: which MITRE ATLAS techniques apply to each agent, which mitigations are in place, where the gaps are, and which new AI incidents matter to them. Existing tools are generic governance checklists or plain ATLAS lookups (a lookup-only MCP server already exists on PyPI).

AEGIS is a standalone security product and a full build. Decisions already made:

- All modules in full versions: inventory, threat profile, controls and compliance, heatmap, tailored CTI feed, awareness and training, validation, MCP server.
- Multi-tenant SaaS plus MCP server.
- Agent-to-technique mapping is rules only (deterministic and auditable). An LLM is used only for the Ask-AEGIS assistant and optional feed-tagging suggestions.
- The LLM is universal: clients connect whatever model they have, local or cloud API. AEGIS is not tied to any vendor, and every feature except the assistant and tagging suggestions works with no LLM at all.
- Two editions from one codebase: hosted multi-tenant SaaS, and a self-hosted single-tenant edition that runs inside a client's own network.
- Also in scope: automatic asset discovery, integrations (ticketing, chat, SIEM, SCIM), detection guidance per technique, risk acceptance with expiry, assessment history, and extra crosswalks (OWASP Agentic AI threats, MITRE ATT&CK, NIST AI 600-1).
- The user signs off every rule set, crosswalk and mapping before it ships.
- Target customer is not decided yet (small and mid-sized organisations are the leading candidate). The build stays neutral: nothing is designed around one segment, and both editions, simple onboarding and no dependence on a paid LLM keep every option open. The decision is revisited before phase 8.
- Competition (checked 16 November 2026, vendor-reported sources): inventory, discovery, crosswalks and integrations are sold to large enterprises by Wiz, Palo Alto Prisma AIRS, Noma, Zenity, Straiker, Cisco AI Defense, Credo AI and Drata. No product was found whose core is deterministic, explainable rules mapping a customer's own agents to ATLAS with mitigations as auditable controls. That engine and its rule set are AEGIS's differentiator and get the most care. The phase order stays as written.
- `D:\MITRE ATLAS SOLUTION` is empty, so this is greenfield.
- Work is distributed across subagents on Sonnet 5.5 and Opus 5.5, with an Opus 5.5 agent at the highest effort for security testing, debugging and QA, and one documentation agent running in parallel throughout.

## 2. Stack

| Layer | Choice | Reason |
|---|---|---|
| Backend, engine, MCP, workers, scanners | Rust: axum, tokio, sqlx, serde, utoipa, `rmcp` (official MCP SDK) | Memory safe, strict types, `#![forbid(unsafe_code)]`, SQL checked at compile time |
| Database | PostgreSQL 16 with row-level security | Tenant isolation enforced by the database itself |
| Frontend | TypeScript, React, Vite, Tailwind, shadcn/ui, TanStack Query and Router | Strongest UI ecosystem, builds to static files so no Node server runs in production |
| API contract | OpenAPI generated from Rust, TypeScript client generated from OpenAPI | Front and back cannot drift apart |
| Auth | OIDC with an external identity provider (Keycloak in dev) | No hand-rolled passwords, MFA or SSO |
| Object storage | S3-compatible (MinIO in dev) | Evidence files, encrypted at rest |
| LLM | Provider-agnostic. Each tenant connects its own model, local or cloud (see "LLM connections" in section 4). No provider is built in or required | Assistant and suggestions only. AEGIS works fully with no LLM connected |
| Tests | cargo test, insta (golden), testcontainers, Playwright, cargo-fuzz | |
| Supply chain | cargo-audit, cargo-deny, npm audit, CycloneDX SBOM | |

## 3. Repository layout

```
crates/
  aegis-data/     ATLAS YAML loader, typed model, version sync, deprecated/merged ID handling
  aegis-engine/   Pure rules engine: asset attributes -> techniques -> mitigations -> risk score (no I/O)
  aegis-db/       sqlx queries, migrations runner, tenant context (RLS)
  aegis-api/      axum REST API, auth, RBAC, audit log, report export
  aegis-mcp/      MCP server (streamable HTTP), tenant-scoped tokens
  aegis-worker/   Scheduled jobs: ATLAS sync, CTI ingestion, alerts
  aegis-scan/     Config scanners and red-team result importers
  aegis-cli/      Admin and offline assessment CLI
  aegis-llm/      Provider-agnostic LLM client: one trait, adapters per API style
  aegis-discover/ Asset discovery connectors (GitHub, AWS Bedrock, Azure AI, Google Vertex)
  aegis-integrations/ Jira, ServiceNow, Slack, Teams, SIEM export, SCIM
rules/            Mapping rules, versioned YAML
crosswalks/       ATLAS -> OWASP LLM Top 10, OWASP Agentic AI threats, NIST AI RMF, NIST AI 600-1, ISO/IEC 42001, EU AI Act, MITRE ATT&CK
detections/       Per-technique logging and detection guidance, Sigma-style rules
STATUS.md         Progress tracker: every work package with status, owner agent, gate result, sign-off
content/          Training paths and quizzes
web/              React app
migrations/       SQL migrations
deploy/           docker-compose (dev), Dockerfiles, production manifests
docs/             Written by the documentation agent (section 6)
```

## 4. Core design

**Data model (main tables, all carry `tenant_id` with RLS):**
`tenants`, `users`, `memberships(role)`, `api_tokens(scopes)`, `assets`, `asset_attributes`, `asset_links` (agent uses tool, model, dataset, MCP server), `atlas_versions`, `atlas_tactics`, `atlas_techniques`, `atlas_mitigations`, `atlas_case_studies` (global, read only), `rule_sets`, `assessments`, `assessment_findings(technique, rule, rationale)`, `controls(mitigation, asset, status, owner, due)`, `evidence`, `crosswalk_entries`, `intel_sources`, `intel_items`, `intel_technique_tags(status)`, `intel_matches(asset)`, `alerts`, `alert_channels`, `scan_runs`, `scan_findings`, `redteam_runs`, `redteam_results`, `courses`, `lessons`, `quizzes`, `enrolments`, `quiz_attempts`, `assistant_conversations`, `llm_connections`, `risk_acceptances(control, reason, approver, expires)`, `assessment_snapshots` (point-in-time coverage for trends and audits), `discovery_connectors`, `discovered_assets(status: new, confirmed, ignored)`, `integrations`, `integration_links` (control to ticket), `detections`, `signoffs` (rule set or crosswalk version, approver, date), `audit_log` (append only).

**Rule format (`rules/*.yaml`):**
```yaml
- id: R-0042
  when: { asset_type: agent, has_tool: shell, reads_untrusted_input: true }
  techniques: [AML.Txxxx]        # IDs validated against the loaded ATLAS version at build time
  severity: high
  rationale: "Untrusted input reaching an agent with shell access enables ..."
  references: [case study IDs]
```
The engine is a pure function `assess(asset, rules, atlas) -> findings`. Same input, same output, with the triggering rule recorded on every finding.

**LLM connections (crate `aegis-llm`, table `llm_connections`):**
- One Rust trait `LlmProvider` (chat, streaming, optional embeddings) with adapters behind it.
- Adapter 1: OpenAI-compatible HTTP API. This single adapter covers Ollama, vLLM, LM Studio, llama.cpp server, LocalAI, Azure OpenAI, OpenAI, Mistral, Groq, OpenRouter and most gateways.
- Adapter 2 onward: native APIs where they differ (Anthropic, Google Gemini, AWS Bedrock). New providers are added as one adapter file each.
- Each tenant admin sets base URL, model name, API key (optional for local models), and which features may use it. A "test connection" button checks it.
- Retrieval for the assistant uses Postgres full-text search by default, so no embedding model is needed. Embeddings are used only if the tenant's connection offers them.
- Keys are encrypted at rest and never returned by the API. The tenant-supplied base URL is validated against SSRF: in the hosted SaaS, private and link-local addresses are refused, and tenants with local models use a self-hosted AEGIS or a connector they expose. In self-hosted deployments, private addresses are allowed by configuration.
- Prompts never depend on one vendor's features. Output is treated as untrusted text and never executed or auto-applied.

**Roles:** admin, security analyst, developer, auditor (read only).

**MCP tools:** `search_atlas`, `assess_agent`, `get_threat_profile`, `list_gaps`, `get_mitigations`, `get_relevant_intel`, `import_scan`, `register_asset` (write scope, off by default).

## 5. Agent team

The main session is the orchestrator, on whichever model the session is running. No subagent uses Fable 5.2. It sequences work packages, reviews every result, merges, and makes decisions. Subagents are spawned with the Agent tool. Builders working in parallel use `isolation: "worktree"` and touch separate crates or folders.

| Agent | Model | Effort | Job |
|---|---|---|---|
| Architect | Opus 5.5 | xhigh | Schema, API contract, security design and ADR inputs at the start of each phase |
| Curator | Opus 5.5 | high | Mapping rules, crosswalks, feed-tagging rules, training content. Accuracy critical, every row sourced |
| Backend builder (1 to 3 in parallel) | Sonnet 5.5 | high | Rust crates, migrations, unit tests |
| Frontend builder (1 to 2 in parallel) | Sonnet 5.5 | medium | React screens, generated API client, component tests |
| DevOps builder | Sonnet 5.5 | medium | CI, Docker, compose, deployment manifests |
| Security and QA | Opus 5.5 | xhigh, max for the phase 8 audit | Phase gate: security review, test writing, fuzzing, debugging, fixes verified |
| Documentation | Opus 5.5 | high | Runs in the background through every phase, writes `docs/` (section 6) |

Rules for the team:
- Every phase starts with the Architect and ends with the Security and QA gate. No phase is closed until the gate passes.
- The Documentation agent is started at the beginning of each phase with the Architect's output, and updated at the end with what was actually built.
- Findings from the gate go back to the builder that owns the code, then the gate re-runs.
- `STATUS.md` is updated by the orchestrator after every work package (not started, in progress, done, blocked, plus gate result). Every session starts by reading it, so work resumes cleanly after a usage limit or a break.
- User sign-off: every Curator output (rules, crosswalks, tagging rules, probe mappings, detections, training content) is presented to the user as a readable review sheet. It ships only after approval, and the approval is recorded in `signoffs` and in `docs/methodology/`.

## 6. Documentation track (parallel, every phase)

Written in plain language for a non-developer reader. Diagrams are Mermaid inside Markdown.

| Document | Content |
|---|---|
| `docs/handbook.md` | What AEGIS is, each module, how they connect, glossary |
| `docs/architecture/` | System context, container, component per crate, data-flow, sequence (login, assessment, feed ingestion, MCP call), ERD, deployment, trust boundaries |
| `docs/adr/` | One decision record per major choice |
| `docs/phases/phase-N.md` | Goal, what was built, how it was tested, gate results, open items |
| `docs/security/` | Threat model of AEGIS against ATLAS and STRIDE, OWASP ASVS checklist, security test reports, incident response runbook |
| `docs/compliance/` | AEGIS's own position against OWASP LLM Top 10, NIST AI RMF, ISO/IEC 42001, EU AI Act, GDPR (data processing, retention, sub-processors), SOC 2-style control map, MITRE ATLAS terms-of-use and attribution |
| `docs/methodology/` | How rules and crosswalks are curated and sourced, versioning, known limits |
| `docs/user-guide/`, `docs/admin-guide/` | Task-based guides per role |
| `docs/api/`, `docs/mcp/` | API reference from OpenAPI, MCP tool reference with examples |
| `docs/operations/` | Deployment, backup and restore, monitoring, upgrade, ATLAS version update procedure |

## 7. Phases

Each phase lists work packages (WP). "∥" means it runs in parallel with the others marked the same in that phase.

### Phase 0: Foundations

Goal: a repo that builds, tests and loads real ATLAS data.

| WP | Work | Agent |
|---|---|---|
| 0.1 | Check prerequisites on Windows (Rust, Node, Docker Desktop, Git), `git init`, create `STATUS.md` with every work package from this plan, save the project memory note (standalone product, full build, no thesis framing) | Orchestrator |
| 0.2 | ADRs for stack, tenancy model, auth, rules-only mapping. Workspace and crate boundaries | Architect |
| 0.3 ∥ | Cargo workspace, lint config, `forbid(unsafe_code)`, `deploy/docker-compose.yml` (Postgres, Keycloak, MinIO), GitHub Actions CI with all gates | DevOps builder |
| 0.4 ∥ | `aegis-data`: download and pin `dist/ATLAS-latest.yaml`, typed model, validation, deprecated and merged ID map, tests against the real file | Backend builder |
| 0.5 ∥ | `web/` scaffold: Vite, Tailwind, shadcn/ui, routing, app shell, design tokens | Frontend builder |
| 0.6 | Gate: CI green, loader tests, dependency audit | Security and QA |

Exit: `cargo test` and `npm run build` pass in CI, ATLAS data loads with counts matching the release manifest.

### Phase 1: Engine, tenancy and core API

Goal: register an asset through the API and get a deterministic threat profile.

| WP | Work | Agent |
|---|---|---|
| 1.1 | Full schema, RLS policies, OpenAPI contract, rule format spec, risk scoring model | Architect |
| 1.2 ∥ | First complete rule set covering every ATLAS technique that can be decided from asset attributes, each rule with rationale and references | Curator |
| 1.3 ∥ | `aegis-engine`: rule parser, evaluator, scoring, golden tests (sample agents in, expected findings out) | Backend builder A |
| 1.2b | Review sheet of the rule set for user sign-off, corrections applied | Orchestrator with user |
| 1.4 ∥ | `aegis-db` and migrations, tenant context per request, audit log, assessment snapshots on every run | Backend builder B |
| 1.5 | `aegis-api`: OIDC login, sessions, RBAC, API tokens, endpoints for tenants, users, assets, links, assessments, findings. utoipa OpenAPI | Backend builder C |
| 1.6 | `aegis-cli`: offline `assess` from a YAML file, admin commands | Backend builder A |
| 1.7 | Gate: cross-tenant isolation tests, authz matrix test per role and endpoint, fuzz the rule parser, review of auth flows | Security and QA |

Exit: API test creates two tenants, proves neither can read the other, and returns the expected profile for five reference agents.

### Phase 2: Web app, controls, heatmap, compliance

Goal: a security analyst can run the whole core workflow in the browser.

| WP | Work | Agent |
|---|---|---|
| 2.1 | UX flows and screen map, controls lifecycle, report structure | Architect |
| 2.2 ∥ | Crosswalks: ATLAS to OWASP LLM Top 10, OWASP Agentic AI threats, NIST AI RMF, NIST AI 600-1, ISO/IEC 42001, EU AI Act, MITRE ATT&CK, every row with source and confidence | Curator |
| 2.2b | Review sheet of the crosswalks for user sign-off | Orchestrator with user |
| 2.3b ∥ | Risk acceptance workflow (reason, approver, expiry, automatic reopening and reminder on expiry), coverage trend API from snapshots, comparison between two dates | Backend builder |
| 2.3 ∥ | API: controls, evidence upload (type and size limits, malware-safe handling, encryption), crosswalk views, heatmap aggregation, PDF and CSV report export, ATLAS Navigator layer export | Backend builders |
| 2.4 ∥ | Screens: login, dashboard, inventory list and editor, asset relationship graph, threat profile with rule rationale, controls checklist, evidence, risk acceptance and exceptions register, heatmap (per asset and organisation), coverage trend charts, framework views, reports, settings, user management, audit log | Frontend builders |
| 2.5 | Gate: Playwright end-to-end suite, accessibility check, CSP and cookie review, upload abuse tests, XSS tests on every user-supplied field | Security and QA |

Exit: end-to-end test signs in, adds an agent, sees its profile, closes a control with evidence, sees the heatmap change, exports the audit report.

### Phase 2b: Config import (ADR 0030, approved 2026-11-19)

Goal: facts come from files the customer already has, not only from hand entry. Offline only: no network calls, no stored credentials.

| WP | Work | Agent |
|---|---|---|
| 2b.1 | Import model: what each file type can set, review queue (`new`, `confirmed`, `ignored`), limits | Architect |
| 2b.2 | Mapping catalogue from MCP tool names and schemas and OAuth scopes to `capabilities` values, every row sourced | Curator |
| 2b.2b | Catalogue review and user sign-off | Orchestrator with user |
| 2b.3 | `aegis-scan` parsers (pure, fuzzed), `aegis-cli import <file>`, `POST /imports` with review queue, `source: import` with file SHA-256 | Backend builders |
| 2b.4 | Upload, review queue, provenance badges | Frontend builder |
| 2b.5 | Gate: fuzz every parser, hostile files, no secret values stored or logged | Security and QA |

Exit: importing an MCP client config and a `tools/list` output yields reviewed facts that change the asset's profile, each showing its source file.

Phase 5 keeps the red-team importers and the live connectors (WP 5.4b); its Architect revisits the connector list with pilot feedback.

### Phase 3: MCP server

Goal: an AI client can query AEGIS safely.

| WP | Work | Agent |
|---|---|---|
| 3.1 | Tool contracts, token scopes, rate limits, tool-description hardening | Architect |
| 3.2 | `aegis-mcp` with all tools from section 4, reusing `aegis-engine` and `aegis-db`. Token management screen in the web app | Backend builder, Frontend builder ∥ |
| 3.3 | Gate: scope enforcement tests, malformed and oversized input tests, check that no tool output can carry another tenant's data, test from Claude Code and the MCP inspector | Security and QA |

Exit: Claude Code connected with a read-only token can assess an agent and list gaps, and is refused on write tools.

### Phase 4: Tailored CTI feed

Goal: new AI threat intelligence is collected, tagged to ATLAS, and matched to each tenant's assets.

| WP | Work | Agent |
|---|---|---|
| 4.1 | Ingestion pipeline design, source connector interface, dedup, tagging workflow, matching and ranking model, alert rules | Architect |
| 4.2 ∥ | Tagging rules (keywords, CVE and CWE to technique links, product names), source list with licence and terms check | Curator |
| 4.3 ∥ | `aegis-worker` connectors: ATLAS case studies, AI Incident Database, AVID, NVD and GitHub advisories for AI libraries, vendor RSS. Scheduler, dedup, sanitisation of all fetched content | Backend builder A |
| 4.4 ∥ | Tagging engine, analyst review queue, optional LLM suggestion through the tenant's own connection once phase 6 adds it (never auto-applied, off when no LLM is connected), matching to inventory, alerts by email and webhook, STIX 2.1 export | Backend builder B |
| 4.2b ∥ | `detections/`: for each technique, what to log, what to look for, and a Sigma-style rule where the technique is observable. Shown on technique, finding and intel pages. Review sheet for user sign-off with 4.2 | Curator |
| 4.5 ∥ | Screens: feed, item detail, review queue, "affects your assets" view, detection guidance view and download, alert settings | Frontend builder |
| 4.6 | Gate: SSRF tests on connectors, hostile-feed tests (script, oversized, prompt injection text), alert correctness tests | Security and QA |

Exit: a seeded incident matching a reference agent appears in that tenant's feed and fires one alert, and does not appear for an unrelated tenant.

### Phase 5: Validation

Goal: prove mitigations are real, and fill the inventory from actual configuration.

| WP | Work | Agent |
|---|---|---|
| 5.1 | Scanner finding model, importer mapping model, how results change control status | Architect |
| 5.2 ∥ | Probe-to-technique mappings for garak, PyRIT and promptfoo. Scanner check catalogue with ATLAS IDs | Curator |
| 5.3 ∥ | `aegis-scan` scanners: MCP client configs, Claude Code settings, common agent framework manifests (LangGraph, CrewAI, AutoGen / Semantic Kernel, OpenAI Agents SDK), A2A agent cards, secrets and over-broad permission checks. Platform export parsers (ADR 0032 tier 1): Copilot Studio, Azure AI Foundry, Bedrock Agents, Vertex AI agents, OpenAI, Agentforce, ServiceNow. Output pre-fills assets | Backend builder A |
| 5.4 ∥ | Importers for garak, PyRIT and promptfoo result files. Controls gain verified, failed and untested states. CLI and API upload | Backend builder B |
| 5.4b ∥ | `aegis-discover`: read-only connectors (ADR 0032 tier 2) for GitHub (repos containing agent frameworks, MCP configs, model API usage), Microsoft Copilot Studio, Azure AI Foundry, AWS Bedrock and Google Vertex (deployed models, agents, endpoints); others only when pilots ask. Results land in a "discovered" queue to confirm or ignore, never straight into the inventory. Least-privilege credentials, encrypted | Backend builder C |
| 5.5 ∥ | Screens: scan runs, findings, import results, verification status on controls and heatmap, discovery connectors, discovered-assets queue | Frontend builder |
| 5.6 | Gate: fuzz every parser, path traversal and archive tests on uploads, sample-file regression suite, connector credential handling and permission-scope review | Security and QA |

Exit: scanning a sample MCP config creates the assets and findings expected, importing a sample garak report flips the matching controls to verified or failed, and a discovery run against a test GitHub organisation lists its unregistered agents in the queue.

### Phase 6: Awareness, training and assistant

Goal: people in each role learn the threats that apply to their own systems.

| WP | Work | Agent |
|---|---|---|
| 6.1 | Learning model, assistant retrieval design, guardrails, data-sharing settings | Architect |
| 6.2 ∥ | Learning paths for developer, security and management roles. Lessons and quizzes built from ATLAS case studies, each sourced | Curator |
| 6.3 ∥ | API: courses, enrolment, quiz attempts, completion reports. Assistant service: retrieval over ATLAS data, answers cite technique and mitigation IDs, tenant data excluded unless enabled | Backend builder A |
| 6.4 ∥ | `aegis-llm`: `LlmProvider` trait, OpenAI-compatible adapter, native adapters (Anthropic, Gemini, Bedrock), per-tenant connection settings, key encryption, URL validation, test-connection endpoint, timeouts and usage limits | Backend builder B |
| 6.5 ∥ | Screens: learning dashboard, lesson and quiz player, team completion, assistant chat, LLM connection settings, recommended training from the tenant's top gaps. Assistant UI is hidden when no LLM is connected | Frontend builder |
| 6.6 | Gate: prompt injection and data-leak tests on the assistant, SSRF tests on the LLM base URL, key-handling review, citation accuracy check, quiz scoring tests. Assistant tested against one local model (Ollama) and one cloud API to prove provider independence | Security and QA |

Exit: with a local model and then a cloud model connected, the assistant answers a set of reference questions with correct citations and refuses to reveal another tenant's data or its own instructions. With no model connected, every other feature still works.

### Phase 7: Integrations

Goal: AEGIS fits into the tools a security team already uses.

| WP | Work | Agent |
|---|---|---|
| 7.1 | Integration interface, outbound event model, credential storage, retry and failure handling, SCIM mapping to roles | Architect |
| 7.2 ∥ | `aegis-integrations`: Jira and ServiceNow (create a ticket from a gap, sync status back to the control), Slack and Teams (alerts and digests) | Backend builder A |
| 7.3 ∥ | SIEM export (syslog and CEF, JSON webhook, Splunk HEC, Microsoft Sentinel) for alerts, findings and audit events. SCIM 2.0 user and group provisioning | Backend builder B |
| 7.4 ∥ | Screens: integrations catalogue, connection setup and test, ticket links on controls, delivery log | Frontend builder |
| 7.5 | Gate: SSRF tests on every outbound URL, webhook signature checks, SCIM authz and privilege-escalation tests, secrets review, no cross-tenant delivery | Security and QA |

Exit: a gap raises a Jira ticket, closing the ticket updates the control, an alert reaches Slack and the SIEM test receiver, and a SCIM-provisioned user gets the right role.

### Phase 8: Hardening and launch

Goal: production ready in both editions.

| WP | Work | Agent |
|---|---|---|
| 8.1 | Production architecture: hosting choice, network layout, secrets, backup, monitoring, tenant onboarding and offboarding, data retention. Self-hosted edition design: single tenant, offline ATLAS updates, no outbound calls unless enabled | Architect |
| 8.2 ∥ | Production Dockerfiles (distroless, non-root), deployment manifests, TLS, backups with restore test, logging, metrics, alerts, SBOM and signed images | DevOps builder |
| 8.2b ∥ | Self-hosted package: one docker-compose bundle and a Helm chart, install and upgrade scripts, air-gapped ATLAS and feed update bundles, configuration reference | DevOps builder |
| 8.3 ∥ | Tenant signup and onboarding flow, billing hooks if wanted, data export and deletion, status and admin console, demo tenant with sample data | Backend and Frontend builders |
| 8.4 | Full audit at max effort: whole-codebase security review, authz matrix re-run, dependency audit, fuzzing campaign, load test, restore drill, clean install of the self-hosted bundle on a fresh machine, review against OWASP ASVS and AEGIS's own threat model | Security and QA |
| 8.5 | Final documentation pass: all documents in section 6 complete and consistent with the code, including the self-hosted install guide. Draft terms of service, privacy policy and data processing agreement for legal review | Documentation |

Exit: all gates green, restore drill passes, self-hosted bundle installs cleanly, documentation complete. External penetration test and legal review recommended before real customer data.

## 8. Security requirements (apply in every phase)

- Tenant id on every row with Postgres RLS, plus an automated cross-tenant test in CI.
- Append-only audit log for every write.
- All external content (feeds, uploads, MCP input, scanner input) is untrusted: validated, size limited, sanitised before rendering and before any LLM call.
- Strict CSP, httpOnly secure cookies, CSRF protection, rate limiting, security headers.
- Evidence encrypted at rest. Secrets only from the environment or a secret manager, never in the repo.
- Outbound fetches go through an allow-list to prevent SSRF.
- CI blocks merges on clippy, tests, cargo-audit, cargo-deny and npm audit.

## 9. Deferred decisions and notes

- Hosting provider and production identity provider are chosen in WP 8.1. Everything ships as containers, so any cloud works.
- Billing is optional in WP 8.3.
- Licence (open source or proprietary) is decided before the first public release. It does not block the build.
- Several Opus 5.5 agents at high effort use a Pro subscription's allowance quickly. `STATUS.md` makes stopping and resuming safe, and parallel builders can be run one at a time when limits are tight.
- MITRE ATLAS content needs attribution under its terms of use, and AEGIS must not imply MITRE endorsement. The Documentation agent records this in `docs/compliance/`.
- ATLAS changes monthly and IDs were renamed and merged in 2026. `aegis-data` pins a version, and the update procedure re-validates every rule and crosswalk row.
- The rules and crosswalks are the intellectual core. Wrong mappings make the tool misleading, which is why curation sits with Opus 5.5 and every row carries a source.
- Future option (owner, 2026-11-24): import OpenTelemetry GenAI traces (OTLP) as runtime evidence of what an agent actually did (tool calls, outbound sends), read-only through the same review queue (ADR 0031). Fits phase 5 or 7; not scheduled. Check the GenAI semantic conventions are stable first.

## 10. Verification

- `cargo test --workspace` including golden tests for the engine.
- Cross-tenant isolation and role authorisation matrix tests against a real Postgres (testcontainers).
- Playwright end-to-end suite for each phase's exit scenario.
- Fuzz targets for the rule parser and every file importer.
- MCP server exercised from Claude Code and the MCP inspector.
- `cargo audit`, `cargo deny`, `npm audit` clean in CI.
- A Security and QA gate report saved under `docs/security/` for every phase.
