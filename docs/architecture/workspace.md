# Workspace and crate map

This page shows how the code is divided and which part may use which. The reasons are in [ADR 0002](../adr/0002-workspace-and-crate-boundaries.md). A *crate* is a Rust package; the *workspace* is the set of crates built together from the repository root.

Three kinds of crate:
- **Pure**: only computes. No network, database, files, clock, environment or randomness. Same input, same output.
- **Gateway**: the only doors to the outside. `aegis-db` for PostgreSQL, `aegis-net` for outbound web calls.
- **Program**: something that runs (`aegis-api`, `aegis-mcp`, `aegis-worker`, `aegis-cli`). Programs wire everything together and never depend on each other.

## Dependency diagram

Arrows point from a crate to the crates it may depend on.

```mermaid
flowchart TD
    subgraph programs["Programs"]
        api["aegis-api"]
        mcp["aegis-mcp"]
        worker["aegis-worker"]
        cli["aegis-cli"]
    end
    subgraph adapters["Outbound adapters"]
        llm["aegis-llm"]
        discover["aegis-discover"]
        integrations["aegis-integrations"]
    end
    subgraph gateways["Gateways"]
        db["aegis-db<br/>(PostgreSQL)"]
        net["aegis-net<br/>(outbound HTTP)"]
    end
    subgraph pure["Pure crates (no I/O)"]
        scan["aegis-scan"]
        engine["aegis-engine"]
        data["aegis-data"]
    end

    api --> db
    api --> scan
    api --> llm
    api --> discover
    api --> integrations
    mcp --> db
    worker --> db
    worker --> scan
    worker --> llm
    worker --> discover
    worker --> integrations
    cli --> db
    cli --> scan

    llm --> net
    discover --> net
    discover --> engine
    integrations --> net

    db --> engine
    scan --> engine
    engine --> data
```

Programs may also use `aegis-engine` and `aegis-data` directly; those edges are left out of the diagram to keep it readable. Anything not drawn is not allowed.

## Crates

**`aegis-data`** (pure). Loads the pinned MITRE ATLAS release that is compiled into the program, checks its SHA-256, parses format 6.1.x into a typed model (tactics, techniques, mitigations, case studies, entities, software and the links between them), validates it, and resolves renamed, moved, split and removed IDs through `data/atlas/id-changes.yaml`. Depends on no other AEGIS crate. Must never read files at run time, download anything, or alter ATLAS text (descriptions are kept verbatim, including the hostile examples they quote; escaping happens when rendering).

**`aegis-engine`** (pure). The product's core: the attribute vocabulary, asset and link types, the rule parser and validator, the evaluator, the risk score and the bundled, signed rule set. `assess(asset graph, rules, ATLAS) -> assessment` is a pure function with the guarantees in [ADR 0006](../adr/0006-rules-only-mapping.md). May depend on `aegis-data`. Must never do I/O, read the clock, use randomness, use `HashMap` or `HashSet`, use floating point in scores, call an LLM, or let one rule remove another rule's finding.

**`aegis-scan`** (pure). Turns configuration files (MCP client configs, Claude Code settings, agent framework manifests) and red-team result files (garak, PyRIT, promptfoo) into proposed assets, attributes and scan findings. Takes bytes and returns typed results; callers read files and store results. May depend on `aegis-engine` and `aegis-data`. Must never open files, follow paths found inside the input, extract archives without the limits set in phase 5, or write to the inventory directly.

**`aegis-net`** (gateway). The only crate with an HTTP client. Offers one outbound client that enforces the SSRF rules in [ADR 0011](../adr/0011-untrusted-input.md): HTTPS only (unless the self-hosted admin allows otherwise), resolve then check every address, connect to the checked address, no automatic redirects, timeouts and response size caps. Depends on no other AEGIS crate. Must never be bypassed: no other crate may depend on `reqwest`, `hyper` clients or raw sockets (vendor SDK exception in ADR 0002).

**`aegis-db`** (gateway). The only crate that talks to PostgreSQL. Holds migrations (embedded from `migrations/`), the tenant transaction type `TenantTx` that sets the tenant for row-level security, every query, the role and permission table, session and token lookup, the audit log writer, encryption of stored secrets, the job queue functions, and the shared transactional operations that several programs need (register an asset, run and store an assessment, re-point controls after an ATLAS upgrade). May depend on `aegis-engine` and `aegis-data`. Must never expose its connection pool, run a tenant query outside a `TenantTx`, use session-level `SET`, build SQL from input, or make network calls other than to PostgreSQL.

**`aegis-llm`** (outbound adapter). The `LlmProvider` trait and one adapter per API style: OpenAI-compatible first, then Anthropic, Gemini and Bedrock. May depend on `aegis-net`. Must never read the database (the caller passes connection settings and the decrypted key), log prompts, replies or keys, or be required by any feature other than the assistant and tag suggestions.

**`aegis-discover`** (outbound adapter). Read-only connectors that list AI assets in GitHub, AWS Bedrock, Azure AI and Google Vertex and return them as proposed assets for a "discovered" queue. May depend on `aegis-net`, `aegis-engine` and `aegis-data`. Must never write to the inventory, request more than read-only permissions, or store credentials (the caller passes them in).

**`aegis-integrations`** (outbound adapter). Jira, ServiceNow, Slack, Teams, SIEM export and SCIM mapping. Takes neutral event structs it defines itself and returns delivery results. May depend on `aegis-net`. Must never read the database or send one tenant's event to another tenant's destination (the caller passes exactly one tenant's settings per call).

**`aegis-api`** (program). The REST API under `/api/v1`, OIDC sign-in, sessions, CSRF protection, API token authentication, permission checks, rate limiting, security headers, OpenAPI generation (`aegis-api openapi`), report export, and serving the built web app from `web/dist/`. May depend on any library crate. Must never depend on another program, connect to the database as the owner role, run migrations, or contain business rules that the MCP server or worker also need (those go in `aegis-db` or `aegis-engine`).

**`aegis-mcp`** (program). The MCP server over streamable HTTP, using `rmcp`. Authenticates API tokens, checks scopes per tool, and calls the same `aegis-db` operations as the API. May depend on `aegis-db`, `aegis-engine` and `aegis-data`. Must never depend on `aegis-api`, build tool descriptions from stored data, or return data from any tenant other than the token's.

**`aegis-worker`** (program). Runs the job queue and the fixed schedule: feed ingestion, tagging, matching, alerts, risk-acceptance expiry, re-pointing controls and re-assessing after an upgrade, discovery runs, integration deliveries, session clean-up. May depend on any library crate. Must never process two tenants in one transaction, download ATLAS releases, or serve HTTP other than a health endpoint.

**`aegis-cli`** (program). Two jobs. Admin: `migrate` (apply migrations and load the bundled ATLAS release and rule set, using the owner database role), `tenant create`, and `rules check` and `atlas diff` for the Curator. Offline: `assess <file.yaml>` evaluates assets described in a local file with no database or network. May depend on `aegis-db`, `aegis-scan`, `aegis-engine` and `aegis-data`. Must never be required by the running servers, or make network calls in offline mode.

## Repository layout

```
Cargo.toml              workspace manifest (members, shared dependencies, lints)
Cargo.lock              committed: we ship binaries
rust-toolchain.toml     pinned Rust version and components
clippy.toml             workspace clippy settings
deny.toml               cargo-deny policy (advisories, licences, bans, sources)
.sqlx/                  sqlx offline query metadata (from phase 1)
.github/workflows/      CI
crates/
  aegis-data/           pure: ATLAS model and loader          (phase 0)
  aegis-engine/         pure: vocabulary, rules, evaluator    (phase 1)
  aegis-scan/           pure: config scanners, importers      (phase 5)
  aegis-db/             gateway: PostgreSQL                    (phase 1)
  aegis-net/            gateway: outbound HTTP, SSRF guard     (phase 4, or earlier if needed)
  aegis-llm/            adapter: LLM providers                 (phase 6)
  aegis-discover/       adapter: asset discovery               (phase 5)
  aegis-integrations/   adapter: ticketing, chat, SIEM, SCIM   (phase 7)
  aegis-api/            program: REST API and web app host     (phase 1)
  aegis-mcp/            program: MCP server                    (phase 3)
  aegis-worker/         program: jobs and schedules            (phase 4)
  aegis-cli/            program: admin and offline assessment  (phase 1)
  <crate>/fuzz/         cargo-fuzz targets, excluded from the workspace
data/
  atlas/                pinned ATLAS release, README with SHA-256, manifest copy, id-changes.yaml
rules/
  ruleset.yaml          rule set header (ID, version, ATLAS release)
  vocabulary.yaml       asset types, links, attributes
  coverage.yaml         techniques that cannot be decided from attributes, with reasons
  mapping/*.yaml        the rules
  signoff.yaml          product owner sign-offs
crosswalks/             ATLAS to other frameworks (phase 2)
detections/             per-technique detection guidance (phase 4)
content/                training paths and quizzes (phase 6)
migrations/             SQL migrations, embedded by aegis-db
web/                    React app; builds to web/dist/
deploy/
  docker-compose.yml    development services: PostgreSQL, Keycloak, object storage
  .env.example          development settings template (copy to deploy/.env)
  postgres/init/        database roles for development
  keycloak/             development realm export
docs/                   documentation (adr/, architecture/, api/, security/, ...)
STATUS.md               progress tracker
```

Crates are created by the phase that first needs them. No empty placeholder crates.
