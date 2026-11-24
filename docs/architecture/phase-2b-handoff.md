# Phase 2b handoff: config import

Instructions for everyone after WP 2b.1: the Curator (WP 2b.2, capability catalogue), backend builder A (`aegis-scan`, `aegis-cli`), builder B (`aegis-db`, migration), builder C (`aegis-api`) and frontend builder F1 (WP 2b.4).

Goal (plan): facts come from files the customer already has. Offline only: no network calls, no stored credentials. Exit: importing an MCP client config and a `tools/list` output yields reviewed facts that change the asset's profile, each showing its source file (Part Z).

Read first: the [phase 1](phase-1-handoff.md) and [phase 2](phase-2-handoff.md) handoffs (this one lists only what changes), [ADR 0011](../adr/0011-untrusted-input.md), [0027](../adr/0027-fact-age-and-clearing-facts.md), [0028](../adr/0028-crosswalk-format-and-signoff.md), [0030](../adr/0030-config-import-before-live-discovery.md) and the new [0031](../adr/0031-import-review-queue.md) (review queue, no secret values, sets only grow).

## Ground rules

Same as phase 2: confirm library versions, work only in your files, this document is the contract, stop and report if it is wrong, no LLM anywhere. One addition: **no file content in logs**, ever, at any level. Log the run id, kind, size and SHA-256 only.

| Owner | Files |
|---|---|
| Curator | `catalogues/capability-map.yaml`, `docs/methodology/review-sheets/catalogue-*.md` |
| Builder A | `crates/aegis-scan/**` (new crate), `crates/aegis-cli/**` (fuzz targets in `crates/aegis-scan/fuzz/`, same layout as `crates/aegis-engine/fuzz/`) |
| Builder B | `crates/aegis-db/**`, `migrations/0013_imports.sql` |
| Builder C | `crates/aegis-api/**`, `docs/api/openapi.json` |
| F1 | `web/**` |
| Orchestrator only | `catalogues/signoff.yaml`, root `Cargo.toml`, `STATUS.md`, `docs/PLAN.md`, `.github/**` |

No new dependencies expected: `serde_json`, `sha2` and axum multipart are already in the workspace. Anything else needs a line in your report.

## Part I: What each file kind can set

Three kinds in phase 2b. Cloud CLI listings (named in ADR 0030) are left to phase 5: the exit test does not need them, and each cloud needs its own catalogue.

Detection (`kind=auto`, the default) looks at the top-level JSON shape, in this order; anything else is refused with `unsupported_file`.

| Kind | Recognised by | Formats covered |
|---|---|---|
| `mcp_config` | object with `mcpServers` (object), or `servers` (object, VS Code), or `projects.*.mcpServers` (Claude Code `~/.claude.json`) | `.mcp.json`, `claude_desktop_config.json`, Claude Code settings, VS Code `mcp.json` |
| `tools_list` | object with `tools` (array), or `result.tools` (JSON-RPC reply) | MCP `tools/list` result as saved from an inspector or client log |
| `oauth_scopes` | array of strings, or object with `scopes` (array of strings); needs `provider` | a scope list copied from an OAuth app's consent screen or manifest |

Strict JSON only. Files with comments or trailing commas are refused with `invalid_json` and the line number (no JSONC parser).

### I1. `mcp_config`

One `create_asset` proposal of type `mcp_server` per server entry (name = the entry's key). If a target asset of type `agent` is given, also one `add_link` (`agent uses mcp_server`) per server.

| Fact | Set when | Value |
|---|---|---|
| `transport` | entry has `command` | `stdio` |
| | `type` is `http` or `streamable-http` or `streamableHttp` | `streamable_http` |
| | `type` is `sse` | `sse` |
| | `url` with no `type` | not set (the spec allows either; ask) |
| `credentials_in_configuration` | always | `true` if any `env` value, `headers` value or argument value is a **literal secret** (I4), else `false` |
| `authentication` | a `headers` key is `authorization` (any case) with a literal value, or a key matching I4's name list | `static_secret` |
| | otherwise | not set (OAuth is not visible in a client config) |

Never set by import: `tool_definitions_pinned` (a config cannot show review), `internet_exposed`, `hosting`.

### I2. `tools_list`

Needs a target `mcp_server` asset, given as `target_asset_id` or as `server_name` (then a `create_asset` proposal is made first).

- One `create_asset` of type `tool` per tool (name = `name`, description = `description` truncated to 5000 chars, plain text), and one `add_link` (`mcp_server provides tool`).
- Per tool, `capabilities` from the catalogue (Part C) matched on the tool's name and the top-level property names of `inputSchema`.
- On the server, `capabilities` = union of its tools' capabilities.
- Tool `annotations` (`readOnlyHint`, `destructiveHint` and so on) are hints written by the server. They are shown in the review queue as text and never used to add or clear a capability.
- A tool that matches no catalogue row gets no `capabilities` proposal and the note `not_mapped` ("answer by hand").

### I3. `oauth_scopes`

Needs `provider` (one of the catalogue's providers) and a target asset of type `agent`, `tool` or `mcp_server`. Proposes `capabilities` from the catalogue's scope rows. If the target is an `mcp_server`, also proposes `authentication: oauth`. Unknown scopes are listed as `not_mapped`.

### I4. Secrets

A **literal secret** is a non-empty value that is not a placeholder, in an `env` entry, a `headers` entry, or an argument, where:
- the key (env or header name) matches, case-insensitively, `key|token|secret|passw|credential|auth|bearer|api_?key`; or
- the argument follows an argument matching `^--?(api[-_]?key|token|secret|password|auth)$`, or is `name=value` with such a name.

Placeholders: `${...}`, `$NAME`, `%NAME%`, `<...>`, `{{...}}`, and VS Code `${input:...}`. An empty value or a placeholder is not a secret.

Parsers return, per server, the list of **key names** that held a literal secret (shown in the review queue as "secret value found in `env.GITHUB_TOKEN`, not stored"). Values are dropped inside the parser and never leave it: the parser's output types have no field that could hold one. `args` are not returned at all.

### I5. Matching to existing assets

A `create_asset` proposal is matched to a live asset with the same `type` and the same name (case-insensitive, trimmed). One match: the proposal becomes "use existing" and its facts are compared with the current values. Several matches: the user picks one or creates new. No match: new asset with `origin: scan`.

## Part C: Capability catalogue (Curator, WP 2b.2)

`catalogues/capability-map.yaml`, compiled into `aegis-scan` with `include_str!`, signed in `catalogues/signoff.yaml` with the crosswalk fingerprint construction (ADR 0028: SHA-256 of file bytes with CRLF turned into LF, then the ATLAS file's hex).

```yaml
catalogue: capability-map
version: 1.0.0
providers: [google, microsoft, github, slack, atlassian]   # for scope rows
rows:
  - id: tool-shell-exec-1
    match: { kind: tool_tokens, tokens: [execute, command] }   # all tokens present
    capability: shell_exec
    confidence: medium            # high | medium | low, as crosswalks
    source: { title: "...", url: "...", locator: "..." }
    reason: "..."
  - id: schema-sql-1
    match: { kind: schema_property, name: sql }
    capability: database_read
    ...
  - id: scope-gmail-send
    match: { kind: oauth_scope, provider: google, scope: "https://www.googleapis.com/auth/gmail.send" }
    capability: send_message
    ...
```

Matching rules (builder A implements, Curator writes rows to them):
- **Tokens**: the tool name is lowercased and split on `_ - . / space` and on lower-to-upper case changes. A `tool_tokens` row matches when every listed token is among them.
- **Schema**: a `schema_property` row matches a top-level key of `inputSchema.properties`, lowercased.
- **Scope**: exact string match, provider included.
- A tool's capabilities are the union of every matching row. `capability` must be a value of the vocabulary's `capability` set (checked by `aegis-cli catalogue check`).

Until the catalogue is signed, imports propose no `capabilities` and each run says `catalogue_unsigned`. Tests use a fixture catalogue.

## Part D: Storage (builder B, migration 0013)

```sql
CREATE TABLE import_runs (
  id            uuid PRIMARY KEY,
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  kind          text NOT NULL CHECK (kind IN ('mcp_config','tools_list','oauth_scopes')),
  file_name     text NOT NULL CHECK (char_length(file_name) BETWEEN 1 AND 120),
  file_sha256   text NOT NULL CHECK (file_sha256 ~ '^[0-9a-f]{64}$'),
  file_size     integer NOT NULL CHECK (file_size BETWEEN 1 AND 1048576),
  target_asset_id uuid NULL,
  notes         jsonb NOT NULL DEFAULT '[]',     -- run-level notes, e.g. catalogue_unsigned
  created_by_user_id  uuid NULL,
  created_by_token_id uuid NULL,
  created_at    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, target_asset_id) REFERENCES assets (tenant_id, id)
);

CREATE TABLE import_proposals (
  id          uuid PRIMARY KEY,
  tenant_id   uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  run_id      uuid NOT NULL,
  seq         integer NOT NULL,                  -- order shown, parents before children
  op          text NOT NULL CHECK (op IN ('create_asset','set_attribute','add_link')),
  payload     jsonb NOT NULL CHECK (octet_length(payload::text) <= 16384),
  parent_id   uuid NULL,                         -- the create_asset this depends on
  matched_asset_id uuid NULL,                    -- I5 match, or the asset created on confirm
  notes       jsonb NOT NULL DEFAULT '[]',       -- not_mapped, secret_found(key), user_values_kept
  status      text NOT NULL DEFAULT 'new' CHECK (status IN ('new','confirmed','ignored')),
  decided_by_user_id uuid NULL,
  decided_at  timestamptz NULL,
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, run_id, seq),
  FOREIGN KEY (tenant_id, run_id) REFERENCES import_runs (tenant_id, id) ON DELETE CASCADE
);
```

RLS and `FORCE` on both, same `tenant_isolation` policy as 0005. Grants to `aegis_app`: `SELECT, INSERT, DELETE` on `import_runs`; `SELECT, INSERT, UPDATE (status, matched_asset_id, decided_by_user_id, decided_at)` on `import_proposals`.

Functions (`aegis-db`, module `imports`):
- `create_import(run, proposals) -> RunId`: one transaction; audited `import.create` with kind, file name, SHA-256 and counts.
- `decide(run_id, confirm: [id], ignore: [id])`: one transaction. Confirming a child confirms its `parent_id`; ignoring a parent ignores its children. Confirmed `create_asset` creates the asset (`origin: scan`); `set_attribute` and `add_link` go through the existing attribute and link functions, so they are audited and re-assess like a manual edit. Audited `import.decide` with counts.
- Written attributes: `source = 'import'`, `source_ref = file_name || ' sha256:' || file_sha256`. If the value equals the current one, only `source`, `source_ref`, `confirmed_at` and `confirmed_by_user_id` change (counts as re-confirmation, ADR 0027).
- `capabilities` proposals are recomputed at decide time as `current ∪ proposed` (ADR 0031), so a manual edit between upload and confirm is not lost.
- `purge-expired` (existing CLI job) deletes runs older than 90 days. Confirmed facts keep their `source_ref`.

## Part A: API (builder C)

| Operation | Scope | Notes |
|---|---|---|
| `POST /api/v1/imports` | `assets:write` | multipart: `file` (max 1 MiB, checked before parsing), optional `kind`, `target_asset_id`, `server_name`, `provider`. 201 with the run and its proposals. 422 `unsupported_file`, `invalid_json`, `missing_target`, `too_many_items` |
| `GET /api/v1/imports` | `assets:read` | runs, newest first, cursor paging |
| `GET /api/v1/imports/{id}` | `assets:read` | run plus proposals, each with the current value of the fact it would change |
| `POST /api/v1/imports/{id}/decide` | `assets:write` | `{ confirm: [ids], ignore: [ids] }` or `{ all: "confirm" \| "ignore" }`. Returns the updated proposals and the ids of assets re-assessed |

Limits: 1 MiB per file; at most 200 servers, 500 tools, 1000 scopes and 2000 proposals per run (`too_many_items` past that); names truncated to 200 chars, descriptions to 5000; JSON depth stays at `serde_json`'s default limit. File names are untrusted text, shown as plain text.

## Part L: CLI (builder A)

`aegis-cli import <file>... [--kind auto|mcp-config|tools-list|oauth-scopes] [--provider P] [--server-name N] [--agent-name N]`

Offline, no database. Takes one or more files, merges their proposals by (type, name), and prints one `assess` input file on stdout (every proposal taken as confirmed), with notes on stderr. A `tools_list` file is attached to the server named by `--server-name`; with several `tools_list` files, use one call per server or name them `<server>.tools.json` (the part before `.tools.json` is the server name). So a pilot can run:

```
aegis-cli import .mcp.json github.tools.json --agent-name my-agent > assets.yaml
aegis-cli assess assets.yaml
```

The offline file has no provenance fields (`assess` already sets `source_ref` to its own file name); provenance per file exists only on the server path (Part D). `aegis-cli catalogue check` and `catalogue fingerprint` behave like the crosswalk commands.

## Part W: Screens (F1, WP 2b.4)

- Inventory list and asset page: "Import file" button opening an upload dialog (kind auto, optional target).
- Review queue `/imports/{id}`: proposals grouped by asset, each row showing current value, imported value, notes (`not_mapped`, "secret value found in `env.X`, not stored", "your values kept: …"), a checkbox; "Confirm selected", "Ignore selected", "Confirm all". Tool annotations and descriptions shown as plain text.
- Imports list `/imports` under Inventory.
- Provenance badge on every attribute whose `source` is `import`: "Imported from <file name>" with the short SHA-256 and the date; the full `source_ref` on hover and focus. Also shown in ADR 0027's clearing-facts list.
- Both themes, axe clean, as phase 2.

## Part G: Gate checks (WP 2b.5)

- One fuzz target per parser (`mcp_config`, `tools_list`, `oauth_scopes`) plus `kind` detection, in `crates/aegis-scan/fuzz/`; CI smoke run and a 1-hour run each.
- Hostile files: 1 MiB + 1 byte (refused before parsing), nesting past the depth limit, 10 000 servers, very long strings, duplicate keys, bidi and zero-width characters in names, prompt-injection text in tool descriptions (shown as text, never rendered as HTML or Markdown), `__proto__` keys.
- **Canary test**: a config with `AEGIS-CANARY-<random>` in `env`, `headers` and `args` values is imported and confirmed; a dump of every table, the API replies and all logs at `trace` level contain no canary. Required to pass the gate.
- Tenant isolation of both new tables in the existing RLS test suite.
- An import never removes a `capabilities` value (unit test on `decide`).

## Part Z: Exit test

1. Create agent `exit-agent`. Upload a fixture `.mcp.json` with two servers (one `stdio` with a literal token in `env`, one `http` with a `${input:...}` header) targeted at it. Confirm all.
2. Upload a fixture `tools/list` for the `stdio` server with at least one tool the catalogue maps to `shell_exec`. Confirm all.
3. Check: the agent's profile gains the techniques the signed rules attach to those facts (compared with the profile before step 1); every new fact shows the import badge with the right file name and SHA-256; `credentials_in_configuration` is `true` only on the first server; no canary value anywhere (Part G).

API-level version in `aegis-api` tests (Docker), browser version in `web/e2e/phase2b-exit.spec.ts`.

## Order of work

```mermaid
flowchart LR
  CU[Curator: catalogue rows, review sheet] --> SIGN[Owner: catalogue sign-off, 2b.2b]
  A1[A: aegis-scan types and parsers, fixture catalogue] --> A2[A: CLI import, catalogue commands, fuzz targets]
  B1[B: migration 0013, imports module] --> C2
  C1[C: OpenAPI stubs] --> F1[F1: upload, queue, badges on stubs]
  A1 --> C2[C: wire routes]
  C2 --> F2[F1: real data, exit spec]
  SIGN --> Z[Exit test with the signed catalogue]
  F2 --> Z
```
