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

---

## Part S: Review layer: decision, fix-first list, facts to re-check

In plain words: three small calculations sit on top of the stored threat profile and never change it: the go/no-go verdict, the ranked list of controls to fix first, and the list of answers that keep techniques off the profile. They are pure functions in the engine crate so the API, the CLI and later the MCP server give the same answer. Formulas and reasons are in ADR 0026 and ADR 0027; this part gives the interfaces.

### S1. `aegis-engine` module `review` (builder A)

```rust
// Interface specification, not code to paste.
pub const REVIEW_VERSION: u32 = 1;
pub const BLOCKER_MIN_RESIDUAL: u32 = 40;          // lower edge of the critical band (ADR 0017)

/// One technique of a stored profile; built from `assessment_techniques` rows or from an `Assessment`.
pub struct TechniqueRow {
    pub technique_id: String, pub family: String, pub status: FindingStatus,
    pub inherent: u32, pub f: u32, pub residual: u32,
}
impl TechniqueRow { pub fn from_assessment(a: &Assessment) -> Vec<TechniqueRow>; }

pub enum ControlStatus { Open, InProgress, Implemented, Verified, NotApplicable }   // snake_case in JSON

pub struct AcceptanceRef { pub id: String, pub expires_on: NaiveDate }
pub struct DecisionContext {
    pub assessed: bool,
    pub rules_signed: bool,
    pub sensitivity_assumed: bool,                 // any technique with d_assumed
    pub stale_reasons: Vec<String>,                // rules_changed | inputs_changed | controls_changed
    pub accepted: BTreeMap<String, AcceptanceRef>, // technique ID -> active acceptance
    pub stale_facts: u32,
    pub oldest_fact_days: u32,
}
pub fn decide(rows: &[TechniqueRow], ctx: &DecisionContext) -> Decision;

pub struct Decision { pub review_version: u32, pub verdict: Verdict, pub reasons: Vec<Reason> }
pub enum Verdict { Go, Conditional, NoGo, NotAssessed }   // "go" | "conditional" | "no_go" | "not_assessed"
pub enum Reason {                                           // serialised as { "code": "<snake_case>", ...fields }
    Blocker { technique_id: String, residual: u32 },
    AcceptedBlocker { technique_id: String, residual: u32, acceptance_id: String, expires_on: NaiveDate },
    PossibleBlocker { technique_id: String, residual: u32 },
    AssumedSensitivity,
    StaleProfile { reasons: Vec<String> },
    RulesUnsigned,
    StaleFacts { count: u32, oldest_days: u32 },
}

pub fn rank_fixes(rows: &[TechniqueRow], atlas: &Atlas, controls: &BTreeMap<String, ControlStatus>) -> Vec<Fix>;
pub struct Fix {
    pub mitigation_id: String, pub name: String,
    pub blockers_cleared: u32, pub gain: u32, pub covers: u32,
    pub effects: Vec<FixEffect>,                   // by technique ID
}
pub struct FixEffect { pub technique_id: String, pub residual_before: u32, pub residual_after: u32 }
pub fn sum_fixes(per_asset: &[Vec<Fix>]) -> Vec<OrgFix>;
pub struct OrgFix { pub mitigation_id: String, pub name: String, pub blockers_cleared: u32, pub gain: u32, pub covers: u32, pub assets: u32 }

pub fn technique_order(a: &TechniqueRow, b: &TechniqueRow) -> Ordering;   // ADR 0026 "Technique order"

pub fn clearing_facts(output: &serde_json::Value, bundle: &Bundle) -> Result<Vec<ClearingFact>, ReviewError>;
pub struct ClearingFact {
    pub asset_id: String, pub asset_type: String,  // "self" in evidence resolved to the focus asset ID
    pub attribute: String, pub value: serde_json::Value,
    pub provenance: Option<Provenance>,
    pub rules: Vec<String>, pub techniques: Vec<String>,   // sorted
}
```

Rules for the builder:
- Every list is sorted as ADR 0026 and ADR 0027 state; ties always end on an ID so output is stable. No `HashMap`, floats, clock or I/O (the purity rules of phase 1 A10 apply to the module).
- `rank_fixes`: a missing entry in `controls` means `open`. Candidates are mitigations from `atlas.mitigations_for(technique)` (pinned release). `name` from the pinned release.
- `clearing_facts` reads `evaluations[].evidence[]` and `asset` from the stored output; rule techniques from `bundle.rules`. An evaluation whose `rule_id` is not in the bundle (rules changed) is skipped; the profile is stale in that case anyway.
- Tests (`tests/review.rs`): the ADR 0026 rules one by one on hand-built rows (including ties, the `B = 40` edge at 39, 40 and 41, a family where the best technique changes, a mitigation that covers an already defended technique for `gain = 0`); `clearing_facts` on fixture evaluations with `not`, `any`, `linked` and `effective_capabilities`; golden snapshots of `decide`, `rank_fixes` and `clearing_facts` for the five reference agents with no controls and no acceptances (owner reviews these like rule snapshots).
- `aegis-cli assess --format text` adds the verdict (with no acceptances and no fact ages, so `stale_facts` is never a reason offline), the top 10 fixes and the clearing facts. JSON output gains `review: { decision, fixes, clearing_facts }` next to each assessment; the `Assessment` itself is unchanged.

### S2. Loaders in `aegis-db` (builder B)

- `review_inputs(tx, asset_ids, now) -> BTreeMap<AssetId, ReviewInputs>` with, per asset: the latest assessment's summary (or none), its `TechniqueRow`s (from `assessment_techniques`), `rules_signed`, `sensitivity_assumed`, `stale_reasons` (exactly as `get_profile`), active acceptances by technique, control statuses by mitigation, and fact ages (S3). It runs a fixed number of queries whatever the number of assets (batched with `= ANY($1)`), including a batched form of the B11 step 2 neighbourhood load, so `inputs_changed` is exact.
- `get_profile` uses the same staleness code.
- `fact_ages(tx, asset_id, now) -> Vec<FactAge>`: every attribute of every asset in the latest assessment's `input_graph`, from the current rows: `{ asset_id, asset_name, attribute, source, set_at, confirmed_at, confirmed_by_user_id, age_days, stale }`.
- `confirm_facts(tx, asset_id, names | all, &Actor)`: sets `confirmed_at = now()`, `confirmed_by_user_id`; audit `asset.confirm` with `{ names }`. Unknown names: `422`. Tokens may confirm (`assets:write`), recorded with `confirmed_by_user_id = NULL` and the token in the audit row.
- `set_attributes` (phase 1) clears `confirmed_at` and `confirmed_by_user_id` for every attribute whose value changes.

`ponytail:` the organisation review (`GET /review`) computes every live asset's verdict in one request. That is fine up to about 2,000 assets with the batched loader; past that, WP 8.1 adds a cached status table.

### S3. Fact age

`age_days = (now::date − coalesce(confirmed_at, set_at)::date)` in UTC; `stale = age_days > tenants.fact_review_days`. A fact is counted once per (asset, attribute) even when several focus assets read it.

### S4. API (builder C)

- `GET /api/v1/assets/{id}/review?fixes_limit` (default 10, 1 to 50) → `AssetReview { asset: AssetRef, assessment_id|null, decision: Decision, fixes: Fix[], clearing_facts: (ClearingFact + { asset_name, age_days|null, stale })[], facts: FactAge[] }`. With no assessment: `decision.verdict = not_assessed` and empty lists (not `404`), so the inventory can show it.
- `GET /api/v1/review?verdict&fixes_limit&cursor&limit` → `{ counts: { go, conditional, no_go, not_assessed }, fixes: OrgFix[], items: Page<ReviewItem> }`, `ReviewItem { asset: AssetRef, verdict, reasons_count, blockers, score, rating, potential, potential_rating, stale_facts, assessed_at|null }`. Order: `no_go`, `conditional`, `go`, `not_assessed`, then score descending, then asset ID. `counts` and `fixes` cover all live assets regardless of filter and page.
- `POST /api/v1/assets/{id}/attributes/confirm` `{ names: [..] }` or `{ all: true }` → `200 { confirmed: n }`.

---

## Part T: Heatmap, trends and comparison

In plain words: the heatmap is the ATLAS matrix coloured by how exposed the organisation (or one asset) is. Trends draw the tenant snapshots over time. The comparison says what changed between two dates and why: which techniques came and went, which facts and links changed, which controls moved.

All three read only stored data: `assessment_techniques` from each live asset's latest assessment (for "now"), assessments as of a date (for comparisons), and `assessment_snapshots`.

### T1. `GET /api/v1/heatmap[?asset_id]` (`assessments:read`)

```
Heatmap {
  scope: "organisation" | "asset", asset: AssetRef | null, atlas_release,
  tactics: [{ id, name, position }],                         // matrix order
  cells: [{ technique_id, name, parent_id|null, tactic_ids[],
            // organisation: over live assets' latest assessments
            applies, undetermined, defended, max_residual,   // integers, 0 when none
            // asset: from its latest assessment
            status|null, residual|null, f|null, counted|null }]   // fields of the other scope are omitted
}
```

Every technique of the pinned release is in `cells` (221 for 2026.10), so the client draws the full matrix without a second call. `defended` = assets where the technique applies with `f <= 2`. Colour by the rating band of `max_residual` (organisation) or `residual` (asset); defended cells carry a visible mark and the count in text. A cell opens the list of affected assets (organisation, through `GET /findings?technique_id`) or the technique row of the profile (asset).

### T2. `GET /api/v1/trends?from&to&bucket` (`assessments:read`)

`from`, `to` dates (default: 90 days ago to today; at most 3 years apart); `bucket` `day`, `week` (default; ISO weeks from Monday, UTC) or `month`. One item per bucket that has a snapshot: the last snapshot in that bucket.

```
TrendPoint { bucket_start, snapshot_id, created_at, assets_total, assets_assessed, score_total, potential_score_total,
             rating_counts, blockers|null, controls_relevant|null, controls_implemented|null, controls_verified|null,
             controls_not_applicable|null, acceptances_active|null, scoring_version, rule_set: RuleSetRef,
             scoring_changed: bool, rules_changed: bool }      // changed compared with the previous point
```

`null` marks snapshots taken before phase 2 (not recorded). The chart breaks the line where `scoring_changed` is true and says so (ADR 0017 "Versioning"). Coverage in the UI is `(implemented + verified) / relevant`, shown as a whole percentage.

### T3. `GET /api/v1/compare?from&to[&asset_id][&changed_only][&cursor&limit]` (`assessments:read`)

"As of date D" means the latest row created before the end of D (UTC). `from < to`; `changed_only` default true; `limit` 1 to 50 (each item reads two stored input graphs).

```
Comparison {
  from: { date, snapshot: Snapshot|null }, to: { date, snapshot: Snapshot|null },
  scoring_changed: bool, rules_changed: bool,
  assets: Page<AssetChange>                                   // by asset ID
}
AssetChange {
  asset: AssetRef, deleted: bool,
  from: AssessmentSummary|null, to: AssessmentSummary|null,
  techniques: [{ technique_id, name, change: "added"|"removed"|"changed", from: { status, residual }|null, to: {...}|null }],
  facts: [{ asset_id, attribute, from: value|null, to: value|null }],   // from the two input_graphs
  links: [{ from_asset_id, rel, to_asset_id, change: "added"|"removed" }],
  controls: [{ mitigation_id, from: state|null, to: state|null }]       // from the two stored control_states
}
```

Lists sorted by technique ID, then asset ID and attribute, then link triple, then mitigation ID. This is where a risk-lowering answer shows up next to the techniques it removed.

---

## Part P: Reports and exports

In plain words: one report structure, written out as PDF or CSV, built fresh on every download and recorded in the audit log. ADR 0029 has the reasons.

### P1. `ReportModel` (builder C, `crates/aegis-api/src/report/`)

Built in one `TenantTx` from the Part S, T and X calculations, so a report always agrees with the screens.

| Section | Content |
|---|---|
| 1. Cover and versions | Tenant name, report kind, generated at (UTC) and by (display name), AEGIS version, engine version, `SCORING_VERSION`, `REVIEW_VERSION`, rule set ID, version, fingerprint and signed flag, ATLAS release, every shown crosswalk with version and signed flag. Statement: "Mapped by signed rules, not by AI. Not a guarantee of security." |
| 2. Summary | Verdict counts; assets total and assessed; score total and rating counts; blockers; controls relevant, implemented, verified, not applicable, open, in progress, overdue; acceptances active, expiring within 14 days, expired in the last 30 days |
| 3. Fix first | Top 10 `OrgFix` (organisation) or `Fix` (asset) with the four numbers |
| 4. Assets | Every live asset: name, type, verdict, score, rating, potential, potential rating, assessed at, stale |
| 5. Open controls | Relevant controls not `implemented`, `verified` or `not_applicable`: asset, mitigation, status, owner, due date, overdue; ordered by the asset's fix-first order |
| 6. Exceptions register | Every acceptance requested, active, or ended within the report period (default 365 days): asset, technique, effective status, reason, requester, approver, dates |
| 7. Framework coverage | Per signed crosswalk: items with status and counts (X6) |
| 8. Facts | Stale facts per asset; count of facts by source (manual, import, scan, discovery, mcp, api) |
| 9. Method | Fixed text: the score formula (ADR 0017, 0022), the verdict rules and fix ranking formula (ADR 0026), what a clearing fact is (ADR 0027), limits |
| Appendix | Per asset (organisation: the 100 highest scores, with a line saying how many were left out; asset kind: the one asset): decision and reasons; techniques in ADR 0026 order with ID, name, status, severity, residual and its calculation, rule IDs, titles and rationales, and for applying rules the facts tested (`attribute = value → result`); questions; controls with status, evidence titles (never file contents), verifier and date; acceptances; clearing facts |

### P2. Routes (builder C)

| Method and path | Perm | Response |
|---|---|---|
| `GET /api/v1/reports/organisation.pdf` | `reports:export` | PDF |
| `GET /api/v1/reports/assets/{id}.pdf` | `reports:export` | PDF; `404` unknown or deleted asset |
| `GET /api/v1/exports/{kind}.csv` with `kind` in `assets`, `findings`, `controls`, `risk_acceptances`, `framework_coverage` | `reports:export` | CSV; unknown kind `404` |
| `GET /api/v1/exports/navigator-layer.json[?asset_id]` | `reports:export` | Navigator layer JSON |
| `GET /api/v1/audit-log/export.csv` with the `GET /audit-log` filters | `audit:read` | CSV of audit entries, at most 100,000 rows (`422 too_many_rows` with the count above that) |

All: headers from ADR 0029; audit `report.export` (`{ kind, format, bytes, sha256 }`), and `audit.export` (new) for the audit log CSV; rate limit 10 per minute per tenant over all five routes; request timeout 30 s as in phase 1.

CSV columns (first row is the header, in this order):
- `assets`: `asset_id, name, type, verdict, score, rating, potential, potential_rating, blockers, stale_facts, assessed_at`
- `findings`: `asset_id, asset_name, technique_id, technique_name, status, severity, residual, rule_id, rule_title, rationale` (latest assessments, one row per technique and rule)
- `controls`: `control_id, asset_id, asset_name, mitigation_id, mitigation_name, status, engine_state, relevant, owner_email, due_on, implemented_at, verified_at, verified_by_email, evidence_count`
- `risk_acceptances`: `id, asset_id, asset_name, technique_id, status, reason, expires_on, requested_by_email, requested_at, decided_by_email, decided_at`
- `framework_coverage`: `crosswalk_id, crosswalk_version, item_id, item_title, status, exposures, defended, controls_relevant, controls_in_place`
- audit log: the `AuditEntry` fields in order, `details` as compact JSON

### P3. PDF rules

A4 portrait, 20 mm margins, Helvetica 9 pt body, Helvetica-Bold headings, tables with wrapped cells and a repeated header row after a page break, footer with report kind, generation time and "page n of m". Every text value passes through one function that maps to Windows-1252 and replaces anything else with `?` (and sets the footer note). No images, links, JavaScript, forms or attachments.

### P4. Navigator layer

Techniques entries: `techniqueID`, `score` (asset: residual of the latest assessment; organisation: number of assets where it applies), `comment` (asset: `"R-0019, R-0206; residual 36"`), `enabled: true`. Metadata: AEGIS ATLAS release, rule set version and fingerprint, generated time. The builder confirms the layer format version and ATLAS domain string from MITRE's published ATLAS Navigator data and records both in the report.

### P5. Tests

PDF starts with `%PDF-`, contains each section heading (search the extracted text with the same PDF library or a test-only parser with a permitted licence); a tenant with an asset named `=cmd|' /C calc'!A0` and `@SUM(1)` exports CSV cells starting with `'`; a name in Greek prints `?` in the PDF and exactly in the CSV; organisation PDF with 101 assets lists 100 in the appendix and says "1 more"; every export writes one audit row; tenant B's export contains nothing of A's; an auditor can export, a developer gets `403`.

---

## Part X: Crosswalks (WP 2.2)

In plain words: one file per framework, every row with a source and a confidence, reviewed and signed off by the owner like the rules. ADR 0028 has the reasons.

### X1. File format: `crosswalks/<id>.yaml`

```yaml
schema: 1
id: owasp-llm-top10                 # ^[a-z0-9-]{3,40}$, equals the file name
version: 1.0.0                      # semantic, as for rule sets
title: "ATLAS to OWASP Top 10 for LLM Applications"
atlas_release: "2026.10"            # must equal the pinned release
framework:
  name: "OWASP Top 10 for LLM Applications"
  version: "2025"                   # the Curator confirms the current version
  url: https://genai.owasp.org/llm-top-10/
licence: "CC BY-SA 4.0; item titles quoted with attribution"   # 1..300, what the Curator found
sources:
  - id: owasp-llm-2025             # ^[a-z0-9-]{1,40}$, unique in the file
    title: "OWASP Top 10 for LLM Applications 2025"
    url: https://genai.owasp.org/llm-top-10/
items:
  - id: LLM01                       # ^[A-Za-z0-9._():-]{1,40}$, unique
    title: "Prompt Injection"       # 1..200; for copyrighted frameworks the Curator's own short title
    group: null                     # optional, 1..80, for grouping on screen (for example a NIST function)
entries:
  - atlas: AML.T0051                # technique or mitigation ID, current in the pinned release
    item: LLM01
    relation: equivalent            # technique rows: equivalent | related; mitigation rows: supports
    confidence: high                # high | medium | low (definitions in ADR 0028)
    source: { kind: published, ref: owasp-llm-2025, locator: "LLM01:2025, reference links" }
    note: "OWASP's prompt injection entry describes the same attack as ATLAS LLM Prompt Injection."
```

### X2. Validation (`aegis_engine::crosswalk::validate`, all errors collected, each with file, entry index and path)

| # | Check | Code |
|---|---|---|
| 1 | Valid YAML, at most 1 MiB, no unknown fields, no anchors or aliases | `yaml`, `too_large`, `unknown_field` |
| 2 | `schema` 1; `id` pattern and equals file stem; `version` semantic; `atlas_release` equals the pinned release; `title` 1 to 120; `framework.name` 1 to 200, `framework.version` 1 to 40, `framework.url` `https://` at most 2,048; `licence` 1 to 300 | `header` |
| 3 | `sources`: at least one; IDs unique and well formed; `title` 1 to 200; `url` `https://` | `source` |
| 4 | `items`: at least one; IDs unique and well formed; `title` 1 to 200; `group` 1 to 80 when present | `item` |
| 5 | Entry `atlas` is a technique or mitigation ID current in the pinned release (message from `IdChanges::resolve` as for rules) | `atlas_id` |
| 6 | Entry `item` exists in `items` | `unknown_item` |
| 7 | `relation` allowed for the ID kind (technique: `equivalent`, `related`; mitigation: `supports`) | `relation` |
| 8 | `confidence` is `high`, `medium` or `low`; `high` only with `source.kind: published` | `confidence` |
| 9 | `source.kind` is `published` or `curator`; `ref` names a source; `locator` 1 to 200 | `source_ref` |
| 10 | `note` 20 to 600 characters after trimming, no line breaks | `note` |
| 11 | No two entries with the same (`atlas`, `item`) | `duplicate_entry` |
| 12 | Every item has at least one entry, or is listed in `unmapped` (optional top-level list of `{ item, reason }`, reason 20 to 600) | `coverage` |

Entries are held sorted by (`item`, `atlas`) after validation, so file order never changes output.

### X3. Fingerprint and sign-off

Fingerprint of one crosswalk: SHA-256 over the file bytes followed by the hex SHA-256 of the pinned ATLAS file (same construction as ADR 0008's bundle hash, with one file). `crosswalks/signoff.yaml`, append-only, orchestrator only:

```yaml
- crosswalk: owasp-llm-top10
  version: 1.0.0
  sha256: "<printed by aegis-cli crosswalks fingerprint>"
  atlas_release: "2026.10"
  approved_by: "<product owner's name>"
  approved_on: 2026-12-01
  review_sheet: docs/methodology/review-sheets/crosswalk-owasp-llm-top10-1.0.0.md
```

Any edit to a file, even wording, needs a new version and a new entry (owner decision 2 applies to crosswalks). CI (orchestrator) fails when a signed crosswalk's fingerprint no longer matches and its version was not raised.

### X4. Frameworks for 2.2

| ID | Framework (the Curator confirms the current edition and its terms) | Expected row kind |
|---|---|---|
| `mitre-attack` | MITRE ATT&CK Enterprise | technique rows; the 48 ATLAS techniques with an `attack-reference` in the pinned file are `published`, `high`; others are `curator` |
| `owasp-llm-top10` | OWASP Top 10 for LLM Applications | technique rows |
| `owasp-agentic` | OWASP's agentic AI threats list (the Curator picks the current OWASP agentic publication and records which) | technique rows |
| `nist-ai-600-1` | NIST AI 600-1, Generative AI Profile | technique rows for its risks; mitigation rows for its actions where clear |
| `nist-ai-rmf` | NIST AI RMF 1.0 (subcategories) | mitigation rows |
| `iso-42001` | ISO/IEC 42001 Annex A controls (identifiers and own short titles only) | mitigation rows |
| `eu-ai-act` | Regulation (EU) 2024/1689, articles and paragraphs | mitigation rows |

Order of delivery: `mitre-attack` first (it doubles as the format sample for builder A), then the rest in any order.

### X5. Review sheet: `docs/methodology/review-sheets/crosswalk-<id>-<version>.md`

Skeleton from `aegis-cli crosswalks sheet`, completed by the Curator: header (ID, version, fingerprint, framework and edition, ATLAS release, licence finding); numbers (items, entries by confidence and by source kind, unmapped items); one block per item with its entries (ATLAS ID and name, relation, confidence, source with locator, note); unmapped items with reasons; sign-off sentence "I approve crosswalk `<id>` `<version>` with fingerprint `<64 hex>`." The owner may approve or reject per crosswalk.

### X6. Coverage (builder C)

For crosswalk `c` and item `x`: `T_x` = technique entries of `x`, `M_x` = mitigation entries of `x`.
- `exposures` = number of (live asset, technique) pairs with `technique in T_x` and status `applies` in the asset's latest assessment; `defended` = those with `f <= 2`.
- `controls_relevant` = relevant controls whose mitigation is in `M_x`; `controls_in_place` = those whose K4 engine state is `implemented` or `verified`.
- `status`: `not_relevant` when `exposures = 0` and `controls_relevant = 0`; otherwise `covered` when `defended = exposures` and `controls_in_place = controls_relevant`; `gap` when `defended = 0` and `controls_in_place = 0`; otherwise `partial`.

### X7. Engine and CLI (builder A)

`aegis-engine` module `crosswalk`: `pub fn bundled_crosswalks() -> &'static [Crosswalk]` (validated at first use; an invalid file makes it return the errors, and programs refuse to start, as for rules), `pub fn validate_crosswalk(path, bytes, atlas, id_changes) -> Result<Crosswalk, CrosswalkErrors>`, `pub fn fingerprint(bytes, atlas_sha256_hex) -> String`, `Crosswalk { id, version, title, framework, licence, sources, items, entries, unmapped, fingerprint_hex, signoff: Option<CrosswalkSignoff> }`. `build.rs` adds `crosswalks/*.yaml` (sorted) and `crosswalks/signoff.yaml` and `rerun-if-changed=../../crosswalks`. Fuzz target `crosswalk_file` (arbitrary bytes through `validate_crosswalk`). CLI: `aegis-cli crosswalks check [--dir]`, `crosswalks fingerprint [--dir]`, `crosswalks sheet --id <id> [--dir] --out <file.md>`, exit codes as `rules`. `aegis-cli migrate` inserts a `signoffs` row (`content_kind = 'crosswalk'`, `content_id`, `version`, `bundle_sha256` = the crosswalk fingerprint) for each signed crosswalk.

### X8. Curator done when

- `aegis-cli crosswalks check` passes for all seven files; every item mapped or listed as unmapped with a reason.
- Every row has a source with a locator a reader can find; `high` only for published links.
- A review sheet per crosswalk; a short report with counts per file, the edition and licence found for each framework, and anything the format could not express.

---

## Part M: Migrations, row-level security and grants (builder B)

In plain words: four new customer tables (controls, evidence, evidence files, risk acceptances), one new append-only table that keeps each assessment's technique scores in queryable form, and a few columns on existing tables. Every new table follows the four phase 1 rules (B5): `tenant_id` with the default, `UNIQUE (tenant_id, id)`, composite foreign keys only, and the B7 policy.

Files: `migrations/0009_controls.sql`, `0010_assessment_review.sql`, `0011_signoff_kinds.sql`. Constraint names `assessments_trigger_check` and `signoffs_content_kind_check` are PostgreSQL's default names for the phase 1 column checks; the builder confirms them against the database before relying on them. This SQL was written against migrations 0001 to 0008 as committed, but not yet applied to a database (no Docker daemon was running during WP 2.1); builder B applies it first and reports any change.

### M1. Grants (additions to phase 1 B2)

| Table | Kind | `aegis_app` privileges |
|---|---|---|
| `tenants` | per tenant | adds `UPDATE (fact_review_days, verification_valid_days)` |
| `asset_attributes` | per tenant | unchanged (`SELECT`, `INSERT`, `UPDATE`, `DELETE`); new columns `confirmed_at`, `confirmed_by_user_id` |
| `controls` | per tenant | `SELECT`, `INSERT`, `UPDATE (status, relevant, owner_user_id, due_on, note, implemented_at, implemented_by_user_id, verified_at, verified_by_user_id, status_changed_at, status_changed_by_user_id, updated_at)` |
| `evidence` | per tenant | `SELECT`, `INSERT`, `UPDATE (withdrawn_at, withdrawn_by_user_id, withdraw_reason, purged_at)` |
| `evidence_blobs` | per tenant | `SELECT`, `INSERT`, `DELETE` |
| `risk_acceptances` | per tenant | `SELECT`, `INSERT`, `UPDATE (status, decided_by_user_id, decided_at, decision_note, revoked_by_user_id, revoked_at, revoke_note)` |
| `assessment_techniques` | per tenant, append-only | `SELECT`, `INSERT` |
| `assessments`, `assessment_snapshots` | per tenant, append-only | unchanged; new columns only |
| `signoffs` | global | unchanged |

No `DELETE` on `controls`, `evidence` or `risk_acceptances`: history is kept. The B14 privilege test's fixed list grows by exactly these rows.

### M2. `0009_controls.sql`

```sql
ALTER TABLE tenants
  ADD COLUMN fact_review_days        int NOT NULL DEFAULT 180 CHECK (fact_review_days BETWEEN 30 AND 730),
  ADD COLUMN verification_valid_days int NOT NULL DEFAULT 365 CHECK (verification_valid_days BETWEEN 30 AND 730);
GRANT UPDATE (fact_review_days, verification_valid_days) ON tenants TO aegis_app;

ALTER TABLE asset_attributes
  ADD COLUMN confirmed_at         timestamptz NULL,
  ADD COLUMN confirmed_by_user_id uuid NULL;          -- provenance only, no foreign key (as set_by_user_id)

CREATE TABLE controls (
  id                        uuid PRIMARY KEY,
  tenant_id                 uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id                  uuid NOT NULL,
  mitigation_id             text NOT NULL CHECK (mitigation_id ~ '^AML\.M[0-9]{4}$'),
  status                    text NOT NULL DEFAULT 'open'
                              CHECK (status IN ('open','in_progress','implemented','verified','not_applicable')),
  relevant                  boolean NOT NULL DEFAULT true,
  owner_user_id             uuid NULL,
  due_on                    date NULL,
  note                      text NOT NULL DEFAULT '' CHECK (char_length(note) <= 2000),
  implemented_at            timestamptz NULL,
  implemented_by_user_id    uuid NULL,      -- NULL when a token set it
  verified_at               timestamptz NULL,
  verified_by_user_id       uuid NULL,
  status_changed_at         timestamptz NOT NULL DEFAULT now(),
  status_changed_by_user_id uuid NULL,
  created_at                timestamptz NOT NULL DEFAULT now(),
  updated_at                timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, asset_id, mitigation_id),
  FOREIGN KEY (tenant_id, asset_id)      REFERENCES assets (tenant_id, id),
  FOREIGN KEY (tenant_id, owner_user_id) REFERENCES users (tenant_id, id) ON DELETE SET NULL (owner_user_id),
  CHECK (status NOT IN ('implemented','verified') OR implemented_at IS NOT NULL),
  CHECK (status <> 'verified' OR (verified_at IS NOT NULL AND verified_by_user_id IS NOT NULL
                                  AND verified_by_user_id IS DISTINCT FROM implemented_by_user_id)),
  CHECK (status <> 'not_applicable' OR char_length(note) >= 20)
);
CREATE INDEX controls_by_asset  ON controls (tenant_id, asset_id);
CREATE INDEX controls_by_status ON controls (tenant_id, status, due_on);
CREATE INDEX controls_by_mitigation ON controls (tenant_id, mitigation_id);

CREATE TABLE evidence (
  id                   uuid PRIMARY KEY,
  tenant_id            uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  control_id           uuid NOT NULL,
  kind                 text NOT NULL CHECK (kind IN ('file','link')),
  title                text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
  url                  text NULL CHECK (url ~ '^https://' AND char_length(url) <= 2048),
  file_name            text NULL CHECK (char_length(file_name) BETWEEN 1 AND 255),
  content_type         text NULL CHECK (content_type IN ('application/pdf','image/png','image/jpeg',
                         'text/plain','text/csv','application/json','text/markdown')),
  size_bytes           int  NULL CHECK (size_bytes BETWEEN 1 AND 10485760),
  sha256               bytea NULL CHECK (octet_length(sha256) = 32),
  created_at           timestamptz NOT NULL DEFAULT now(),
  created_by_user_id   uuid NULL,
  created_by_token_id  uuid NULL,
  withdrawn_at         timestamptz NULL,
  withdrawn_by_user_id uuid NULL,
  withdraw_reason      text NULL CHECK (char_length(withdraw_reason) BETWEEN 10 AND 500),
  purged_at            timestamptz NULL,
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, control_id) REFERENCES controls (tenant_id, id),
  CHECK ((kind = 'link' AND url IS NOT NULL AND file_name IS NULL AND content_type IS NULL
          AND size_bytes IS NULL AND sha256 IS NULL)
      OR (kind = 'file' AND url IS NULL AND file_name IS NOT NULL AND content_type IS NOT NULL
          AND size_bytes IS NOT NULL AND sha256 IS NOT NULL)),
  CHECK ((withdrawn_at IS NULL) = (withdraw_reason IS NULL)),
  CHECK (purged_at IS NULL OR (withdrawn_at IS NOT NULL AND kind = 'file'))
);
CREATE INDEX evidence_by_control ON evidence (tenant_id, control_id, created_at);

CREATE TABLE evidence_blobs (
  tenant_id   uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  evidence_id uuid NOT NULL,
  key_id      text NOT NULL CHECK (key_id ~ '^[a-z0-9-]{1,32}$'),
  nonce       bytea NOT NULL CHECK (octet_length(nonce) = 12),
  ciphertext  bytea NOT NULL CHECK (octet_length(ciphertext) BETWEEN 17 AND 10485776),   -- plaintext + 16-byte tag
  PRIMARY KEY (tenant_id, evidence_id),
  FOREIGN KEY (tenant_id, evidence_id) REFERENCES evidence (tenant_id, id)
);

CREATE TABLE risk_acceptances (
  id                   uuid PRIMARY KEY,
  tenant_id            uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id             uuid NOT NULL,
  technique_id         text NOT NULL CHECK (technique_id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  reason               text NOT NULL CHECK (char_length(reason) BETWEEN 20 AND 2000),
  expires_on           date NOT NULL,
  status               text NOT NULL DEFAULT 'requested'
                         CHECK (status IN ('requested','approved','rejected','revoked')),
  requested_by_user_id uuid NOT NULL,     -- provenance only, no foreign key
  requested_at         timestamptz NOT NULL DEFAULT now(),
  decided_by_user_id   uuid NULL,
  decided_at           timestamptz NULL,
  decision_note        text NULL CHECK (char_length(decision_note) <= 2000),
  revoked_by_user_id   uuid NULL,
  revoked_at           timestamptz NULL,
  revoke_note          text NULL CHECK (char_length(revoke_note) <= 2000),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id) REFERENCES assets (tenant_id, id),
  CHECK (expires_on >  (requested_at AT TIME ZONE 'UTC')::date
     AND expires_on <= (requested_at AT TIME ZONE 'UTC')::date + 365),
  CHECK (decided_by_user_id IS NULL OR decided_by_user_id <> requested_by_user_id),
  CHECK (status <> 'requested' OR (decided_at IS NULL AND revoked_at IS NULL)),
  CHECK (status NOT IN ('approved','rejected') OR (decided_at IS NOT NULL AND decided_by_user_id IS NOT NULL)),
  CHECK (status <> 'revoked' OR (revoked_at IS NOT NULL AND revoked_by_user_id IS NOT NULL))
);
CREATE UNIQUE INDEX risk_acceptances_one_request ON risk_acceptances (tenant_id, asset_id, technique_id)
  WHERE status = 'requested';
CREATE INDEX risk_acceptances_by_target ON risk_acceptances (tenant_id, asset_id, technique_id);
CREATE INDEX risk_acceptances_by_expiry ON risk_acceptances (tenant_id, status, expires_on);

DO $$ DECLARE t text; BEGIN
  FOREACH t IN ARRAY ARRAY['controls','evidence','evidence_blobs','risk_acceptances'] LOOP
    EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
    EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', t);
    EXECUTE format('CREATE POLICY tenant_isolation ON %I USING (tenant_id = aegis_current_tenant())
                    WITH CHECK (tenant_id = aegis_current_tenant())', t);
  END LOOP;
END $$;

GRANT SELECT, INSERT, UPDATE (status, relevant, owner_user_id, due_on, note, implemented_at, implemented_by_user_id,
  verified_at, verified_by_user_id, status_changed_at, status_changed_by_user_id, updated_at) ON controls TO aegis_app;
GRANT SELECT, INSERT, UPDATE (withdrawn_at, withdrawn_by_user_id, withdraw_reason, purged_at) ON evidence TO aegis_app;
GRANT SELECT, INSERT, DELETE ON evidence_blobs TO aegis_app;
GRANT SELECT, INSERT, UPDATE (status, decided_by_user_id, decided_at, decision_note, revoked_by_user_id,
  revoked_at, revoke_note) ON risk_acceptances TO aegis_app;
```

### M3. `0010_assessment_review.sql`

```sql
ALTER TABLE assessments
  ADD COLUMN control_states jsonb NOT NULL DEFAULT '{}'::jsonb
    CHECK (jsonb_typeof(control_states) = 'object' AND octet_length(control_states::text) <= 16384);
ALTER TABLE assessments DROP CONSTRAINT assessments_trigger_check;
ALTER TABLE assessments ADD CONSTRAINT assessments_trigger_check
  CHECK (trigger IN ('manual','api','control_change'));

CREATE TABLE assessment_techniques (
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  assessment_id uuid NOT NULL,
  asset_id      uuid NOT NULL,
  technique_id  text NOT NULL CHECK (technique_id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  family        text NOT NULL CHECK (family ~ '^AML\.T[0-9]{4}$'),
  status        text NOT NULL CHECK (status IN ('applies','undetermined')),
  severity      text NOT NULL CHECK (severity IN ('info','low','medium','high','critical')),
  inherent      int  NOT NULL CHECK (inherent BETWEEN 1 AND 60),
  f             int  NOT NULL CHECK (f IN (1, 2, 4)),
  residual      int  NOT NULL CHECK (residual BETWEEN 1 AND 60),
  counted       boolean NOT NULL,
  d_assumed     boolean NOT NULL,
  atlas_release text NOT NULL,
  PRIMARY KEY (tenant_id, assessment_id, technique_id),
  FOREIGN KEY (tenant_id, assessment_id) REFERENCES assessments (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id)      REFERENCES assets (tenant_id, id),
  FOREIGN KEY (atlas_release, technique_id) REFERENCES atlas_techniques (release, id)
);
CREATE INDEX assessment_techniques_by_technique ON assessment_techniques (tenant_id, technique_id);
CREATE INDEX assessment_techniques_by_asset     ON assessment_techniques (tenant_id, asset_id);
CREATE TRIGGER assessment_techniques_append_only BEFORE UPDATE OR DELETE ON assessment_techniques
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessment_techniques_no_truncate BEFORE TRUNCATE ON assessment_techniques
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();
ALTER TABLE assessment_techniques ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessment_techniques FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON assessment_techniques
  USING (tenant_id = aegis_current_tenant()) WITH CHECK (tenant_id = aegis_current_tenant());
GRANT SELECT, INSERT ON assessment_techniques TO aegis_app;

-- Backfill from phase 1 assessments (runs as aegis_owner, which bypasses RLS).
INSERT INTO assessment_techniques (tenant_id, assessment_id, asset_id, technique_id, family, status, severity,
                                   inherent, f, residual, counted, d_assumed, atlas_release)
SELECT a.tenant_id, a.id, a.asset_id, t->>'technique_id', t->'score'->>'family', t->>'status', t->>'severity',
       (t->'score'->>'inherent')::int, (t->'score'->>'f')::int, (t->'score'->>'residual')::int,
       (t->'score'->>'counted')::boolean, (t->'score'->>'d_assumed')::boolean, a.atlas_release
FROM assessments a CROSS JOIN LATERAL jsonb_array_elements(a.output->'techniques') AS t;

-- NULL on rows written before phase 2 means "not recorded"; run_assessment always fills them.
ALTER TABLE assessment_snapshots
  ADD COLUMN blockers                int NULL CHECK (blockers >= 0),
  ADD COLUMN controls_relevant       int NULL CHECK (controls_relevant >= 0),
  ADD COLUMN controls_implemented    int NULL CHECK (controls_implemented >= 0),
  ADD COLUMN controls_verified       int NULL CHECK (controls_verified >= 0),
  ADD COLUMN controls_not_applicable int NULL CHECK (controls_not_applicable >= 0),
  ADD COLUMN acceptances_active      int NULL CHECK (acceptances_active >= 0);
```

### M4. `0011_signoff_kinds.sql`

```sql
ALTER TABLE signoffs DROP CONSTRAINT signoffs_content_kind_check;
ALTER TABLE signoffs ADD CONSTRAINT signoffs_content_kind_check CHECK (content_kind IN ('rule_set','crosswalk'));
```

### M5. Changes to phase 1 code in `aegis-db`

- `rls_coverage_problems()` and B14 test 1: the new tables are per tenant and must pass; no new global or pre-sign-in table.
- `aegis_db::engine::Engine::assess` takes `&ControlStates` (K4); `run_assessment` gains steps 5a to 5c (K5) and the snapshot columns.
- Snapshot columns, computed over live assets in the same step 6: `blockers` = count of (asset, technique) with status `applies` and `residual >= 40` in each asset's latest assessment; `controls_*` = counts of the live assets' `relevant` controls by status (`controls_implemented` counts status `implemented` only); `acceptances_active` = effective status `active`.
- `AuditAction` gains `asset.confirm`, `evidence.withdraw`, `evidence.purge`, `risk.revoke`, `audit.export` (and `risk.expire`, reserved). ADR 0013's catalogue already has `control.update`, `evidence.upload`, `evidence.download`, `risk.request`, `risk.approve`, `risk.reject`, `report.export`.
- `authz`: `Permission` gains `ControlsImplement` (`controls:implement`) and `RiskRequest` (`risk:request`); `Scope` gains `controls:implement` only. `role_allows`: `controls:implement` for admin, security analyst, developer; `risk:request` for admin, security analyst, developer.
- Quotas added: 20 live evidence items per control, 2 GiB evidence per tenant.

### M6. Tests added to B14

1. Isolation (tests 2 to 5) for every new table, including inserting a control for another tenant's asset, evidence for another tenant's control, a blob for another tenant's evidence, an acceptance for another tenant's asset (all fail).
2. Append-only for `assessment_techniques` (test 7).
3. Checks: `verified` with `verified_by_user_id = implemented_by_user_id` fails; `not_applicable` with a 19-character note fails; acceptance approved by its requester fails; two `requested` rows for the same target fail; `expires_on` 366 days ahead fails; a link evidence row with `sha256` fails.
4. Backfill: a database with phase 1 assessments migrates, and `assessment_techniques` has one row per `output.techniques` entry with equal `residual`.
5. `run_assessment` creates controls once (a second run creates none), flips `relevant` when a technique leaves the profile, stores `control_states`, and re-running stored input plus stored control states reproduces `output_sha256`.
6. `set_control_status` triggers exactly one `control_change` assessment when the engine state changes and none otherwise; aged verification produces `controls_changed` in `get_profile` with no write.

---

## Part A: API changes (builder C)

In plain words: every new address the API answers in phase 2, who may call it, and what changes in the phase 1 addresses. The conventions of phase 1 C6 apply unchanged (64 KiB bodies, `deny_unknown_fields`, cursor pagination, Problem Details, `404` for other tenants' records).

### A1. Shared types (additions)

```
Control        { id, asset: AssetRef, mitigation: { id, name }, status, engine_state, relevant,
                 owner: { id, display_name }|null, due_on|null, overdue, note, implemented_at|null,
                 implemented_by_user_id|null, verified_at|null, verified_by_user_id|null, reverify_due,
                 status_changed_at, evidence_count, created_at, updated_at,
                 techniques?: [{ technique_id, name, status, residual }] }   // techniques only on GET /controls/{id}
Evidence       { id, control_id, kind, title, url|null, file_name|null, content_type|null, size_bytes|null,
                 sha256|null, created_at, created_by_user_id|null, created_by_token_id|null,
                 withdrawn_at|null, withdrawn_by_user_id|null, withdraw_reason|null, purged }
RiskAcceptance { id, asset: AssetRef, technique_id, technique_name, reason, expires_on,
                 status: requested|active|expired|rejected|revoked, expiring_soon,
                 requested_by: { id, display_name|null }, requested_at, decided_by: {...}|null, decided_at|null,
                 decision_note|null, revoked_by: {...}|null, revoked_at|null, revoke_note|null }
Decision, Fix, OrgFix, ClearingFact, FactAge   // Part S
Heatmap, TrendPoint, Comparison, AssetChange   // Part T
Crosswalk types                                // A2
```

`display_name` is `null` when the person has left the tenant ("former member" on screen). `engine_state` is the K4 mapping now; `reverify_due` is true when `verified` has aged out.

### A2. New operations

| Method and path | Perm | Request | Response | Extra errors |
|---|---|---|---|---|
| `GET /api/v1/controls` | `controls:read` | `?asset_id&status&owner_user_id&mitigation_id&overdue&relevant&cursor&limit` | `200 Page<Control>`; with `asset_id`: that asset's fix-first order, then the rest by mitigation ID; otherwise by due date (none last), asset name, mitigation ID | — |
| `GET /api/v1/controls/{id}` | `controls:read` | — | `200 Control` with `techniques` | `404` |
| `POST /api/v1/controls/{id}/progress` | `controls:implement` | `{ status: open\|in_progress\|implemented }` | `200 Control` | `404`, `409 invalid_transition`, `409 evidence_required` |
| `PATCH /api/v1/controls/{id}` | `controls:write` | any of `{ status, note, owner_user_id (nullable), due_on (nullable) }` | `200 Control` | `404`, `403 person_required`, `409 invalid_transition`, `409 evidence_required`, `409 same_person` |
| `GET /api/v1/controls/{id}/evidence` | `controls:read` | `?include_withdrawn&cursor&limit` | `200 Page<Evidence>` oldest first | `404` |
| `POST /api/v1/controls/{id}/evidence/link` | `controls:implement` | `{ title, url }` | `201 Evidence` | `404`, `409 quota_exceeded` |
| `POST /api/v1/controls/{id}/evidence/file` | `controls:implement` | multipart (E2), body up to 10 MiB + 64 KiB | `201 Evidence` | `404`, `409 quota_exceeded`, `413`, `415` |
| `GET /api/v1/evidence/{id}/content` | `controls:read` | — | `200` file (E4) | `404` |
| `POST /api/v1/evidence/{id}/withdraw` | `controls:write` | `{ reason }` | `200 Evidence` | `404`, `409 already_withdrawn`, `409 evidence_required` |
| `DELETE /api/v1/evidence/{id}/content` | `tenant:configure` | — | `204` | `404`, `409 not_withdrawn` |
| `GET /api/v1/risk-acceptances` | `controls:read` | `?status&asset_id&technique_id&expiring_within_days&cursor&limit` | `200 Page<RiskAcceptance>`; newest request first, or by `expires_on` when `expiring_within_days` (1 to 90) is given | — |
| `POST /api/v1/risk-acceptances` | `risk:request` | `{ asset_id, technique_id, reason, expires_on }` | `201 RiskAcceptance` | `404`, `409 already_active`, `422 not_in_profile` |
| `POST /api/v1/risk-acceptances/{id}/approve` | `risk:approve` | `{ note? }` | `200 RiskAcceptance` | `404`, `409 not_open`, `409 self_approval` |
| `POST /api/v1/risk-acceptances/{id}/reject` | `risk:approve` | `{ note }` | `200 RiskAcceptance` | `404`, `409 not_open` |
| `POST /api/v1/risk-acceptances/{id}/revoke` | `risk:request` | `{ note }` | `200 RiskAcceptance` | `404`, `403 forbidden` (R2 rule 6), `409 not_open` |
| `POST /api/v1/assets/{id}/attributes/confirm` | `assets:write` | `{ names: [..] }` or `{ all: true }` | `200 { confirmed }` | `404`, `422` |
| `GET /api/v1/assets/{id}/review` | `assessments:read` | `?fixes_limit` | `200 AssetReview` (S4) | `404` |
| `GET /api/v1/review` | `assessments:read` | `?verdict&fixes_limit&cursor&limit` | `200` (S4) | — |
| `GET /api/v1/heatmap` | `assessments:read` | `?asset_id` | `200 Heatmap` (T1) | `404` asset |
| `GET /api/v1/trends` | `assessments:read` | `?from&to&bucket` | `200 { items: TrendPoint[] }` (T2) | — |
| `GET /api/v1/compare` | `assessments:read` | `?from&to&asset_id&changed_only&cursor&limit` | `200 Comparison` (T3) | `404` asset |
| `GET /api/v1/crosswalks` | `controls:read` | — | `200 { items: [{ id, version, title, framework, licence, signed, fingerprint, items_count, entries_count, summary: { covered, partial, gap, not_relevant } }] }` | — |
| `GET /api/v1/crosswalks/{id}` | `controls:read` | — | `200` the crosswalk: header, sources, items, entries (with ATLAS names), unmapped | `404` (also for unsigned in production) |
| `GET /api/v1/crosswalks/{id}/coverage` | `controls:read` | — | `200 { items: [{ item_id, title, group, status, exposures, defended, controls_relevant, controls_in_place, technique_ids[], mitigation_ids[] }] }` (X6) | `404` |
| `GET /api/v1/reports/organisation.pdf` and the other four export routes | P2 | P2 | P2 | P2 |

### A3. Changed phase 1 operations

- `GET /tenant` adds `fact_review_days`, `verification_valid_days`; `PATCH /tenant` accepts them (bounds in Part M).
- `Attribute` adds `confirmed_at|null`, `confirmed_by_user_id|null`; `PATCH /assets/{id}/attributes` clears them for changed values.
- `Profile.stale_reasons` may contain `controls_changed`; `TechniqueResult.mitigations[].control_state` now reflects K4.
- `AssessmentSummary.trigger` may be `control_change`; `GET /assessments/{id}` adds `control_states`.
- `Snapshot` adds the six Part M columns (nullable).
- `POST /tokens` accepts the scope `controls:implement`; `GET /session` lists the new permissions.

### A4. Authorisation matrix additions (phase 1 C8 extended; the matrix test covers every new operation)

| Route group | Permission | admin | security analyst | developer | auditor | API token |
|---|---|---|---|---|---|---|
| `GET /controls...`, `GET .../evidence`, `GET /evidence/{id}/content`, `GET /risk-acceptances`, `GET /crosswalks...` | `controls:read` | ✓ | ✓ | ✓ | ✓ | `controls:read` |
| `POST /controls/{id}/progress`, `POST .../evidence/link`, `POST .../evidence/file` | `controls:implement` | ✓ | ✓ | ✓ | – | `controls:implement` |
| `PATCH /controls/{id}`, `POST /evidence/{id}/withdraw` | `controls:write` | ✓ | ✓ | – | – | `controls:write` (but `verified` needs a person, K3 rule 3) |
| `DELETE /evidence/{id}/content` | `tenant:configure` | ✓ | – | – | – | – never |
| `POST /risk-acceptances`, `POST .../revoke` | `risk:request` | ✓ | ✓ | ✓ | – | – never |
| `POST .../approve`, `POST .../reject` | `risk:approve` | ✓ | ✓ | – | – | – never |
| `POST /assets/{id}/attributes/confirm` | `assets:write` | ✓ | ✓ | ✓ | – | `assets:write` |
| `GET /assets/{id}/review`, `GET /review`, `GET /heatmap`, `GET /trends`, `GET /compare` | `assessments:read` | ✓ | ✓ | ✓ | ✓ | `assessments:read` |
| `GET /reports/...`, `GET /exports/...` | `reports:export` | ✓ | ✓ | – | ✓ | `reports:export` |
| `GET /audit-log/export.csv` | `audit:read` | ✓ | – | – | ✓ | `audit:read` |
| `PATCH /tenant` (new fields) | `tenant:configure` | ✓ | – | – | – | – never |

### A5. Limits and rate limits (additions to C6)

| What | Limit |
|---|---|
| Body of `POST .../evidence/file` | 10 MiB + 64 KiB (all other routes stay at 64 KiB) |
| `note`, `reason` fields | as Part K, E and R |
| `names` in confirm | 1 to 100 attribute names, no duplicates |
| Evidence uploads | 60 per minute per tenant |
| Report and export routes together | 10 per minute per tenant |
| `GET /compare` | `limit` at most 50 |

### A6. Start-up (C3 additions)

`AEGIS_EVIDENCE_KEYS` valid (E3); `aegis_engine::crosswalk::bundled_crosswalks()` validates (invalid files stop start-up, unsigned ones do not, ADR 0028).

---

## Part Z: Phase 2 exit test

In plain words: the plan's exit test, written twice: once against the API so it runs in CI on every change, and once in a real browser against the development stack so the gate sees the screens work.

### Z1. API form: `crates/aegis-api/tests/phase2_exit.rs` (builder C, testcontainers)

Setup as phase 1 C11: tenants A and B, and in A one member per role (admin, security analyst, developer, auditor) with sessions. Then, in A:
1. Register the RA-1 case (phase 1 D5) through the API and assess `ra1-agent`. `GET /assets/{id}/review`: verdict and the top fix match the builder A golden review snapshot for RA-1.
2. Take the top fix's control `c` and a technique `t` it covers. `GET /heatmap`: cell `t` has `applies = 1`, `defended = 0`.
3. Developer: `POST /controls/{c}/progress { implemented }` without evidence is `409 evidence_required`; add a file evidence (a small PDF) and a link; `implemented` is `200`. One new assessment exists with trigger `control_change`; `GET /heatmap` cell `t` now has `defended = 1`, and its residual halved (rounded up). A new snapshot has `controls_implemented = 1`.
4. Developer: `PATCH /controls/{c} { verified }` is `403`. Analyst: verify is `200`; the profile's `t` now has `f = 1`.
5. If RA-1 has a blocker left: developer requests an acceptance for it, developer cannot approve (`403`), the analyst who did not request approves, and the verdict changes from `no_go` to `conditional` with an `accepted_blocker` reason.
6. Auditor: `GET /reports/organisation.pdf` is `200`, starts with `%PDF-`, and one `report.export` audit row exists; `GET /exports/controls.csv` lists `c` as `verified`. Developer: same routes `403`.
7. Download the evidence file as the auditor: bytes equal the upload; headers as E4; one `evidence.download` row.
8. As tenant B (session and token): every new route with A's IDs is `404`; lists, heatmap, trends, compare, review and exports contain nothing of A's.

### Z2. Browser form: `web/e2e/phase2-exit.spec.ts` (F1, Playwright, development stack)

Runs against `deploy/docker-compose.yml`, the API and the built web app, signing in through the Keycloak development realm users (`analyst@aegis.test` and others). Setup through the API with a token: the RA-1 model, tools and knowledge base (not the agent). Then in the browser as the analyst:
1. Sign in; dashboard loads.
2. Inventory → new agent: type, name and the RA-1 agent's facts through the form; add the four links; "Assess now".
3. Profile shows the verdict, the fix-first list and the techniques; expand one technique and see its rule's rationale.
4. Open the top fix control; add a link evidence; mark implemented.
5. Heatmap shows the covered technique's cell as defended (count 1).
6. Reports → organisation PDF; the download is a file starting with `%PDF-`.

Runs in CI as a separate job once the orchestrator adds the stack to CI; until then the gate runs it locally.

---

## How the phase 2 gate checks the promises

| Promise | How it is achieved | Gate test |
|---|---|---|
| One tenant never sees another's controls, evidence, acceptances or exports | RLS on every new table, composite keys, `404` for foreign IDs, AEAD binding to tenant and row | M6 test 1; Z1 step 8; blob-swap test (E6) |
| A score cannot be lowered without proof | Evidence required for `implemented`; second person for `verified`; verification ages out | K3 rules tested one by one; Z1 steps 3 and 4 |
| Verdicts and rankings are the documented formulas | Pure functions with golden snapshots; `REVIEW_VERSION` | S1 tests; owner review of the RA-1 to RA-5 review snapshots |
| Uploads cannot attack AEGIS or its users | Type from extension and magic bytes, size before parsing, never opened or rendered, attachment with sandbox CSP | E6, gate upload abuse tests |
| Evidence at rest is unreadable without the key | AES-256-GCM before insert, key only in the environment | E6 ciphertext test; review of key handling and logs |
| Exports cannot carry spreadsheet formulas or another tenant's data | CSV prefix rule; one `TenantTx` | P5 |
| Every change and every sensitive read is audited | `Actor` on every write; downloads and exports audited | phase 1 audit completeness test extended to every new route |
| No XSS from any user field, ATLAS or crosswalk text | Plain text rendering, no `dangerouslySetInnerHTML`, CSP | Gate XSS tests on every new field (control note, evidence title and file name, acceptance reason, asset names in reports) |
| Screens are usable without a mouse and without colour | U1 accessibility rules | Gate accessibility check with a permissively licensed checker, and a keyboard-only walk of Z2 |
| Nothing in phase 2 uses an LLM | No LLM dependency | `cargo tree` and `package.json` review |

## Done when, per builder

- **Builder A**: S1 and X7 implemented with their tests, fuzz target added; `aegis-cli assess` shows the review; clippy, fmt, purity check pass. Report: anything in ADR 0026 or 0027 that could not be built as written.
- **Builder B**: Part M applied and tested (M6), K3 to K6, S2 and the T queries implemented; B14 extended and passing. Report: DDL changes PostgreSQL required, query counts for `review_inputs` and `run_assessment`.
- **Builder C**: Part A, E, P, R routes implemented; Z1 passes; `docs/api/openapi.json` regenerated; authz matrix and audit completeness tests cover every new route. Report: library versions (`aes-gcm`, `printpdf`, multipart), the Navigator format version and domain used, and every difference between the generated OpenAPI and this document.
- **F1 and F2**: every screen in U2 with its states; component tests; Z2 passes locally; `npm run lint`, `typecheck`, `test`, `build` and `npm audit` clean. Report: anything in U1 to U5 that could not be done as written.
- **Curator**: X8.

## Notes for later phases

- Phase 3 (MCP): `get_threat_profile` and `list_gaps` should return the Part S review (verdict, fixes) and use the ADR 0026 technique order, so AI clients see the same short list as people.
- Phase 4: the worker takes over `risk.expire` audit rows and email reminders (ADR 0025).
- WP 8.1: evidence volume and blob storage, `AEGIS_EVIDENCE_KEYS` backup and rotation (ADR 0024); cached review status above about 2,000 assets (S2).
