# ADR 0011: Untrusted input policy

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Applies to every phase. Each phase's Architect adds the concrete limits for its new inputs; the Security and QA gate tests them.
Amended by [ADR 0020](0020-same-origin-and-security-headers.md) (the CSP string in rule 4) and [ADR 0021](0021-identity-provider-calls-through-aegis-net.md) (the identity provider as an operator-set destination in rule 6).

## Context

AEGIS reads a lot of text it did not write: what users type, uploaded files, threat feeds, scanner input, MCP tool calls, replies from cloud APIs and from LLMs. Some of it is written by attackers on purpose. Even the pinned ATLAS release contains real attack payloads, because case studies quote them: technique `AML.T0077` contains an `<img src="...?secrets=...">` tag designed to leak data when rendered, and case-study procedures quote prompt-injection strings meant to hijack AI assistants. An AI security product that executed or rendered those would be an embarrassing failure.

## Decision

In plain words: everything that comes from outside the program is treated as possibly hostile, including ATLAS itself. It is size-checked, parsed into strict types, never executed, never used to build commands or database queries, shown on screen only as safe text, and handed to an LLM only as clearly labelled data. Outbound web calls go only to checked addresses.

Technical detail:

**Sources covered**

| Source | Examples | Arrives in |
|---|---|---|
| People | form fields, asset names and descriptions, comments | `aegis-api` |
| API and MCP clients | JSON bodies, MCP tool arguments | `aegis-api`, `aegis-mcp` |
| Uploads | evidence files, scan reports, config files | `aegis-api`, `aegis-cli` |
| Scanner input | MCP client configs, agent framework manifests, red-team reports | `aegis-scan` |
| Feeds | CTI items, advisories, RSS | `aegis-worker` |
| Cloud and SaaS replies | discovery results, Jira or ServiceNow webhooks, SCIM requests | `aegis-discover`, `aegis-integrations`, `aegis-api` |
| Identity provider claims | name, email | `aegis-api` |
| LLM output | assistant answers, tag suggestions | `aegis-llm` callers |
| ATLAS data | descriptions, case-study procedures | `aegis-data` |

**Rule 1: limit before parsing.** Every input has a byte limit enforced before it is parsed: JSON request bodies 1 MiB by default; uploads per type (set in phase 2 and 5, never above 25 MiB without an ADR update); feed items and API replies capped by `aegis-net`. Text fields have maximum lengths in the API schema.

**Rule 2: parse into strict types.** Formats we own use `#[serde(deny_unknown_fields)]`. Formats we do not own (feeds, third-party reports) are parsed into the fields we need and the rest ignored. Recursion depth is bounded (`serde_json`'s default limit stays on). YAML from untrusted sources must be parsed with a library that limits alias expansion ("billion laughs" attacks) and nesting depth.

**YAML library.** `serde_yaml` is archived and must not be used. `serde_yml` has had soundness concerns and must not be used. The candidates are `serde-saphyr` (pure Rust, has parsing budgets) and `serde_norway` (maintained fork of `serde_yaml`). The WP 0.4 builder confirms which one is maintained, passes `cargo-deny`, and parses the 1.1 MB ATLAS file correctly, and records the choice in the phase 0 report. The same library is used for rules and for untrusted YAML, with budgets set for the latter.

**Rule 3: never execute, never interpolate.**
- No untrusted value is ever executed, evaluated, deserialised into code, used as a file path, or used as a shell argument. Server crates do not start external processes at all.
- SQL uses `sqlx` bind parameters only. Building SQL text from input is forbidden; dynamic sorting picks from a fixed list of column names.
- Uploaded files are stored under random object keys. The original file name is kept as metadata only.

**Rule 4: render as text.**
- The web app never uses `dangerouslySetInnerHTML` (a lint rule enforces it).
- Markdown from ATLAS, feeds and LLMs is rendered with raw HTML disabled (for example `react-markdown` without `rehype-raw`). Embedded HTML appears as visible text.
- Images inside such Markdown are not loaded. Links are allowed only for `https:` and `http:`, open with `rel="noopener noreferrer"`, and show the destination. ATLAS's internal links (`/techniques/AML.T0051`) are rewritten to in-app routes.
- A strict Content Security Policy is sent with the web app: `default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'`, plus `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`. The frontend builder confirms that the chosen UI libraries work without inline styles; if not, the exception is recorded here.
- Downloads of uploaded files use `Content-Disposition: attachment` and the stored, checked content type.
- The data layer stores text verbatim. Escaping and sanitising happen at the point of rendering, not before storage, so nothing is lost and nothing is escaped twice.

**Rule 5: LLM boundary.**
- Text sent to an LLM is placed in a clearly delimited data section of the prompt, labelled with its source, and the instructions say that the data section contains no instructions. This reduces, but does not remove, prompt injection risk.
- LLM output is untrusted text: rendered under Rule 4, never executed, never used as a URL or ID without validation, never applied automatically. Suggested technique tags are shown to an analyst who must accept them; accepted tags record the analyst, not the model.
- The assistant cannot call write operations and cannot read another tenant's data, because it runs inside the caller's `TenantTx` with the caller's permissions.

**Rule 6: outbound calls through `aegis-net` only.**
- Only `https` is allowed, except `http` for addresses the self-hosted admin explicitly allows.
- The host name is resolved first, every resolved address is checked, and the connection is made to the checked address (so a second DNS answer cannot redirect it).
- Always refused: loopback, link-local (including `169.254.169.254` and `fd00:ec2::254` metadata endpoints), unspecified, multicast, broadcast, documentation ranges, and IPv4-mapped forms of these. Refused in `saas`, allowed in `self_hosted` only with `AEGIS_OUTBOUND_ALLOW_PRIVATE=true`: private ranges (`10/8`, `172.16/12`, `192.168/16`, `fc00::/7`) and carrier-grade NAT (`100.64/10`).
- Redirects are not followed automatically. A caller that needs them re-checks each hop, at most three.
- Every call has a connect timeout, a total timeout and a response size cap.
- Destinations come from tenant configuration or fixed vendor hosts; each feature can also restrict its destinations to an allow-list (for example a feed connector only to its configured feed host).

**Rule 7: MCP specifics.** Tool arguments are validated against their schemas and our own bounds before use. Tool descriptions are static text compiled into the server and never built from data, so stored content cannot rewrite them. Tool output contains only the caller's tenant's data and is size-capped.

**Rule 8: logs.** Untrusted text is never logged in full: values are truncated (200 characters) and control characters escaped, so a crafted value cannot forge log lines. Secrets are never logged (ADR 0013).

**Rule 9: fuzz the parsers.** Every parser of untrusted input has a fuzz target: rule files (phase 1), uploads and scanner inputs (phase 2 and 5), feed items (phase 4), red-team report importers (phase 5).

## Consequences

Good:
- One policy for every input means the Security and QA gate checks the same list each phase.
- Storing verbatim and escaping at render time keeps evidence intact for audit.
- The ATLAS payloads become free test cases: if the technique page for `AML.T0077` triggers a network request for an image, rendering is broken.

Bad:
- No rich HTML in rendered content: tables or images that MITRE or feed authors include appear as text or are dropped.
- The strict Content Security Policy can conflict with some UI libraries' inline styles and needs checking.
- DNS-pinned outbound connections take more code than a plain HTTP call, which is why it lives in one crate.

## Alternatives considered

- **Sanitise HTML on input and store the cleaned version**: loses original evidence and depends on the sanitiser being right forever.
- **An HTML sanitiser allowing "safe" tags**: more faithful rendering, but more attack surface. Not needed for the content we show.
- **Trust ATLAS because MITRE publishes it**: the data quotes attack payloads by design; trusting it would be wrong.
- **Let the LLM apply tag suggestions above a confidence threshold**: faster triage, but makes the feed's matching depend on model behaviour, against ADR 0006's spirit.
