# Threat model of AEGIS itself

This is a first threat model of AEGIS as a product: what an attacker might want from it, where they could get in, and what the design does about it. It covers AEGIS's own security, not the threats AEGIS maps for its customers.

> **Every mitigation on this page is designed, not yet built.** Nothing here has been implemented or tested. Each mitigation points to the decision record ([ADR](../adr/README.md)) that requires it. The Security and QA gate at the end of each phase tests the mitigations for that phase's new boundaries ([ADR 0015](../adr/0015-testing-and-quality-gates.md)) and this document is updated then.

Method: STRIDE per trust boundary. STRIDE is a checklist of six threat types:

| Letter | Threat | Question it asks |
|---|---|---|
| S | Spoofing | Can someone pretend to be another person or system? |
| T | Tampering | Can someone change data or code they should not? |
| R | Repudiation | Can someone do something and later deny it? |
| I | Information disclosure | Can someone read data they should not? |
| D | Denial of service | Can someone stop AEGIS working? |
| E | Elevation of privilege | Can someone gain rights they were not given? |

## 1. What is worth protecting

| Asset | Why it matters | Worst case |
|---|---|---|
| Each tenant's inventory, findings, controls and gaps | A list of a customer's AI systems and their unmitigated weaknesses is an attacker's target list | Another tenant or an outsider reads it |
| Evidence files | May contain configuration, screenshots, internal documents | Leak or malicious file served to users |
| The signed rule set, vocabulary and ID-change map | They decide every finding for every customer | Silent change makes AEGIS under-report risk everywhere |
| The pinned ATLAS release | Source of techniques and mitigations | Altered content, or hostile text inside it executed or rendered |
| Audit log | Customers' and auditors' evidence of who did what | Entries altered or missing |
| Secrets: tenant LLM keys, integration and discovery credentials, session cookies, API tokens, OIDC client secret, encryption master key | Each opens a door to AEGIS or to the customer's own systems | Theft gives access to customer clouds, models or ticketing |
| Personal data: names, emails, IP addresses, user agents in the audit log | GDPR obligations | Unlawful disclosure |
| Availability of the service and the tenant's LLM budget | Customers rely on alerts and reports | Outage, or a tenant's paid model usage burned |

## 2. Trust boundaries

The boundaries are defined in [architecture/overview.md, section 3](../architecture/overview.md#3-trust-boundaries):

| ID | Boundary |
|---|---|
| B1 | Browser to `aegis-api` |
| B2 | Scripts and AI clients to `aegis-api` and `aegis-mcp` |
| B3 | Uploaded files and scanned configurations into the system |
| B4 | Application to PostgreSQL and object storage |
| B5 | Identity provider |
| B6 | Tenant's LLM |
| B7 | Feeds, cloud APIs and team tools |
| B8 | Build-time content: ATLAS release, rules, vocabulary |
| T | Between tenants (hosted edition), inside zones 2 and 3 |
| E | Around the rules engine, inside zone 2 |

## 3. Threats per boundary

### B1: browser to API

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| S | Stolen session cookie used from elsewhere | Cookie is `HttpOnly` (scripts cannot read it), `Secure`, `__Host-` prefixed; 30-minute idle and 12-hour absolute expiry; only a hash is stored server-side | 0005 |
| T | Another website makes the user's browser change data (CSRF) | `X-CSRF-Token` per session plus `Origin` check on every state-changing request; `SameSite=Lax` | 0005 |
| T, I | Stored cross-site scripting through asset names, descriptions or comments | All text rendered as text; no `dangerouslySetInnerHTML` (lint rule); strict Content Security Policy with no inline scripts | 0011 |
| R | User denies making a change | Audit entry written in the same transaction as every change, with user, request ID, IP | 0013 |
| I | Error messages reveal internals | Errors return a stable code and request ID only; details go to the log | 0010, 0013 |
| D | Oversized requests | 1 MiB default body limit, enforced before parsing; rate limits | 0010, 0011 |
| E | User calls an endpoint their role does not allow | Every route declares one permission; role read from the database on every request; authorisation matrix test | 0005, 0015 |

### B2: scripts and AI clients to API and MCP server

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| S | Leaked API token used by an attacker | Tokens expire (max 365 days), are revocable, stored only as a hash, carry a recognisable prefix so secret scanners catch leaks, and die when the owner leaves | 0005 |
| E | Token does more than intended | Effective rights = token scopes ∩ owner's current role; tokens can never do admin actions or create tokens; write scopes never preselected, so MCP `register_asset` is off by default | 0005 |
| T | Malformed or oversized tool arguments | Schema validation and our own bounds before use; size caps | 0011 rule 7 |
| T | Stored data rewrites MCP tool descriptions (tool poisoning) | Tool descriptions are static text compiled into the server, never built from data | 0011 rule 7 |
| I | Tool output carries another tenant's data | Tenant taken from the token; every query runs inside a tenant transaction under row-level security; output size-capped; cross-tenant test through MCP | 0004, 0011, 0015 |
| R | Automated action cannot be traced | Audit records actor type `api_token` and the token ID | 0013 |
| D | Request floods | Per-process rate limits (approximate across replicas; revisited in WP 8.1) | 0014 |

### B3: uploaded files and scanned configurations

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| T | Parser crash or hang on crafted file; YAML "billion laughs" | Size and type checks before parsing; parsers are pure (no file or network access) and fuzzed; YAML library with alias and depth limits | 0011 rules 1, 2, 9 |
| T, E | Path traversal through file names or archive entries | Random storage keys; original name kept as metadata only; parsers never follow paths found in input | 0011 rule 3 |
| I | Malicious file served back to another user | Downloads use `Content-Disposition: attachment` and the stored, checked content type | 0011 rule 4 |
| T | Scanner output writes false facts into the inventory | Scanners return proposed assets and findings; callers store them; discovered assets go to a review queue | 0002, 0009 |

Upload limits per type are set in phases 2 and 5.

### B4: application to database and object storage

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| E | Application connects with too many rights | Running programs use role `aegis_app`: not table owner, cannot bypass row-level security, no schema changes. Only `aegis-cli` uses the owner role | 0004 |
| T | SQL injection | Bind parameters only; no SQL built from input; dynamic sorting from a fixed column list | 0011 rule 3 |
| T, R | Audit entries edited or deleted | `aegis_app` has insert and read only; trigger blocks update and delete. A database administrator could still alter it; hash chaining is deferred, SIEM copy in phase 7 | 0013 |
| I | Database or storage reachable from the internet | Data stores on a private network only | Overview, B4 |
| I | Evidence read from storage directly | Evidence encrypted at rest | Plan §8, 0001 |
| I | Secrets readable from a database dump | LLM and integration keys encrypted (AES-256-GCM, key ID for rotation); master key from environment or secret manager | 0012 |

### B5: identity provider

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| S | Forged or replayed sign-in response | Authorisation code flow with PKCE, state and nonce; ID token signature, issuer, audience, expiry and issued-at checked | 0005 |
| S | Attacker with an unverified email claims an invitation | Invitation bound only when `email_verified` is true | 0005 |
| I | IdP tokens leaked from the browser | Browser never sees IdP tokens; AEGIS discards them after sign-in | 0005 |
| R | Failed sign-ins invisible | `auth.login_denied` audited in its own transaction | 0013 |

### B6: tenant's LLM

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| E, I | Tenant points the LLM base URL at an internal address (SSRF), for example cloud metadata | All calls through `aegis-net`: resolve then check every address, connect to the checked address, no automatic redirects; private addresses refused in hosted edition; metadata addresses always refused | 0011 rule 6, 0003 |
| I | LLM key returned or logged | Encrypted at rest; API returns only "set" or "not set"; keys, prompts and replies never logged | 0012, 0013 |
| I | Tenant data sent to a third-party model without consent | Tenant asset data excluded from the assistant unless the admin enables it (off by default) | 0012 |
| T | Model output treated as fact | Output is untrusted text: rendered safely, never executed, never applied without a person accepting it | 0006, 0011 rule 5 |
| D | Slow or huge responses | Timeouts, response size caps, maximum output tokens, daily token budget | 0011, 0012 |

AI-specific threats at this boundary are in section 4.

### B7: feeds, cloud APIs and team tools

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| E, I | SSRF through feed, integration or webhook URLs | Same `aegis-net` guard as B6; per-feature destination allow-lists | 0011 rule 6 |
| S | Forged inbound webhook (for example a fake "ticket closed") | Inbound webhooks signature-checked | Overview, B7 (details WP 7.1) |
| T | Hostile feed items (scripts, oversized, prompt injection) | Size caps; rendered as text; labelled as data before any LLM call; hostile-feed tests at the phase 4 gate | 0011, 0015 |
| T | Discovery adds fake assets | Discovered assets go to a queue a person confirms or ignores | 0002, overview |
| E | Discovery credentials with broad rights | Read-only, least-privilege credentials, encrypted; permission review at the phase 5 gate | Plan WP 5.4b, 0015 |
| I | One tenant's alert delivered to another's channel | Integrations receive exactly one tenant's settings per call; no-cross-tenant-delivery test | 0002, 0015 |

### B8: build-time content

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| T | ATLAS file altered in the repository or in transit | SHA-256 fingerprint checked before parsing; mismatch is an error; strict 6.1.x format with unknown fields rejected | 0007 |
| T | Rule set changed without approval | Bundle fingerprint must match a product-owner sign-off; CI blocks the merge and production refuses to start otherwise | 0008 |
| T | Upstream renames IDs and rules silently point at nothing | ATLAS never downloaded at run time; each release reviewed; ID-change map with sources; validation names successors | 0007 |
| T | Compromised third-party library | `cargo-deny`, `cargo-audit`, `npm audit` block merges; exact versions; lockfiles committed; SBOM | 0015, phase 0 handoff |
| R | Unclear who approved a rule version | `rules/signoff.yaml` append-only, linked to a review sheet; copied into the `signoffs` table | 0008 |

### T: between tenants

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| I, T | A forgotten filter in code exposes or changes another tenant's rows | Row-level security in the database; no tenant set means nothing is visible; tenant setting lasts only one transaction | 0004 |
| I | Existence of another tenant's record revealed | Answered with 404, never 403 | 0004 |
| E | A background job crosses tenants | One job, one tenant, one transaction; global jobs write only global tables and fan out one job per tenant; job enqueue takes the tenant from the current setting | 0004, 0014 |
| E | A pre-sign-in lookup function leaks data | Short, reviewed list of `SECURITY DEFINER` functions returning the minimum; adding one needs an ADR update and Security and QA review | 0004 |
| — | All of the above | Cross-tenant test suite in CI; RLS coverage test after every migration | 0004, 0015 |

### E: around the rules engine

| STRIDE | Threat | Designed mitigation | ADR |
|---|---|---|---|
| T | Run-time data changes how a mapping is decided | Engine is pure: no network, database, clock, randomness or LLM; enforced by dependency checks and lint rules in CI | 0002, 0006 |
| D | Crafted asset graph makes evaluation explode | Validation caps nesting depth (8) and condition count (64); graph limited to two links away | 0006 |
| T | One rule hides another rule's finding | Monotonic rules: no overrides, no priorities | 0006 |

## 4. AI-specific threats to AEGIS

AEGIS handles a lot of text written by others, and some of it is written to attack AI systems. ATLAS itself quotes real attack payloads in its case studies. These threats are described below with the ATLAS tactic (the attacker's goal) and, where it fits, a technique. Names are quoted from the pinned release 2026.10. Linking AEGIS's own threats to these techniques is our judgement and should be reviewed by the Curator.

| # | Threat to AEGIS | ATLAS tactic and technique | Designed mitigation | ADR |
|---|---|---|---|---|
| A1 | **Indirect prompt injection through ingested feeds.** A feed item contains hidden instructions. When the assistant or the tag-suggestion feature passes it to the tenant's LLM, the model follows them | Execution (`AML.TA0005`); LLM Prompt Injection: Indirect (`AML.T0051.001`) | Feed text placed in a delimited, labelled data section; suggestions never applied without an analyst; assistant has no write operations | 0011 rule 5, 0012 |
| A2 | **ATLAS text reaching the assistant.** Retrieval over ATLAS pulls in case-study procedures that quote prompt-injection strings | Execution; `AML.T0051.001` | Same as A1: ATLAS text treated as untrusted data in prompts | 0011 |
| A3 | **Exfiltration through rendered output.** A model reply, feed item or ATLAS description contains a Markdown image or HTML tag whose URL carries data out when the browser loads it. `AML.T0077` in the pinned release contains exactly such a tag | Exfiltration (`AML.TA0010`); LLM Response Rendering (`AML.T0077`) | Markdown rendered with HTML disabled; images not loaded; strict CSP with `img-src 'self' data:`; test that the `AML.T0077` page loads no image | 0011 rule 4, 0015 |
| A4 | **Extracting the assistant's instructions or another tenant's data.** A user asks the assistant to reveal its system prompt or other customers' data | Collection (`AML.TA0009`); Data from AI Services: System Instructions (`AML.T0085.003`) | Assistant runs inside the caller's tenant transaction with the caller's permissions; prompt-extraction and data-leak tests at the phase 6 gate | 0011 rule 5, 0015 |
| A5 | **AI client misled into misusing its AEGIS token.** A customer's AI assistant, connected to AEGIS by MCP, is itself prompt-injected and calls AEGIS tools on the attacker's behalf | Execution; AI Agent Tool Invocation (`AML.T0053`) | Read-only preset; write scopes never preselected; token limited by owner's role; audit by token ID | 0005 |
| A6 | **AEGIS passes hostile ATLAS text to the customer's AI client.** MCP tools such as `search_atlas` return ATLAS descriptions, which quote prompt-injection payloads, straight into the client's model context | Execution; `AML.T0051.001` (against the customer's client) | **Gap: no ADR covers this yet.** ADR 0011 rule 7 caps size and tenant scope but does not label ATLAS text in tool output as data. Raised for WP 3.1 | — |
| A7 | **Burning the tenant's LLM budget** through repeated or very long assistant requests | Impact (`AML.TA0011`); Cost Harvesting (`AML.T0034`) | Daily token budget, maximum output tokens, timeouts, rate limits | 0012, 0014 |
| A8 | **Poisoning the mapping.** An attacker tries to change what AEGIS reports by influencing the data it learns from | Persistence (`AML.TA0006`) and Initial Access (`AML.TA0004`); Supply Chain Compromise (`AML.T0010`) for the content route | Mapping uses no model and learns nothing at run time; rules and ATLAS change only through review and signed fingerprint; feed tags from an LLM need analyst acceptance | 0006, 0007, 0008 |
| A9 | **Malicious LLM endpoint.** A tenant's configured model returns hostile output to probe AEGIS | Execution | Output is untrusted text: size-capped, rendered safely, never executed or used as a URL or ID without validation | 0011 rule 5 |

## 5. Known gaps and accepted risks

| Item | Status |
|---|---|
| A6: ATLAS text returned through MCP into customers' AI clients is not labelled as untrusted | Not covered by an ADR. Proposed for WP 3.1 |
| Audit log not tamper-evident against a database administrator | Accepted for now (ADR 0013); hash chain or SIEM copy later |
| `aegis_owner` database administrators can read all tenants | Accepted; must be stated in the data processing agreement (ADR 0004) |
| Rate limits are per process, approximate across replicas | Accepted; revisited in WP 8.1 (ADR 0014) |
| Prompt-injection defences reduce but do not remove risk | Accepted; models never decide mappings or change records (ADR 0006, 0011) |
| Vendor SDK exception for cloud discovery and Bedrock bypasses `aegis-net` for fixed vendor hosts | Reviewed case by case in phases 5 and 6 (ADR 0002) |

Not yet covered by this model: deployment and hosting threats (WP 8.1), integrations and SCIM details (WP 7.1), and an OWASP ASVS checklist (planned under `docs/security/`).
