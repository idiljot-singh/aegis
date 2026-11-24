# Architecture decision records

An architecture decision record (ADR) is a short note that explains one important design choice: what was decided, why, what it costs, and what else was considered. Builders follow these records. If a record turns out wrong, a new record replaces it; old records are never edited silently.

Every record has the same five parts: Status, Context, Decision, Consequences (good and bad), Alternatives considered. Each Decision starts with a plain-language summary, then the technical detail.

| No. | Decision | Status |
|---|---|---|
| [0001](0001-language-and-stack.md) | Language and stack | Accepted |
| [0002](0002-workspace-and-crate-boundaries.md) | Code split into crates, and which crates may touch the outside world | Accepted |
| [0003](0003-two-editions-one-codebase.md) | Hosted and self-hosted editions from one build | Accepted |
| [0004](0004-tenancy-and-row-level-security.md) | Keeping customers' data apart (tenancy) | Accepted |
| [0005](0005-authentication-and-authorisation.md) | Sign-in, sessions, API tokens and roles | Accepted |
| [0006](0006-rules-only-mapping.md) | Mapping assets to ATLAS with rules only | Accepted |
| [0007](0007-atlas-releases-and-id-changes.md) | Handling ATLAS releases and changed IDs | Accepted |
| [0008](0008-rule-format-and-versioning.md) | Rule file format, validation, versions and sign-off | Accepted |
| [0009](0009-asset-model-and-vocabulary.md) | Asset types and the attribute vocabulary | Accepted |
| [0010](0010-api-contract.md) | API contract generated from the Rust code | Accepted |
| [0011](0011-untrusted-input.md) | Untrusted input policy | Accepted |
| [0012](0012-llm-provider-abstraction.md) | Connecting any LLM, and working without one | Accepted |
| [0013](0013-errors-logging-audit.md) | Errors, logs and the audit log | Accepted |
| [0014](0014-postgres-as-the-only-state-store.md) | PostgreSQL as the only database, queue and session store | Accepted |
| [0015](0015-testing-and-quality-gates.md) | Testing strategy and phase gates | Accepted |
| [0016](0016-pipeline-and-platform-asset-types.md) | Two more asset types: pipeline and ML platform (amends 0009) | Accepted |
| [0017](0017-risk-scoring-model.md) | Risk scoring model | Accepted |
| [0018](0018-user-records-roles-and-invitations.md) | Where a user's role is stored, and how people join a tenant (amends 0004, 0005) | Accepted |
| [0019](0019-rule-evaluation-clarifications.md) | Rule evaluation clarifications (amends 0008) | Accepted |
| [0020](0020-same-origin-and-security-headers.md) | Same origin for web app and API, and the exact security headers (amends 0011) | Accepted |
| [0021](0021-identity-provider-calls-through-aegis-net.md) | Calls to the identity provider go through `aegis-net` (amends 0011) | Accepted |
| [0022](0022-technique-family-counted-once.md) | A technique family counts once in an asset score (amends 0017) | Accepted |
| [0023](0023-controls-lifecycle.md) | Controls lifecycle: states, evidence to implement, second person to verify | Accepted |
| [0024](0024-evidence-in-postgres-encrypted.md) | Evidence files encrypted in PostgreSQL, not S3 | Accepted |
| [0025](0025-risk-acceptance-per-technique.md) | Risk acceptance per asset and technique, separate approver, expiry on read | Accepted |
| [0026](0026-decision-summary-and-fix-first-ranking.md) | Go/no-go summary and fix-first ranking (decision 19) | Accepted |
| [0027](0027-fact-age-and-clearing-facts.md) | Fact age, re-confirmation and clearing facts (decision 18) | Accepted |
| [0028](0028-crosswalk-format-and-signoff.md) | Crosswalk file format and per-framework sign-off | Accepted |
| [0029](0029-reports-and-exports.md) | One report model: PDF, CSV, Navigator layer | Accepted |
| [0030](0030-config-import-before-live-discovery.md) | Offline config import as phase 2b; live discovery stays in phase 5 (decision 20) | Accepted |
| [0031](0031-import-review-queue.md) | Imports go through a review queue, never store secret values, never remove capabilities | Proposed |
| [0032](0032-agent-platform-coverage.md) | Agent platforms: file import for many (incl. Copilot Studio), live connectors only where pilots ask | Proposed |

Status meanings: Proposed (builders follow it, the orchestrator may still reject it), Accepted, Superseded by NNNN.

## Glossary

- **ATLAS**: MITRE's public knowledge base of attacks on AI systems. It lists *tactics* (the attacker's goal, such as Initial Access), *techniques* (how they do it, such as LLM Prompt Injection, ID `AML.T0051`), *sub-techniques* (a narrower variant, ID like `AML.T0051.001`), *mitigations* (defences, ID like `AML.M0000`) and *case studies* (real incidents and exercises, ID like `AML.CS0000`).
- **Asset**: something a customer registers in AEGIS: an AI agent, model, dataset, tool, MCP server, knowledge base or application.
- **Attribute**: a fact about an asset from a fixed list, such as "reads untrusted input: yes". Rules test attributes.
- **Rule**: a small, readable statement such as "if an agent reads untrusted input and can run shell commands, then technique X applies". The *rule set* is the whole collection, versioned and signed off by the product owner.
- **Finding**: one result of an assessment: "technique X applies to asset Y because rule R matched these attribute values".
- **Tenant**: one customer organisation. In the hosted edition many tenants share one installation; in the self-hosted edition there is exactly one.
- **Crate**: a Rust package. The project is a *workspace*: one repository holding several crates that are built together.
- **I/O**: input and output with the outside world: network, database, files, clock, environment variables. A *pure* crate does none of these, so the same input always gives the same output.
- **RLS (row-level security)**: a PostgreSQL feature where the database itself hides rows that belong to other tenants.
- **OIDC (OpenID Connect)** and **IdP (identity provider)**: the standard way to let an outside login service (Keycloak, Microsoft Entra ID, Google, Okta) prove who a user is. AEGIS never stores passwords.
- **API token**: a long random secret that lets a script or AI client call AEGIS without a browser. *Scopes* limit what a token may do.
- **MCP (Model Context Protocol)**: the protocol AI assistants such as Claude Code use to call outside tools. AEGIS offers an MCP server.
- **LLM**: large language model. AEGIS can use one for its assistant, but never for mapping.
- **OpenAPI**: a machine-readable description of every API endpoint, used to generate the front end's client code.
- **SSRF (server-side request forgery)**: an attack where a user tricks the server into calling an internal address. Blocked by checking every outbound address.
- **CSRF (cross-site request forgery)**: an attack where another website makes the user's browser send a request to AEGIS. Blocked with a per-session token.
- **CI (continuous integration)**: the automatic checks GitHub runs on every change. A change cannot merge unless they pass.
- **Golden test**: a test that compares output against a saved, reviewed "expected" file.
- **Fuzzing**: feeding a parser huge numbers of random inputs to find crashes.
- **SBOM**: software bill of materials, a list of every third-party component shipped.
