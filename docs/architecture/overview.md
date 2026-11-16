# AEGIS architecture overview

This page explains, in plain language, what the parts of AEGIS are, who and what they talk to, and where the security borders are. Decisions behind it are in [docs/adr/](../adr/README.md); the code layout is in [workspace.md](workspace.md).

## What AEGIS does, in one paragraph

A customer lists their AI systems in AEGIS: agents, models, datasets, tools, MCP servers, knowledge bases and applications, with simple facts about each ("reads emails from outside: yes", "can run shell commands: yes"). AEGIS applies a fixed, reviewed set of rules to those facts and shows which MITRE ATLAS attack techniques apply to each system, why, which defences ATLAS recommends, and which of those the customer already has. It also watches new AI threat reports and tells the customer which ones affect their systems. No AI model is involved in deciding what applies; an optional assistant can use the customer's own model to answer questions.

## 1. System context: AEGIS and the world around it

```mermaid
flowchart LR
    people["People<br/>admin, security analyst,<br/>developer, auditor"]
    aiclient["AI clients<br/>Claude Code and other MCP clients"]
    scripts["Scripts and CI pipelines"]

    aegis(["AEGIS"])

    idp["Identity provider<br/>OIDC sign-in, SCIM"]
    llm["Tenant's own LLM<br/>optional, local or cloud"]
    feeds["Threat intelligence sources<br/>AI Incident Database, AVID,<br/>NVD, GitHub advisories, RSS"]
    platforms["Code and cloud platforms<br/>GitHub, AWS, Azure, Google Cloud"]
    tools["Team tools<br/>Jira, ServiceNow, Slack,<br/>Teams, SIEM"]
    mitre["MITRE ATLAS releases"]

    people -->|"web browser"| aegis
    aiclient -->|"MCP over HTTPS, API token"| aegis
    scripts -->|"REST API, API token"| aegis
    aegis -->|"sign-in redirect"| idp
    idp -->|"user provisioning, phase 7"| aegis
    aegis -.->|"assistant questions, if connected"| llm
    aegis -->|"fetch new items"| feeds
    aegis -->|"read-only discovery"| platforms
    aegis -->|"tickets, alerts, events"| tools
    tools -->|"ticket status updates"| aegis
    mitre -.->|"reviewed and bundled at build time,<br/>never fetched at run time"| aegis
```

Who uses it:
- **Admins** set up the tenant, people, sign-in, integrations and the optional LLM connection.
- **Security analysts** run assessments, manage controls and evidence, review threat intelligence and approve risk acceptances.
- **Developers** register and describe the AI systems they build and import scan results.
- **Auditors** read everything, export reports and read the audit log, and change nothing.
- **AI clients** (through MCP) and **scripts** (through the REST API) use API tokens with limited scopes.

## 2. Containers: the running pieces

A *container* here means a separately running program or service, not necessarily a Docker container.

```mermaid
flowchart TB
    browser["Web app<br/>React, runs in the browser"]
    aiclient["AI client"]

    subgraph aegis["AEGIS installation"]
        proxy["Reverse proxy<br/>TLS, phase 8"]
        api["aegis-api<br/>REST API, sign-in,<br/>serves the web app files"]
        mcp["aegis-mcp<br/>MCP server"]
        worker["aegis-worker<br/>jobs and schedules"]
        cli["aegis-cli<br/>migrations, admin,<br/>offline assessment"]
        pg[("PostgreSQL 16<br/>all data, row-level security,<br/>sessions, job queue")]
        s3[("Object storage<br/>evidence files, encrypted")]
    end

    idp["Identity provider"]
    llm["Tenant's LLM"]
    ext["Feeds, cloud APIs,<br/>team tools"]

    browser -->|"HTTPS, session cookie"| proxy
    aiclient -->|"HTTPS, API token"| proxy
    proxy --> api
    proxy --> mcp
    api -->|"SQL as aegis_app"| pg
    mcp -->|"SQL as aegis_app"| pg
    worker -->|"SQL as aegis_app"| pg
    cli -->|"SQL as aegis_owner"| pg
    api -->|"evidence upload and download"| s3
    worker --> s3
    api -->|"OIDC code exchange"| idp
    browser -->|"sign-in page"| idp
    api -.->|"assistant, via SSRF guard"| llm
    worker -.->|"tag suggestions, via SSRF guard"| llm
    worker -->|"via SSRF guard"| ext
```

| Container | What it does | Talks to |
|---|---|---|
| Web app | Screens for every role. Plain files built once, no server of its own | `aegis-api` only (same address) |
| `aegis-api` | REST API, sign-in, sessions, permissions, reports, serves the web app | PostgreSQL, object storage, identity provider, tenant's LLM (assistant) |
| `aegis-mcp` | Lets AI clients search ATLAS, assess agents and list gaps with a scoped token | PostgreSQL |
| `aegis-worker` | Background work: feeds, matching, alerts, expiries, re-assessment after upgrades, discovery, integrations | PostgreSQL, object storage, outside services through the SSRF guard |
| `aegis-cli` | Database migrations, loading the bundled ATLAS release and rule set, creating tenants, rule checks, offline assessment from a file | PostgreSQL (owner role); nothing in offline mode |
| PostgreSQL | All data. Keeps tenants apart itself with row-level security. Also holds sessions and the job queue | |
| Object storage | Evidence files, encrypted at rest | |
| Identity provider | Proves who a person is. Keycloak in development; the customer's or our own IdP in production | |
| Tenant's LLM | Optional. Used only by the assistant and tag suggestions | |

The ATLAS release, the rule set and the attribute vocabulary are compiled into the programs. They change only when AEGIS is upgraded, after review and sign-off.

## 3. Trust boundaries

A *trust boundary* is a line where data passes from a less trusted place to a more trusted one. Every crossing needs a check.

```mermaid
flowchart LR
    subgraph z1["Zone 1: Internet and user devices (untrusted)"]
        browser["Browser"]
        aiclient["AI clients and scripts"]
        files["Uploaded files and<br/>scanned configs"]
    end

    subgraph z2["Zone 2: AEGIS application (trusted code)"]
        api["aegis-api"]
        mcp["aegis-mcp"]
        worker["aegis-worker"]
        engine["rules engine<br/>(pure, no I/O)"]
    end

    subgraph z3["Zone 3: Data stores (most sensitive)"]
        pg[("PostgreSQL")]
        s3[("Object storage")]
    end

    subgraph z4["Zone 4: Third parties (partly trusted)"]
        idp["Identity provider"]
        llm["Tenant's LLM"]
        ext["Feeds, cloud APIs,<br/>team tools"]
    end

    subgraph z5["Zone 5: Build time (reviewed content)"]
        content["ATLAS release, rules,<br/>vocabulary, sign-off"]
    end

    browser -->|B1| api
    aiclient -->|B2| api
    aiclient -->|B2| mcp
    files -->|B3| api
    api -->|B4| pg
    mcp -->|B4| pg
    worker -->|B4| pg
    api -->|B4| s3
    api -->|B5| idp
    api -->|B6| llm
    worker -->|B6| llm
    worker -->|B7| ext
    ext -->|B7| worker
    content -->|B8| engine
```

| Crossing | What crosses | Main controls |
|---|---|---|
| B1 browser to API | clicks, forms, uploads | TLS; `__Host-` session cookie (`HttpOnly`, `Secure`, `SameSite=Lax`); CSRF token and `Origin` check; permission check on every route; strict Content Security Policy; input limits and strict parsing; all text rendered as text |
| B2 AI clients and scripts to API and MCP | JSON requests, MCP tool calls | API token (hashed, expiring, scoped, limited by the owner's current role); scope check per route or tool; rate limits; schema validation and size caps; static tool descriptions |
| B3 files into the system | evidence, scan reports, configs | size and type checks before parsing; parsers are pure and fuzzed; random storage keys; no execution, no path following |
| B4 application to data stores | queries, files | runtime role `aegis_app` without owner or bypass rights; row-level security on every tenant table; tenant set per transaction; append-only audit log; evidence encrypted at rest; data stores not reachable from the internet |
| B5 identity provider | sign-in results | OIDC code flow with PKCE, state and nonce; ID token signature, issuer, audience and expiry checked; IdP tokens discarded after sign-in |
| B6 LLM | prompts out, text back | only when the tenant connected one; SSRF-checked address; key encrypted and never returned; tenant data excluded unless enabled; output treated as untrusted text and never applied automatically |
| B7 feeds, cloud APIs, team tools | fetched items, discovery results, webhooks | all outbound calls through `aegis-net` (HTTPS, address checks, no blind redirects, timeouts, size caps); inbound webhooks signature-checked; fetched content sanitised at render and labelled as data before any LLM call; discovered assets go to a review queue, never straight into the inventory |
| B8 build-time content | ATLAS release, rules, vocabulary | SHA-256 pinned ATLAS file; strict format parsing; rules validated against ATLAS; product owner sign-off tied to the bundle's fingerprint; production refuses unsigned rules; ATLAS text still treated as untrusted when rendered (it quotes real attack payloads) |

Two borders that are easy to miss:
- **Between tenants.** All tenants of the hosted edition share zone 2 and zone 3. PostgreSQL row-level security is the wall between them, backed by a cross-tenant test suite in CI (ADR 0004).
- **Inside zone 2, around the engine.** The rules engine cannot reach the network, database, clock or an LLM, so nothing at run time can change how a mapping is decided except the facts about the asset (ADR 0006).

## Editions

Both editions run the same programs ([ADR 0003](../adr/0003-two-editions-one-codebase.md)). The hosted edition serves many tenants and uses our identity provider, which can connect each customer's own sign-in. The self-hosted edition runs one tenant inside the customer's network, uses the customer's identity provider, and makes no outbound calls until an admin turns each feature on.
