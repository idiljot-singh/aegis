# Phase 2 handoff: web app, controls, heatmap, compliance

Instructions for everyone who starts after WP 2.1: the Curator (WP 2.2, crosswalks), backend builder A (`aegis-engine` review and crosswalk modules, `aegis-cli`), backend builder B (`aegis-db`, migrations), backend builder C (`aegis-api`), and frontend builders F1 and F2 (WP 2.4, screens). The plan's WP 2.3 and 2.3b are split by layer across builders A, B and C instead of by feature, so no two builders edit the same crate.

Phase 2 goal: a security analyst can run the whole core workflow in the browser. Exit test (plan): an end-to-end test signs in, adds an agent, sees its profile, closes a control with evidence, sees the heatmap change, and exports the audit report (Part Z).

Read first: the [phase 1 handoff](phase-1-handoff.md) (this document only lists what changes), [ADR 0005](../adr/0005-authentication-and-authorisation.md), [0011](../adr/0011-untrusted-input.md), [0013](../adr/0013-errors-logging-audit.md), [0017](../adr/0017-risk-scoring-model.md), [0019](../adr/0019-rule-evaluation-clarifications.md), [0020](../adr/0020-same-origin-and-security-headers.md), [0022](../adr/0022-technique-family-counted-once.md), and the eight new records from this work package:

| ADR | Decision |
|---|---|
| [0023](../adr/0023-controls-lifecycle.md) | Controls lifecycle, who may move a control, how it feeds the score, re-assessment on change |
| [0024](../adr/0024-evidence-in-postgres-encrypted.md) | Evidence files stored encrypted in PostgreSQL; accepted types and limits |
| [0025](../adr/0025-risk-acceptance-per-technique.md) | Risk acceptance per asset and technique; expiry computed when read |
| [0026](../adr/0026-decision-summary-and-fix-first-ranking.md) | Go/no-go summary and fix-first ranking, formulas (owner decision 19) |
| [0027](../adr/0027-fact-age-and-clearing-facts.md) | Fact age, re-confirmation, facts that keep techniques off a profile (owner decision 18) |
| [0028](../adr/0028-crosswalk-format-and-signoff.md) | Crosswalk file format, per-crosswalk sign-off, compiled in |
| [0029](../adr/0029-reports-and-exports.md) | One report model; PDF, CSV and Navigator layer |
| [0030](../adr/0030-config-import-before-live-discovery.md) | Recommendation: offline config import straight after phase 2 (owner decision 20); no phase 2 work |

## Ground rules for every builder

In plain words: same rules as phase 1. Work only in your own files, confirm library versions instead of guessing, treat this document as the contract, and stop and report if something here is wrong. Phase 2 adds one rule: nothing in phase 2 may call or depend on an LLM.

- **Confirm, do not guess.** Every library named here is a candidate. Confirm its current version, API and licence (permissive only, owner decision 5) and record it in your report.
- **No AI.** No LLM, embedding or model call anywhere in phase 2. Every ranking, verdict and coverage figure is a fixed formula written in this document.
- **File ownership** (parallel worktrees; the orchestrator merges):

| Owner | Files |
|---|---|
| Curator | `crosswalks/*.yaml` except `crosswalks/signoff.yaml`; `docs/methodology/review-sheets/crosswalk-*.md` |
| Builder A | `crates/aegis-engine/**`, `crates/aegis-cli/**` |
| Builder B | `crates/aegis-db/**`, `migrations/**` |
| Builder C | `crates/aegis-api/**`, `crates/aegis-net/**` (no changes expected), `docs/api/openapi.json` (generated) |
| F1 | `web/package.json`, `web/package-lock.json`, `web/vite.config.ts`, `web/README.md`, `web/index.html`, `web/src/main.tsx`, `web/src/router.tsx`, `web/src/nav.ts`, `web/src/lib/**`, `web/src/components/**`, `web/src/routes/{auth,dashboard,inventory,profile,atlas,settings}/**`, `web/e2e/**`, `web/playwright.config.ts` |
| F2 | `web/src/routes/{controls,risk,heatmap,trends,frameworks,reports}/**` |
| Orchestrator only | `crosswalks/signoff.yaml`, `rules/signoff.yaml`, `STATUS.md`, `docs/PLAN.md`, root `Cargo.toml`, `.github/**`, `deploy/**` |
| Nobody in phase 2 | `rules/**` (the signed rule set does not change), other `docs/**` (documentation agent) |

- **Dependencies.** Root `Cargo.toml` additions go through the orchestrator. Expected (confirm each): `aes-gcm` (builder C, ADR 0024), `printpdf` (builder C, ADR 0029), axum's `multipart` feature (builder C). Web: `openapi-typescript` (dev, F1), `@playwright/test` (dev, F1). No chart, graph, Markdown or date library: charts and the asset graph are small hand-written SVG components, ATLAS text is shown as plain text, dates use `Intl.DateTimeFormat`. Anything else needs a line in your report saying why.
- **Contract first.** Builder C commits `docs/api/openapi.json` with every new operation of Part A as stubs (handlers return `501`) before wiring them, so F2 can generate the client early.
- **No secrets in the repository.** Development values contain `dev-only` (including the evidence key in `deploy/`, which the orchestrator adds).

## Order of work

```mermaid
flowchart LR
  subgraph day1[Start together]
    CU1[Curator: mitre-attack crosswalk first, as the format sample]
    A1[A: review and crosswalk module signatures]
    B1[B: migrations 0009 to 0011, function signatures]
    C1[C: OpenAPI with stub routes]
    F1a[F1: client generation, auth routes, inventory, profile on phase 1 API]
  end
  CU1 --> CU2[Curator: other six crosswalks, review sheets]
  A1 --> A2[A: review, crosswalk, CLI commands done]
  B1 --> B2[B: operations done]
  C1 --> F2a[F2: screens on stubs]
  A2 --> C2[C: wire handlers, reports]
  B2 --> C2
  C2 --> F2b[F1, F2: real data]
  CU2 --> S[2.2b owner sign-off of crosswalks]
  F2b --> Z[Exit test, Part Z]
  S --> G[2.5 gate]
  Z --> G
```

Builder C may stub builder B's functions and builder A's review functions until they merge. Unsigned crosswalks are used in development with `AEGIS_ALLOW_UNSIGNED_RULES=true` (ADR 0028). The gate needs at least one signed crosswalk.

---

## Part U: UX flows and screen map (WP 2.4, F1 and F2)

### U1. Principles

In plain words: every screen answers "what should I do next?" before "what is everything?". Long lists are ranked, not alphabetical. Every number can be clicked through to where it came from.

- The asset's verdict (go, go with conditions, no-go) and its fix-first list sit above the technique list on every profile. The technique list uses the ADR 0026 order, shows the first 10, and has "show all N" and grouping by tactic or family.
- Each fact shows its source (manual, import, scan, discovery, mcp, api), its age and who set it. Stale facts (ADR 0027) are marked and can be confirmed in one click.
- Actions a person may not take are hidden, decided from `permissions` in `GET /api/v1/session` (ADR 0005: the front end has no copy of the role table). The API still enforces everything.
- Undetermined findings are questions to answer (owner decision 1); every question links to the fact form field that answers it.
- ATLAS, crosswalk and user text is shown as plain text (`white-space: pre-wrap`), never as HTML (ADR 0011 rule 4). Links in it are not made clickable in phase 2.
- Accessibility: WCAG 2.2 AA as the target. Every control reachable by keyboard, visible focus, labels on every input, colour never the only signal (heatmap cells and badges carry numbers or words), charts have a table alternative.
- Phone width works for reading (profile, dashboard, register); editing screens may require a wider window but must not break.
- Phase 3 to 8 sections (Intelligence, Validation, Training, Assistant, Integrations) are removed from the navigation in phase 2; they come back with their phase.

### U2. Screen map

Route paths are the web app's; `$x` is a path parameter. "Perm" is what the screen needs to open; actions inside need their own permission.

| Route | Screen | Main API calls | Perm | Owner |
|---|---|---|---|---|
| `/sign-in` | Sign-in button; error text for `?error=expired\|invalid\|idp\|no_access` | `GET /auth/login` (navigation) | public | F1 |
| `/choose-tenant` | Tenant picker | `GET /auth/tenants`, `POST /auth/select-tenant` | public | F1 |
| `/` | Dashboard: verdict counts, total score and rating counts, organisation fix-first top 5, blockers, acceptances expiring in 14 days, overdue controls, stale facts, link to trends; unsigned-rules banner | `GET /review`, `GET /risk-acceptances?expiring_within_days=14`, `GET /controls?overdue=true` | `assessments:read` | F1 |
| `/inventory` | Asset list: filter by type, tag, owner, verdict; search | `GET /assets`, `GET /review` | `assets:read` | F1 |
| `/inventory/new` | New asset: type, name, description, tags, owner, then the fact form | `GET /vocabulary`, `POST /assets` | `assets:write` | F1 |
| `/inventory/$assetId` | Asset editor: details; fact form generated from the vocabulary (question text, allowed values, provenance, age, confirm); links (add, remove); "Assess now" | `GET /assets/{id}`, `PATCH /assets/{id}`, `PATCH /assets/{id}/attributes`, `POST /assets/{id}/attributes/confirm`, `GET /assets/{id}/links`, `POST /asset-links`, `DELETE /asset-links/{id}`, `POST /assets/{id}/assessments` | `assets:read` | F1 |
| `/inventory/$assetId/graph` | Relationship graph: the asset, its outgoing links to two steps, and incoming links one step, as an SVG in three columns | `GET /assets/{id}/links?direction=outgoing\|incoming` | `assets:read` | F1 |
| `/profile` | Asset picker ordered by verdict (no-go first), then score | `GET /review` | `assessments:read` | F1 |
| `/profile/$assetId` | Threat profile (U3) | `GET /assets/{id}/profile`, `GET /assets/{id}/review`, `GET /findings?asset_id` | `assessments:read` | F1 |
| `/profile/$assetId/history` | Assessments list and two-date comparison for this asset | `GET /assets/{id}/assessments`, `GET /compare?asset_id` | `assessments:read` | F1 |
| `/atlas/techniques/$id`, `/atlas/mitigations/$id` | ATLAS text, linked mitigations or techniques, case studies (plain text) | `GET /atlas/...` | `atlas:read` | F1 |
| `/controls` | Controls checklist: filter by asset, status, owner, overdue, relevant; default sort: relevant first, then the asset's fix-first order | `GET /controls` | `controls:read` | F2 |
| `/controls/$controlId` | Control: mitigation text, techniques it covers on this asset with `R → R'`, status actions (K3), owner and due date, evidence list and upload, history (audit entries for this control when the viewer has `audit:read`) | `GET /controls/{id}`, `POST /controls/{id}/progress`, `PATCH /controls/{id}`, `GET /controls/{id}/evidence`, evidence routes | `controls:read` | F2 |
| `/risk` | Exceptions register: requested, active (expiring soon first), expired, rejected, revoked; approve, reject, revoke | `GET /risk-acceptances`, approve/reject/revoke routes | `controls:read` | F2 |
| `/risk/new?asset=&technique=` | Request form (opened from a profile technique row) | `POST /risk-acceptances` | `risk:request` | F2 |
| `/heatmap` | ATLAS matrix (tactics as columns in matrix order, techniques as cells) for the organisation; switch to one asset | `GET /heatmap`, `GET /heatmap?asset_id` | `assessments:read` | F2 |
| `/trends` | Score, blockers and control coverage over time (SVG line charts with a table view); two-date comparison for the organisation | `GET /trends`, `GET /compare` | `assessments:read` | F2 |
| `/frameworks` | Signed crosswalks with coverage summary | `GET /crosswalks` | `controls:read` | F2 |
| `/frameworks/$crosswalkId` | Items with status (covered, partial, gap, not relevant); an item opens its ATLAS rows with relation, confidence and source | `GET /crosswalks/{id}`, `GET /crosswalks/{id}/coverage` | `controls:read` | F2 |
| `/reports` | Organisation PDF, asset PDF (asset picker), CSV exports, Navigator layer | Part P routes | `reports:export` | F2 |
| `/settings` | Tenant name, fact review days, verification valid days | `GET /tenant`, `PATCH /tenant` | `tenant:configure` | F1 |
| `/settings/members` | Members (role change, remove), invitations (invite, revoke) | members and invitations routes | `members:manage` | F1 |
| `/settings/audit-log` | Audit log with filters; CSV export | `GET /audit-log`, `GET /audit-log/export.csv` | `audit:read` | F1 |

Token management screens are phase 3 (plan WP 3.2).

### U3. Threat profile layout (top to bottom)

1. Header: asset name and type, rule set version and "signed", ATLAS release, assessed time, stale banner with reasons and a "Re-assess" button.
2. **Decision** (ADR 0026): verdict badge and its reasons, each reason linking to its subject (a technique row, the question list, the stale facts list).
3. **Fix first**: top 5 of `fixes` with control name, blockers cleared, score drop, techniques covered; each opens the control.
4. **Score**: total, rating, "up to N more" (potential) with its rating, assumptions.
5. **Techniques**: ADR 0026 order; each row shows ID, name, status, severity, residual with the calculation on hover or expand (`S × L × D`, `F`, `R`, family, counted), rule IDs; expanding shows each rule's title, rationale, references and evidence trace (condition, expected, actual, provenance, result). Row actions: "Request risk acceptance" (`risk:request`), "Controls for this technique".
6. **Questions**: the profile's `questions`, techniques they would settle, link to the fact field.
7. **Answers that keep techniques off this profile** (ADR 0027): fact, value, source, age, techniques kept off; "Confirm still true" and "Edit".
8. **Facts to re-check**: stale facts of the asset and its neighbourhood with "Confirm all still true".

### U4. Core flows

```mermaid
flowchart TD
  A[Sign in] --> B{One tenant?}
  B -- no --> B2[Choose tenant] --> C
  B -- yes --> C[Dashboard]
  C --> D[Inventory: add agent]
  D --> E[Answer facts, add links to model, tools, MCP servers]
  E --> F[Assess now]
  F --> G[Threat profile: decision and fix-first list]
  G -- open questions --> E
  G -- fix first --> H[Control: start, add evidence, mark implemented]
  H --> I[Assessment re-runs automatically]
  I --> J[Analyst verifies control, different person]
  J --> I
  G -- cannot fix now --> K[Request risk acceptance]
  K --> L[Approver approves or rejects]
  L --> G
  G -- stale or doubtful answers --> M[Confirm still true or edit] --> F
  C --> N[Heatmap and trends]
  C --> O[Frameworks coverage]
  C --> P[Reports: PDF, CSV, Navigator layer]
```

Error and empty states every screen handles: loading, empty (with the next action, for example "Add your first agent"), `403` (hide the action, show "you need role X"), `404` (not found, never "forbidden", ADR 0004), `409` with its `code` turned into a sentence, `422` with field errors next to fields, `429` with the retry time, network failure.

### U5. Frontend technical rules

- **API client**: `openapi-typescript` generates `web/src/lib/api/schema.d.ts` from `docs/api/openapi.json` (`npm run gen:api`); one small typed `fetch` wrapper in `web/src/lib/api/client.ts` adds `credentials: "same-origin"`, the `X-CSRF-Token` header on state-changing requests (from `GET /session`), and turns Problem Details into a typed error. CI checks the generated file is fresh (orchestrator adds the step).
- **Same origin** (ADR 0020): remove `VITE_API_BASE_URL`, fix the README line, add the Vite dev proxy `/api` → `http://localhost:8080`. Keep the `<meta>` CSP.
- **Uploads**: `FormData` with `fetch`; show progress as indeterminate; check type and size in the browser first for a quick message (the server decides).
- **Downloads**: navigate to the export URL (`window.location.assign`) or use an `<a href download>`; never build file content in the browser from API data.
- **Routing**: `router.tsx` (F1) imports a route list from `web/src/routes/<area>/index.ts` for every area, including F2's, which F1 creates as empty stubs on day one so the two builders never edit the same file.
- **Shared components** (F1, first week): `VerdictBadge`, `RatingBadge`, `ProvenanceBadge`, `AgeBadge`, `IfPermitted`, `Paged` list hook, `ProblemMessage`. F2 uses them and asks F1 for changes.
- **Tests**: component tests with Vitest for each screen's main states; the Playwright exit test (Part Z) in `web/e2e/`.

---

## Part K: Controls lifecycle

In plain words: a control is "this ATLAS defence, for this asset". It appears when the asset is assessed, is worked on by developers, needs evidence to count as in place, and needs a second person to count as verified. ADR 0023 has the reasons.

### K1. States

| Status | Meaning | Engine state (ADR 0017) | Score effect on linked techniques |
|---|---|---|---|
| `open` | Not started | `not_recorded` | none |
| `in_progress` | Being worked on | `not_recorded` | none |
| `implemented` | In place, evidence attached | `implemented` | `F = 2` (half) |
| `verified` | Checked by a second person within `verification_valid_days` | `verified` | `F = 1` (quarter) |
| `verified`, aged out | Verification older than `verification_valid_days` | `implemented` | `F = 2`; shown as "re-verify due" |
| `not_applicable` | Does not fit this asset; reason in `note` | `not_recorded` | none |

A technique's `F` is still the best engine state among its linked mitigations' controls on that asset (ADR 0017 unchanged).

### K2. Transitions

```mermaid
stateDiagram-v2
  [*] --> open : assessment creates it
  open --> in_progress : implement
  in_progress --> open : implement
  open --> implemented : implement, evidence required
  in_progress --> implemented : implement, evidence required
  implemented --> verified : write, other person, evidence required
  verified --> verified : write, re-verify
  open --> not_applicable : write, reason
  in_progress --> not_applicable : write, reason
  implemented --> not_applicable : write, reason
  verified --> not_applicable : write, reason
  not_applicable --> open : write, reason
  implemented --> open : write, reason (reopen)
  verified --> open : write, reason (reopen)
```

"implement" = `controls:implement`, through `POST /controls/{id}/progress`. "write" = `controls:write`, through `PATCH /controls/{id}`. `PATCH` may also make every "implement" transition.

### K3. Rules checked on every transition (in `aegis-db`, one function `set_control_status`)

| # | Rule | Error |
|---|---|---|
| 1 | Transition is in K2 for the route used | `409 invalid_transition` |
| 2 | To `implemented` or `verified`: the control has at least one evidence item not withdrawn | `409 evidence_required` |
| 3 | To `verified`: caller is a signed-in person (not a token) | `403 person_required` |
| 4 | To `verified`: caller is not `implemented_by_user_id` | `409 same_person` |
| 5 | To `not_applicable` or `open` from `implemented`, `verified` or `not_applicable`: `note` given, 20 to 2,000 characters | `422 validation_failed` |
| 6 | Owner, when set, is a member of the tenant | `404 not_found` |
| 7 | Withdrawing the last live evidence of an `implemented` or `verified` control | `409 evidence_required` (reopen first) |

On `implemented`: set `implemented_at`, `implemented_by_user_id` (NULL for a token). On `verified`: set `verified_at`, `verified_by_user_id`. On reopen to `open`: clear the four fields. Always set `status_changed_at`, `status_changed_by_user_id`, `updated_at`. Audit `control.update` with `details: { asset_id, mitigation_id, from, to, note? }` (note truncated to 200 characters in details).

### K4. Control states for an assessment

`control_states_for(tx, asset_id, now) -> ControlStates` (aegis-db), used by `run_assessment` and by `get_profile`'s staleness check:
- `implemented` → `implemented`;
- `verified` with `verified_at >= now − tenants.verification_valid_days` → `verified`;
- `verified` older → `implemented`;
- every other status → left out (the engine treats absent as `not_recorded`).

The map is stored in `assessments.control_states` (canonical JSON, keys sorted) and passed to `aegis_engine::assess`. The engine needs no change for this; the `aegis_db::engine::Engine` trait's `assess` gains a `&ControlStates` argument, and `crates/aegis-api/src/engine.rs` (builder C) passes it through. Re-running a stored assessment uses its stored `input_graph` and `control_states` and must reproduce `output_sha256` (phase 1 B14 test 12, extended).

### K5. Creation, relevance and re-assessment (changes to `run_assessment`, phase 1 B11)

After step 5 of B11 (insert assessment and findings), in the same transaction:
- 5a. Insert one `assessment_techniques` row per `TechniqueResult` (Part M).
- 5b. Insert an `open` control for each ATLAS mitigation linked (pinned release) to any technique of the new profile, where `(asset_id, mitigation_id)` has no control yet (`INSERT ... ON CONFLICT DO NOTHING`).
- 5c. Set `relevant = (mitigation linked to a technique in this profile)` on all the asset's controls, only where it changes.
- Step 6 (snapshot) also fills the Part M snapshot columns.

New trigger value `control_change`. When `set_control_status` changes the control's K4 engine state and the asset has at least one assessment, it calls `run_assessment(asset_id, 'control_change', actor)` in the same transaction. Builder B makes sure this cannot recurse (the run does not change control statuses, only `relevant`).

`get_profile` adds the stale reason `controls_changed` when `control_states_for(now)` differs from the stored map.

### K6. Listing

`GET /controls` returns stored rows only (every control exists once its asset has been assessed). `overdue=true` means `due_on < current_date` and status in `open`, `in_progress`. `relevant` defaults to `true`; `relevant=false` lists "no longer needed".

---

## Part E: Evidence and upload safety

In plain words: proof for a control is either a link (to a ticket, a document, a pipeline run) or a small file of a harmless type. Files are encrypted before they reach the database, are never opened or shown by AEGIS, and can only be downloaded. ADR 0024 has the reasons.

### E1. Kinds and limits

| | Link | File |
|---|---|---|
| Fields | `title` 1 to 200; `url` `https://` only, at most 2,048 characters, parsed as a URL, no user-info part (`user:pass@`) | `title` 1 to 200; the file |
| Fetched by AEGIS | never | never |
| Size | — | 1 byte to 10 MiB |
| Types | — | E2 |

Per control at most 20 evidence items not withdrawn (`409 quota_exceeded`). Per tenant at most 2 GiB of file evidence not purged (`409 quota_exceeded`), checked while holding `SELECT ... FOR UPDATE` on the tenant row so two uploads cannot both pass. Upload needs `controls:implement` (developers attach the proof of their work); withdraw needs `controls:write`; purge needs `tenant:configure` and a session.

### E2. Upload route `POST /api/v1/controls/{id}/evidence/file`

1. Body limit 10 MiB + 64 KiB, enforced before parsing; `Content-Type: multipart/form-data` (else `415`).
2. Exactly two parts, in any order: `title` (text, 1 to 200 characters) and `file` (with a `filename`). Any other part, a repeated part or a missing one: `422 validation_failed`. The part's own `Content-Type` is ignored.
3. `filename`: keep only the final path segment (after the last `/` or `\`), drop control characters, trim, 1 to 255 characters; else `422`. Used only as metadata and in the download header.
4. Type, decided from the lowercased extension *and* the content:

| Extension | Stored `content_type` | Content check |
|---|---|---|
| `.pdf` | `application/pdf` | starts with `%PDF-` |
| `.png` | `image/png` | starts with `89 50 4E 47 0D 0A 1A 0A` |
| `.jpg`, `.jpeg` | `image/jpeg` | starts with `FF D8 FF` |
| `.txt` | `text/plain` | valid UTF-8, no NUL byte |
| `.csv` | `text/csv` | valid UTF-8, no NUL byte |
| `.json` | `application/json` | valid UTF-8, no NUL byte (not parsed) |
| `.md` | `text/markdown` | valid UTF-8, no NUL byte |

   Anything else, or a mismatch: `415 unsupported_media_type`.
5. SHA-256 of the plaintext; encrypt (E3); in one `TenantTx`: quota checks, insert `evidence` and `evidence_blobs`, audit `evidence.upload` with `{ control_id, evidence_id, kind, content_type, size_bytes, sha256 }` (never the file name in full: truncated to 200 characters).
6. `201 Evidence`.

The handler never writes the file to disk, never decompresses, never parses PDF or image structure, and never logs content or file names beyond 200 characters (ADR 0011 rule 8).

### E3. Encryption (builder C, `crates/aegis-api/src/evidence.rs`)

- `AEGIS_EVIDENCE_KEYS`: comma-separated `<key_id>:<base64 of 32 bytes>`, key IDs `^[a-z0-9-]{1,32}$`, unique; first is current. Missing or malformed: refuse to start, naming the variable only (C3 gains this check). Held as `SecretString`; never logged.
- AES-256-GCM, 12-byte random nonce from the OS generator per file, associated data `tenant_id (16 bytes) || evidence_id (16 bytes)`. Stored: `key_id`, `nonce`, `ciphertext` (includes the 16-byte tag).
- Decrypt failure on download: `500 internal`, logged at `error` with the evidence ID; never return partial data.

### E4. Download `GET /api/v1/evidence/{id}/content`

`controls:read`. `404` when withdrawn and purged, or a link. Response headers: stored `Content-Type`; `Content-Disposition: attachment; filename="<ASCII fallback>"; filename*=UTF-8''<percent-encoded name>` (ASCII fallback replaces anything outside printable ASCII, `"` and `\` with `_`); `Content-Length`; `X-Content-Type-Options: nosniff`; `Content-Security-Policy: sandbox; default-src 'none'`; `Cache-Control: no-store`; plus the ADR 0020 headers. Audit `evidence.download` (`{ control_id, evidence_id }`) in its own short transaction after the body is prepared. Withdrawn but not purged files stay downloadable (history).

### E5. Withdraw and purge

- `POST /evidence/{id}/withdraw { reason }` (10 to 500 characters): sets `withdrawn_at`, `withdrawn_by_user_id`, `withdraw_reason`. K3 rule 7 applies. Audit `evidence.withdraw`.
- `DELETE /evidence/{id}/content` (admin, session): only when withdrawn; deletes the `evidence_blobs` row and sets `purged_at`. Metadata (title, name, size, SHA-256) stays. Audit `evidence.purge`.

### E6. Tests (builder C, plus the gate's upload abuse tests)

Every type accepted with a minimal valid file; every mismatch refused (PNG bytes named `.pdf`, `.svg`, `.html`, `.docx`, `.zip`, no extension, double extension `a.pdf.exe`); 10 MiB exactly accepted, plus one byte `413`; three parts, two `file` parts, missing `title` `422`; path traversal names (`../../x.pdf`, `C:\x.pdf`) stored as the last segment; control characters and right-to-left marks stripped; download headers exact; ciphertext in the database differs from the file and contains no 16-byte run of it; a blob copied to another evidence row fails to decrypt; quota at the boundary; tenant B gets `404` on A's evidence; no file name or content in logs at `trace` level.

---

## Part R: Risk acceptance (WP 2.3b)

In plain words: when an exposure cannot be fixed now, someone asks to accept it with a reason and an end date, and a different person approves or rejects. ADR 0025 has the reasons.

### R1. Lifecycle

```mermaid
stateDiagram-v2
  [*] --> requested : risk:request
  requested --> approved : risk:approve, other person
  requested --> rejected : risk:approve
  requested --> revoked : requester or risk:approve
  approved --> revoked : risk:approve
  approved --> expired : computed when expires_on has passed
```

`expired` is never stored. Effective status (computed in SQL in every read, UTC):

```sql
CASE WHEN status = 'approved' AND expires_on >= current_date THEN 'active'
     WHEN status = 'approved' THEN 'expired'
     ELSE status END
```

`expiring_soon = (effective status = 'active' AND expires_on <= current_date + 14)`.

### R2. Rules

| # | Rule | Error |
|---|---|---|
| 1 | Request: asset live; technique in the asset's latest profile (any status) | `404` asset, `422 not_in_profile` |
| 2 | Request: no `requested` row and no active acceptance for the same asset and technique | `409 already_active` |
| 3 | Request: `expires_on` from tomorrow to today + 365 (UTC) | `422 validation_failed` |
| 4 | Approve, reject: status is `requested` | `409 not_open` |
| 5 | Approve: caller is not the requester (also a table `CHECK`) | `409 self_approval` |
| 6 | Revoke: status `requested` (requester or `risk:approve`) or `approved` (`risk:approve`) | `409 not_open`, `403 forbidden` |
| 7 | All four actions need a signed-in person | tokens never hold `risk:request` or `risk:approve` |
| 8 | Reject and revoke need a note of 10 to 2,000 characters; approve's note is optional | `422 validation_failed` |

Audit: `risk.request`, `risk.approve`, `risk.reject`, `risk.revoke` with `{ asset_id, technique_id, expires_on }`. `risk.expire` is reserved for the phase 4 worker.

### R3. What an acceptance changes

Only the verdict (ADR 0026): an active acceptance turns a blocker into an `accepted_blocker` reason (no-go becomes go with conditions). Scores, heatmap and fix-first list do not change. On expiry the blocker counts again immediately, on every screen and report: that is the "automatic reopening". Reminders in phase 2: the dashboard and `/risk` show expiring-soon and recently expired (last 30 days) acceptances.
