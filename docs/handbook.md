# AEGIS handbook

AEGIS (AI Exploit, Governance & Intelligence Shield) is a security product for organisations that build or run AI systems. This handbook explains what it does, its parts, who uses it, and the words used throughout the documentation.

> **Status, November 2026.** AEGIS has finished phase 1 of a nine-phase build (phases 0 to 8): the ATLAS loader, the rules engine with 97 signed rules, the multi-tenant database and API, and the CLI are built and passed their security gate on 18 November 2026. Web screens and everything from phase 2 on are not built yet. The module statuses below still show phase 0 and are corrected in the next documentation pass; [STATUS.md](../STATUS.md) is current. Each module below is marked with the phase that builds it and its current status. The design comes from [the plan](PLAN.md) and the [decision records](adr/README.md); where they differ, this handbook follows the decision records, which are newer.

## What AEGIS is

Most organisations that run AI agents cannot easily answer four questions:

1. Which known attacks on AI systems apply to each of our agents?
2. Which defences do we have in place?
3. Where are the gaps?
4. Which new AI incidents and vulnerabilities matter to *us*?

AEGIS answers them by starting from the customer's own AI systems. The customer lists their agents, models, datasets, tools, MCP servers, knowledge bases and applications, with simple facts about each ("reads emails from outside: yes", "can run shell commands: yes"). AEGIS applies a fixed, reviewed set of rules to those facts and shows which techniques from **MITRE ATLAS** (MITRE's public knowledge base of attacks on AI systems) apply, why, which defences ATLAS recommends, and which the customer already has.

What makes it different: the mapping from asset to attack technique is done by deterministic rules, not by an AI model. The same facts always give the same answer, and every answer names the rule that produced it. An AI model is used only for an optional assistant and optional tagging suggestions, and only if the customer connects their own model ([ADR 0006](adr/0006-rules-only-mapping.md), [ADR 0012](adr/0012-llm-provider-abstraction.md)).

## Who uses it

| Role | What they do in AEGIS |
|---|---|
| **Admin** | Sets up the organisation's space, invites people, assigns roles, configures sign-in, integrations and the optional AI model connection |
| **Security analyst** | Runs assessments, manages controls and evidence, reviews threat intelligence, approves risk acceptances |
| **Developer** | Registers and describes the AI systems they build, imports scan results |
| **Auditor** | Reads everything, exports reports, reads the audit log. Changes nothing |

Each person has exactly one role per organisation. Scripts and AI clients do not get a role of their own: they use an **API token** created by a person, limited to a list of allowed actions (*scopes*), and never able to do more than that person's role allows today. The full permission table is in [ADR 0005](adr/0005-authentication-and-authorisation.md).

## Modules

Status key: **Built** (exists and is tested), **In progress**, **Designed** (decisions written, no code), **Planned** (in the plan, detailed design not written yet).

| Module | What it does | Phase | Status |
|---|---|---|---|
| ATLAS data | Holds one exact, checked copy of a MITRE ATLAS release (currently 2026.10) and tracks IDs that MITRE renamed or removed | 0 | Data file pinned. Loader **In progress** (WP 0.4 not started) |
| Web app shell | The browser interface: navigation, layout, placeholder pages for every module | 0 | **Built** as a scaffold. No real screens yet |
| Inventory | The list of a customer's AI assets, the facts about each, and the links between them (agent uses tool, model trained on dataset) | 1 (API), 2 (screens) | **Designed** ([ADR 0009](adr/0009-asset-model-and-vocabulary.md)) |
| Rules engine and threat profile | Applies the signed rule set to each asset and lists the ATLAS techniques that apply, with the rule and reason for each | 1 | **Designed** ([ADR 0006](adr/0006-rules-only-mapping.md), [0008](adr/0008-rule-format-and-versioning.md)). No rules written yet |
| Controls and evidence | Tracks each recommended defence (ATLAS *mitigation*) per asset as a *control* with owner, status, due date and evidence files | 2 | **Planned** |
| Risk acceptance | Lets an approver accept a gap for a stated reason until an expiry date, then reopens it | 2 | **Planned** |
| Heatmap and trends | Shows coverage per asset and across the organisation, and how it changes over time | 2 | **Planned** |
| Framework crosswalks | Links ATLAS techniques to other frameworks (OWASP, NIST, ISO/IEC 42001, EU AI Act, MITRE ATT&CK). See [compliance](compliance/README.md) | 2 | **Planned**. No mapping content written |
| Reports | PDF and CSV exports for audits, plus an export for the ATLAS Navigator | 2 | **Planned** |
| MCP server | Lets AI assistants such as Claude Code query AEGIS (search ATLAS, assess an agent, list gaps) with a limited token | 3 | **Designed** in outline; tool contracts come in WP 3.1 |
| Threat intelligence feed | Collects new AI incidents and advisories, tags them to ATLAS techniques, and tells each customer which ones affect their assets | 4 | **Planned** |
| Detection guidance | For each technique: what to log, what to look for, and a detection rule where possible | 4 | **Planned** |
| Validation | Scans configuration files and imports red-team test results (garak, PyRIT, promptfoo) to show whether controls really work | 5 | **Planned** |
| Asset discovery | Read-only connectors that find AI assets in GitHub, AWS Bedrock, Azure AI and Google Vertex and put them in a queue to confirm | 5 | **Planned** |
| Training and awareness | Learning paths and quizzes per role, built from ATLAS case studies | 6 | **Planned** |
| Assistant (Ask-AEGIS) | Optional question-answering on the customer's own connected AI model, citing ATLAS IDs. Hidden when no model is connected | 6 | **Designed** in outline ([ADR 0012](adr/0012-llm-provider-abstraction.md)) |
| Integrations | Jira and ServiceNow tickets, Slack and Teams alerts, SIEM export, SCIM user provisioning | 7 | **Planned** |
| Production and self-hosted packaging | Hardened containers, backups, monitoring, install bundle for the self-hosted edition | 8 | **Planned** |

## How the modules connect

```mermaid
flowchart LR
    atlas["ATLAS data<br/>(pinned release)"]
    rules["Signed rule set<br/>and vocabulary"]
    discover["Discovery and<br/>config scanners"]
    inv["Inventory<br/>assets, facts, links"]
    engine["Rules engine"]
    profile["Threat profile<br/>findings per asset"]
    controls["Controls, evidence,<br/>risk acceptance"]
    validation["Validation<br/>red-team imports"]
    heat["Heatmap, trends,<br/>reports"]
    cross["Framework<br/>crosswalks"]
    intel["Threat intelligence<br/>feed"]
    det["Detection<br/>guidance"]
    train["Training"]
    mcp["MCP server"]
    asst["Assistant<br/>(optional LLM)"]
    integ["Integrations<br/>tickets, alerts, SIEM"]

    discover -->|"proposed assets,<br/>confirmed by a person"| inv
    inv --> engine
    rules --> engine
    atlas --> engine
    engine --> profile
    profile -->|"ATLAS mitigations<br/>for each technique"| controls
    validation -->|"verified or failed"| controls
    controls --> heat
    profile --> heat
    atlas --> cross --> heat
    intel -->|"matched by technique<br/>and asset facts"| profile
    atlas --> det
    profile --> train
    profile --> mcp
    inv --> mcp
    atlas --> asst
    controls --> integ
    intel --> integ
```

In words: facts about assets go into the inventory (typed in, scanned or discovered). The engine combines them with the rule set and ATLAS to produce a threat profile. Each technique in the profile brings ATLAS's recommended mitigations, which become controls. Controls, proved or disproved by validation results, drive the heatmap and reports. Crosswalks translate the same picture into other frameworks. The intelligence feed links new incidents to techniques and so to the assets they affect. The MCP server and the assistant are two more ways to read the same data.

## The two editions

Both editions are the same program; one setting, `AEGIS_EDITION`, chooses which ([ADR 0003](adr/0003-two-editions-one-codebase.md)).

| | Hosted (SaaS) | Self-hosted |
|---|---|---|
| Who runs it | AEGIS operators | The customer, inside their own network |
| Organisations (tenants) | Many share one installation, kept apart by the database | Exactly one |
| Sign-in | AEGIS's identity provider, which can connect each customer's own single sign-on | The customer's own identity provider |
| Outbound connections (feeds, discovery, integrations, AI model) | Available, enabled per tenant. Private network addresses are refused | All off until an admin turns each one on, so an air-gapped install makes no outbound calls |
| ATLAS and rule updates | Arrive with an AEGIS release | Arrive with an AEGIS release or an offline upgrade bundle |

## Glossary

- **ADR (architecture decision record)**: a short note recording one design decision, why it was made, and what it costs. See [adr/](adr/README.md).
- **API**: application programming interface, the way programs (the web app, scripts) talk to the AEGIS server.
- **API token**: a long random secret that lets a script or AI client call AEGIS without a browser. Shown once, expires, limited by *scopes*.
- **Asset**: something a customer registers: an agent, application, model, dataset, tool, MCP server or knowledge base.
- **Assessment**: one run of the rules engine over an asset, producing findings. Stored with exactly what went in, so it can be reproduced later.
- **ATLAS**: MITRE's public knowledge base of attacks on AI systems. Contains *tactics* (the attacker's goal, such as Initial Access), *techniques* (how, such as LLM Prompt Injection, `AML.T0051`), *sub-techniques* (a narrower variant, such as `AML.T0051.001`), *mitigations* (defences, `AML.M…`) and *case studies* (real incidents and exercises, `AML.CS…`).
- **Attribute**: one fact about an asset from a fixed list, such as "reads untrusted input: yes". Rules test attributes.
- **Audit log**: a permanent record of who changed what and when. The database refuses to edit or delete entries.
- **Control**: an ATLAS mitigation tracked for a specific asset, with status, owner, due date and evidence.
- **Crate**: a Rust package. AEGIS's server code is split into crates, each with one job.
- **Crosswalk**: a table linking ATLAS techniques to entries in another framework, each row with a source and a confidence.
- **CSRF (cross-site request forgery)**: an attack where another website makes your browser send a request to AEGIS. Blocked with a per-session token.
- **CTI (cyber threat intelligence)**: information about new threats, such as incident reports and vulnerability advisories.
- **Deterministic**: always giving the same output for the same input.
- **Edition**: hosted (many customers) or self-hosted (one customer). Same program.
- **Finding**: one result of an assessment: "technique X applies to asset Y because rule R matched these facts". Status is either *applies* or *undetermined*.
- **Fingerprint (hash)**: a short code computed from a file's exact content (here SHA-256). Any change to the content changes the fingerprint.
- **Gate**: the security and quality check at the end of each phase. A phase is not closed until its gate passes.
- **Identity provider (IdP)**: the outside service that proves who a person is (Keycloak, Microsoft Entra ID, Google, Okta). AEGIS never stores passwords.
- **LLM (large language model)**: an AI model that generates text. Optional in AEGIS.
- **MCP (Model Context Protocol)**: the protocol AI assistants use to call outside tools. AEGIS offers an MCP server.
- **Mitigation**: a defence listed in ATLAS. ATLAS links each mitigation to the techniques it helps against.
- **OIDC (OpenID Connect)**: the standard sign-in protocol AEGIS uses with the identity provider.
- **Pure**: code that only computes and never touches the network, database, files or clock. The rules engine is pure.
- **RLS (row-level security)**: a PostgreSQL feature where the database itself hides rows belonging to other tenants.
- **Rule**: a short, readable statement such as "if an agent reads untrusted content and can run commands, technique X applies". The *rule set* is the whole collection, versioned and signed off by the product owner.
- **Scope**: one permission an API token may hold, such as `assets:read`.
- **Sign-off**: the product owner's recorded approval of a specific rule-set version, identified by its fingerprint.
- **SSRF (server-side request forgery)**: an attack where someone tricks the server into calling an internal address. Blocked by checking every outbound address.
- **STRIDE**: a checklist of threat types: Spoofing, Tampering, Repudiation, Information disclosure, Denial of service, Elevation of privilege.
- **Tenant**: one customer organisation.
- **Trust boundary**: a line where data passes from a less trusted place to a more trusted one, so it must be checked.
- **Undetermined**: a finding the engine could not decide because a fact is missing. It is a question to answer, not an alarm. See [rules and sign-off](methodology/rules-and-signoff.md).
- **Vocabulary**: the single list of asset types, link types and attributes that rules, forms, scanners and the API all share.
- **Work package (WP)**: one numbered piece of work in the plan, such as WP 0.4.
