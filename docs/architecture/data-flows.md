# Data flows

This page shows, step by step, how data moves through AEGIS in five main situations. Each is drawn as a *sequence diagram*: participants across the top, time flowing downwards, arrows for messages.

> **Status: designed, not built.** None of these flows runs yet. They follow the decision records ([ADRs](../adr/README.md)), which are newer than the plan where the two differ. Exact endpoint paths, apart from the sign-in ones fixed in ADR 0005, are set in WP 1.1 (REST API) and WP 3.1 (MCP tools); names below marked "illustrative" may change.

Trust boundaries (B1 to B8) are defined in [overview.md, section 3](overview.md#3-trust-boundaries). In short: B1 browser to API, B2 scripts and AI clients to API and MCP, B3 uploaded files, B4 application to database and file storage, B5 identity provider, B6 tenant's LLM, B7 feeds, cloud APIs and team tools, B8 build-time content (ATLAS, rules).

## 1. Sign-in

```mermaid
sequenceDiagram
    autonumber
    actor U as Person (browser)
    participant API as aegis-api
    participant DB as PostgreSQL
    participant IdP as Identity provider

    U->>API: GET /api/v1/auth/login
    API->>DB: store login attempt (random state, nonce, PKCE verifier, 10 min expiry)
    API-->>U: short-lived login cookie + redirect to IdP
    U->>IdP: sign in (password, MFA: handled by the IdP)
    IdP-->>U: redirect to /api/v1/auth/callback with a one-time code
    U->>API: GET /api/v1/auth/callback?code&state
    API->>DB: look up login attempt, check state matches
    API->>IdP: exchange code + PKCE verifier (server to server)
    IdP-->>API: ID token
    API->>API: check signature, issuer, audience, expiry, nonce. Keep issuer, subject, email, name. Discard IdP tokens
    API->>DB: which tenants does this person belong to?
    alt no membership and no matching invitation
        API->>DB: audit auth.login_denied
        API-->>U: "no access" page
    else one tenant (or person picks one of several)
        API->>DB: create session (store only its hash, tenant, user, CSRF token) + audit auth.login
        API-->>U: __Host-aegis_session cookie (HttpOnly, Secure, SameSite=Lax), redirect into the app
    end
    U->>API: GET /api/v1/session
    API-->>U: user, tenant, role, permission list, CSRF token
```

**Walkthrough.** The person clicks "sign in" and is sent to the identity provider, which checks their password and any second factor. AEGIS never sees the password. The provider sends the browser back with a one-time code, which AEGIS swaps for a signed statement of who the person is. AEGIS checks that statement carefully, finds which organisations the person belongs to, and creates a session. The browser receives only a random cookie that its scripts cannot read; the session details stay in the database. From then on, every change the browser asks for must also carry the session's CSRF token.

**Boundaries crossed.** B1 (browser to API), B5 (API to identity provider), B4 (API to database). The session is fixed to one tenant from this point; switching tenant creates a new session. Source: [ADR 0005](../adr/0005-authentication-and-authorisation.md).

## 2. Registering an asset and getting its threat profile

```mermaid
sequenceDiagram
    autonumber
    actor D as Developer (browser)
    participant API as aegis-api
    participant DBL as aegis-db
    participant DB as PostgreSQL (RLS)
    participant ENG as aegis-engine (pure)

    D->>API: POST /api/v1/assets (illustrative) + session cookie + X-CSRF-Token
    API->>DBL: look up session hash, get tenant, user, current role
    API->>API: role has assets:write? CSRF and Origin match?
    API->>DBL: begin tenant transaction (tenant from session)
    DBL->>DB: set aegis.tenant_id for this transaction only
    API->>API: validate name, links and each attribute against the vocabulary
    DBL->>DB: insert asset, attributes (with who set them and how), audit asset.create
    DBL->>DB: commit
    API-->>D: 201 Created

    D->>API: run assessment (illustrative) + CSRF token
    API->>API: role has assessments:run?
    API->>DBL: begin tenant transaction
    DBL->>DB: load asset and neighbours up to two links away
    DBL->>ENG: assess(asset graph, signed rule set, ATLAS release)
    ENG-->>DBL: findings (applies or undetermined), evidence, trace
    DBL->>DB: store assessment with its exact input, findings, snapshot, audit assessment.run
    DBL->>DB: commit
    API-->>D: threat profile: techniques, rule and reason for each, ATLAS mitigations, open questions
```

**Walkthrough.** A developer adds an agent and answers questions about it ("does it read content from outside?", "what can it do?"). AEGIS checks the person is allowed, that the request really came from the AEGIS page, and that every answer uses a known fact name and an allowed value. It saves the asset, records who set each fact, and writes an audit entry in the same step. When an assessment runs, AEGIS loads the asset and what it is connected to, and hands them to the rules engine. The engine cannot reach the network, database or clock, so it can only use what it is given. It returns every technique that applies with the rule and the reason, plus "undetermined" items where a fact is missing. AEGIS stores the result together with the exact input, so the same answer can be reproduced later.

Whether an assessment runs automatically after every change or only on request is decided in WP 1.1; the diagram shows it as a separate step.

**Boundaries crossed.** B1 (browser to API), B4 (API to database, under row-level security). It also crosses the inner boundary around the engine: only validated data goes in. Sources: [ADR 0004](../adr/0004-tenancy-and-row-level-security.md), [0006](../adr/0006-rules-only-mapping.md), [0009](../adr/0009-asset-model-and-vocabulary.md), [0013](../adr/0013-errors-logging-audit.md).

## 3. A rule-set change going through sign-off

```mermaid
sequenceDiagram
    autonumber
    actor C as Curator agent
    participant R as Repository (rules/)
    participant CI as CI checks
    actor O as Orchestrator
    actor P as Product owner
    participant B as Built programs

    C->>R: edit rules/mapping/*.yaml, raise version in ruleset.yaml
    C->>C: aegis-cli rules check (validate locally)
    C->>CI: propose the change
    CI->>CI: validate every rule against vocabulary and pinned ATLAS, check coverage, compute bundle fingerprint
    CI-->>O: FAIL "rule set changed without sign-off"
    O->>P: review sheet (docs/methodology/review-sheets/), every changed rule in plain language
    alt owner asks for corrections
        P-->>O: comments
        O->>C: corrections, start again
    else owner approves
        P-->>O: approved
        O->>R: append entry to rules/signoff.yaml (version, fingerprint, ATLAS release, name, date, review sheet)
        CI->>CI: re-run: last sign-off matches version and fingerprint
        CI-->>O: PASS, change can merge
    end
    R->>B: build compiles the rule files into the programs
    B->>B: at start-up, compute fingerprint, refuse to start if no sign-off matches
```

**Walkthrough.** The Curator writes or changes rules and runs the checker, which rejects unknown fact names, outdated ATLAS IDs and malformed conditions. Every change, even a comma, needs a new version number. CI recomputes the fingerprint of the whole rule bundle and blocks the change because nobody has signed off that exact fingerprint yet. The orchestrator turns the change into a readable review sheet for the product owner. Only after approval is a sign-off line added, and only then can the change merge. Programs carry the rules inside them and check the fingerprint every time they start; production will not run unsigned rules.

**Boundaries crossed.** B8 (build-time content into the engine). No customer data is involved. Sources: [ADR 0008](../adr/0008-rule-format-and-versioning.md). Details in [rules and sign-off](../methodology/rules-and-signoff.md).

## 4. Adopting a new ATLAS release

```mermaid
sequenceDiagram
    autonumber
    participant M as MITRE ATLAS (upstream)
    actor O as Orchestrator
    actor C as Curator agent
    participant R as Repository
    actor P as Product owner
    participant CLI as aegis-cli migrate
    participant DB as PostgreSQL
    participant W as aegis-worker

    M-->>O: new dated release published (a scheduled CI check may open an issue)
    O->>R: download dated file to data/atlas/, record SHA-256 in README
    C->>C: aegis-cli atlas diff old new (added, removed, renamed IDs, changed meaning, affected rules)
    C->>R: update id-changes.yaml (each entry with a source), fix rules and crosswalks
    R->>R: CI validates everything against the new release
    O->>P: review sheet for the new rule-set version
    P-->>O: sign-off
    O->>R: release a new AEGIS version
    Note over CLI,DB: at each installation, on upgrade
    CLI->>DB: load the new release beside the old ones (keyed by release and ID)
    CLI->>DB: copy rule-set version and sign-off
    CLI->>DB: enqueue one job per tenant
    W->>DB: per tenant: re-point controls on replaced mitigation IDs (audit), mark split or removed ones "needs review"
    W->>DB: per tenant: re-assess every asset, snapshots labelled "content upgrade"
```

**Walkthrough.** AEGIS never downloads ATLAS by itself while running. When MITRE publishes a new release, the team downloads the dated file and records its fingerprint. A comparison tool lists what changed. MITRE does not publish a machine-readable list of renamed or removed IDs, so the Curator maintains one by hand, citing MITRE's changelog for each entry. Rules are fixed, CI checks them against the new release, and the product owner signs off. The new AEGIS version then ships. At each installation the upgrade loads the new release next to the old ones, moves controls whose mitigation was simply renamed, flags the rest for review, and re-runs every assessment. Old findings are never rewritten; screens show the old ID and what it is called now.

**Boundaries crossed.** B8 (new content enters the build, checked by fingerprint and strict parsing), then B4 at each installation. ATLAS text is still treated as untrusted when shown on screen, because it quotes real attack payloads. Sources: [ADR 0007](../adr/0007-atlas-releases-and-id-changes.md), [0002](../adr/0002-workspace-and-crate-boundaries.md). This replaces the plan's "ATLAS sync" worker job.

## 5. An MCP client asking for an assessment

```mermaid
sequenceDiagram
    autonumber
    participant AI as AI client (e.g. Claude Code)
    participant MCP as aegis-mcp
    participant DBL as aegis-db
    participant DB as PostgreSQL (RLS)
    participant ENG as aegis-engine (pure)

    AI->>MCP: tool call assess_agent(asset) + Authorization: Bearer aegis_pat_…
    MCP->>DBL: look up token by its hash
    DBL-->>MCP: tenant, owner, scopes, expiry
    MCP->>MCP: effective rights = token scopes ∩ owner's current role
    alt missing assessments:run, expired or revoked
        MCP->>DB: audit authz.denied
        MCP-->>AI: refused
    else allowed
        MCP->>MCP: validate arguments against schema and size limits
        MCP->>DBL: begin tenant transaction (tenant from token)
        DBL->>ENG: assess(asset graph, signed rule set, ATLAS)
        ENG-->>DBL: findings
        DBL->>DB: store assessment and audit (same operation the REST API uses)
        MCP-->>AI: findings for this tenant only, size-capped
    end
```

**Walkthrough.** An AI assistant connects with an API token that a person created. AEGIS looks the token up by its fingerprint, finds the organisation and the person behind it, and works out what the token may do: only actions that are both in the token's scopes and allowed by the person's role today. If the person has left the organisation, the token stops working. Tool arguments are checked before use. The assessment runs through exactly the same database operation as the web app, so behaviour cannot drift between the two. The answer contains only that organisation's data and has a size limit. Tool descriptions are fixed text inside the program, so nothing stored in the database can rewrite them. Write tools such as `register_asset` need a write scope that is never preselected.

Whether `assess_agent` stores an assessment or only evaluates, and its exact arguments, are fixed in WP 3.1.

**Boundaries crossed.** B2 (AI client to MCP server), B4 (to the database under row-level security). Sources: [ADR 0005](../adr/0005-authentication-and-authorisation.md), [0010](../adr/0010-api-contract.md), [0011](../adr/0011-untrusted-input.md) rule 7. See also the AI-specific threats in [the threat model](../security/threat-model.md).
