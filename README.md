# AEGIS

**AI Exploit, Governance & Intelligence Shield**

AEGIS is a multi-tenant security and governance platform for organisations that build or run AI agents. It maps each registered system to the MITRE ATLAS techniques that apply, records why, and tracks the matching mitigations as controls.

**Status: in active development.** Phases 0, 1 and 2 of the nine-phase plan are complete and gated. Phase 2b (offline config import) is implemented; its security gate is still marked in progress in `STATUS.md`. Later modules, including the MCP server, threat-intelligence feed, live discovery, assistant and production packaging, remain planned. AEGIS is still a work in progress toward a first release.

## What it does

An organisation lists its AI systems in AEGIS: agents, applications, models, datasets, tools, MCP servers, knowledge bases, pipelines and ML platforms. Each asset carries facts from a fixed vocabulary, for example whether an agent reads untrusted input or can run shell commands.

AEGIS then applies a signed rule set to those facts. The mapping is deterministic. The same facts and the same rules always produce the same findings, and every finding names the rule, the facts it tested, and a plain-language rationale. Mapping uses those signed rules only.

From that threat profile the current product can:

- show which ATLAS techniques apply, which are undetermined because a fact is missing, and which ATLAS mitigations are recommended
- track those mitigations as controls, with evidence, verification and risk acceptance
- rank controls to fix first and give a go / go-with-conditions / no-go summary
- show coverage as a heatmap, trends over time, and framework views
- export PDF and CSV reports and an ATLAS Navigator layer
- import MCP client configs, MCP `tools/list` results and OAuth scope lists through a review queue, with the source file recorded on each confirmed fact

Seven crosswalks link ATLAS to other frameworks: OWASP Top 10 for LLM Applications, OWASP agentic threats, NIST AI RMF, NIST AI 600-1, ISO/IEC 42001, the EU AI Act, and MITRE ATT&CK. A crosswalk is a mapping aid for reading findings in another framework's terms.

The pinned ATLAS release is 2026.10 (format 6.1.0): 16 tactics, 221 techniques and sub-techniques, 44 mitigations and 77 case studies. Rule set `aegis-core` 1.0.0 contains 97 signed rules. Those rules cover 165 of the 221 techniques. The other 56 are listed as not decidable from asset facts, each with a reason. Vocabulary v1 has nine asset types and 48 attributes.

## Architecture

The running pieces that exist today are:

| Piece | Role |
|---|---|
| `web/` | Browser app. Built once to static files and served by `aegis-api` |
| `aegis-api` | REST API under `/api/v1`, OIDC sign-in, sessions, permissions, reports, and hosting of the built web app |
| `aegis-cli` | Migrations, tenant admin, rule and catalogue checks, offline assessment, offline import |
| PostgreSQL 16 | The only state store: tenant data, sessions, audit log, encrypted evidence |
| Keycloak | Development identity provider. Production uses an external OIDC provider |

The web app and the API share one origin. In development, Vite proxies `/api` to `http://localhost:8080`.

Tenant isolation is enforced in PostgreSQL with row-level security. The API connects as `aegis_app`, which cannot bypass RLS. Migrations and tenant creation use `aegis_owner`. The audit log is append-only.

The rules engine (`aegis-engine`) is a pure crate: no network, database, clock or model. Config parsers in `aegis-scan` are also pure. Outbound HTTP goes through `aegis-net`.

Two editions are designed from one codebase, selected by `AEGIS_EDITION`: hosted (`saas`) and self-hosted (`self_hosted`). Production containers and the self-hosted install bundle are phase 8 work.

### Tech stack

Verified from the workspace manifests, lockfiles and CI:

| Layer | What is in the repo |
|---|---|
| Backend | Rust 1.100.0, edition 2024, `#![forbid(unsafe_code)]`. `axum` 0.8, `tokio`, `sqlx` 0.9 (runtime queries), `utoipa`, `jsonwebtoken` |
| Database | PostgreSQL 16 with row-level security. Migrations `0001` to `0013` |
| Auth | OIDC authorisation-code flow with PKCE. Session cookie, CSRF checks, scoped API tokens. Keycloak 26 in development |
| API contract | OpenAPI generated from the Rust code (`docs/api/openapi.json`, 82 operations). TypeScript types generated from that file |
| Frontend | TypeScript, React 19, Vite, Tailwind CSS 4, TanStack Router and Query. shadcn/ui-style components |
| Evidence | Files stored in PostgreSQL, encrypted with AES-256-GCM (`AEGIS_EVIDENCE_KEYS`) |
| Tests | `cargo test`, golden snapshots (`insta`), testcontainers, Vitest, Playwright, cargo-fuzz |
| Supply chain | `cargo-deny`, `cargo-audit`, `npm audit` on shipped frontend code, CycloneDX SBOM on `main` |

Crates present in `crates/`:

| Crate | Kind | Purpose |
|---|---|---|
| `aegis-data` | pure | Load and validate the pinned ATLAS release |
| `aegis-engine` | pure | Vocabulary, rules, scoring, review ranking, crosswalks |
| `aegis-scan` | pure | Parse MCP configs, `tools/list` results and OAuth scope lists |
| `aegis-db` | gateway | PostgreSQL access, tenant transactions, audit log |
| `aegis-net` | gateway | Outbound HTTP with SSRF checks |
| `aegis-api` | program | REST API and web host |
| `aegis-cli` | program | Admin, checks, offline assess and import |

`aegis-mcp`, `aegis-worker`, `aegis-llm`, `aegis-discover` and `aegis-integrations` remain planned for later phases.

## Current development status

Live progress is tracked in [`STATUS.md`](STATUS.md). Some older pages under `docs/` still describe earlier phases as unbuilt; treat `STATUS.md` and the phase gate reports as current.

| Phase | Scope | Status |
|---|---|---|
| 0 | Foundations: ATLAS loader, workspace, web scaffold, CI | Done. Gate passed |
| 1 | Rules engine, tenancy, core API, CLI | Done. Gate passed 18 November 2026 |
| 2 | Web app, controls, heatmap, compliance views, reports | Done. Gate passed 24 November 2026 |
| 2b | Offline config import and review queue | Implementation done. WP 2b.5 gate still `doing` in `STATUS.md` |
| 3 | MCP server | Planned |
| 4 | Tailored threat-intelligence feed | Planned |
| 5 | Validation, remaining scanners, live discovery | Planned |
| 6 | Training and optional assistant | Planned |
| 7 | Ticketing, chat, SIEM, SCIM | Planned |
| 8 | Hardening, production and self-hosted packaging | Planned |

Signed content today:

- rule set `aegis-core` 1.0.0, approved 17 November 2026
- capability catalogue `capability-map` 1.0.0, approved 24 November 2026
- crosswalk `owasp-llm-top10` 1.0.0, approved 24 November 2026

The other six crosswalks are written and unsigned. Production shows only signed crosswalks. Development can show unsigned ones with `AEGIS_ALLOW_UNSIGNED_RULES=true`.

Phase 2b accepts three file kinds: MCP client configs, MCP `tools/list` results, and OAuth scope lists. Secret values found in a file are reported by key name and are not stored. Confirmed facts keep a provenance badge with the source file and hash. Live cloud discovery is phase 5.

The licence, hosting provider and production identity provider are still open decisions.

## Local development

These commands come from the repository docs, `web/README.md`, CI, and the CLI help. The API and CLI read configuration from the process environment, so the values in `deploy/.env` need to be exported before those programs start.

Prerequisites used by this project: Git, Rust 1.100.0 (pinned in `rust-toolchain.toml`), Node 24, and Docker with Compose.

### Offline assessment

This path needs no database and no network:

```
cargo run --locked -p aegis-cli -- rules check
cargo run --locked -p aegis-cli -- assess rules/reference-agents/ra-1-support-inbox/input.yaml
```

Other CLI commands that exist:

```
cargo run --locked -p aegis-cli -- --help
cargo run --locked -p aegis-cli -- rules fingerprint
cargo run --locked -p aegis-cli -- crosswalks fingerprint
cargo run --locked -p aegis-cli -- catalogue fingerprint
cargo run --locked -p aegis-cli -- import --help
```

### Development stack

```
cp deploy/.env.example deploy/.env
docker compose -f deploy/docker-compose.yml --env-file deploy/.env up -d
```

`deploy/docker-compose.yml` starts PostgreSQL 16 on `127.0.0.1:5432` and Keycloak on `127.0.0.1:8081`. The Keycloak realm `aegis-dev` includes users `admin@aegis.test`, `analyst@aegis.test`, `developer@aegis.test`, `auditor@aegis.test` and `outsider@aegis.test`. The development password is `dev-only-password`. Those values are for local use only.

Load the same variables into the shell, then apply migrations and create a tenant. Local Keycloak uses HTTP, so the API also needs `AEGIS_OIDC_ALLOW_HTTP=true`.

```
set -a
. ./deploy/.env
set +a
export AEGIS_OIDC_ALLOW_HTTP=true

cargo run --locked -p aegis-cli -- migrate
cargo run --locked -p aegis-cli -- tenant create --name local --admin-email analyst@aegis.test
```

`deploy/.env.example` sets `AEGIS_PUBLIC_URL=http://localhost:5173`, which matches the Vite dev server. Start the API, then the web app:

```
cargo run --locked -p aegis-api -- serve
```

In another terminal:

```
cd web
npm install
npm run dev
```

Open `http://localhost:5173` and sign in as `analyst@aegis.test`. Sign-in accepts the open invitation created by `tenant create` when Keycloak confirms that email address.

To serve the built web app from the API instead, set `AEGIS_PUBLIC_URL=http://localhost:8080`, build the frontend, and open `http://localhost:8080`:

```
cd web
npm run build
```

Browser end-to-end tests use that second layout. `STATUS.md` records the sequence: compose up, `aegis-cli migrate`, `tenant create --name e2e --admin-email analyst@aegis.test`, then `aegis-api serve` with `AEGIS_PUBLIC_URL=http://localhost:8080`, `AEGIS_OIDC_ALLOW_HTTP=true` and `AEGIS_LISTEN=127.0.0.1:8080`. From `web/`:

```
AEGIS_E2E_MINT=1 npx playwright test mint-token
AEGIS_E2E_TOKEN="$(< test-results/e2e-token)" npx playwright test phase2-exit
```

### Checks

From the repository root, matching CI:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked -- --include-ignored
cargo run -q --locked -p aegis-api -- openapi
```

`--include-ignored` runs the PostgreSQL testcontainers suites and needs Docker.

From `web/`:

```
npm ci
npm run lint
npm run typecheck
npm test
npm run build
```

`npm run gen:api` regenerates `web/src/lib/api/schema.d.ts` from `docs/api/openapi.json`.

## Repository layout

```
crates/           Rust workspace members
web/              React app
migrations/       SQL migrations, embedded by aegis-db
rules/            Rule set, vocabulary, coverage list, sign-off
crosswalks/       ATLAS-to-framework mappings and sign-off
catalogues/       Tool and scope to capability map
data/atlas/       Pinned MITRE ATLAS 2026.10 release
docs/             Plan, architecture, ADRs, methodology, security gates
deploy/           Development Compose file, Keycloak realm, env template
STATUS.md         Work-package tracker
```

## Documentation

Start with [`STATUS.md`](STATUS.md) and [`docs/PLAN.md`](docs/PLAN.md). Further reading:

- [`docs/handbook.md`](docs/handbook.md) — product overview and glossary
- [`docs/architecture/overview.md`](docs/architecture/overview.md) — running parts and trust boundaries
- [`docs/architecture/workspace.md`](docs/architecture/workspace.md) — crate map
- [`docs/adr/README.md`](docs/adr/README.md) — architecture decision records
- [`docs/methodology/rules-and-signoff.md`](docs/methodology/rules-and-signoff.md) — how mapping rules are written and approved
- [`docs/security/threat-model.md`](docs/security/threat-model.md) — threats against AEGIS itself
- [`docs/compliance/mitre-atlas-usage.md`](docs/compliance/mitre-atlas-usage.md) — ATLAS pin, attribution and terms
- [`web/README.md`](web/README.md) — frontend commands

## MITRE ATLAS

AEGIS uses MITRE ATLAS content under MITRE's terms of use. MITRE has not endorsed AEGIS. The pinned file, hash and source are recorded in [`data/atlas/README.md`](data/atlas/README.md).

## Licence

The licence is still an open decision, recorded in `STATUS.md`, and is due before the first product release.
