# ADR 0010: API contract generated from Rust, client generated from the contract

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). The endpoint list is designed in WP 1.1; this record fixes how the contract is produced and the conventions every endpoint follows.

## Context

The web app (TypeScript) and the API (Rust) are written by different builders in parallel. If each side describes the data by hand, they drift: a field renamed on one side breaks the other at run time. The plan decided that the OpenAPI description is generated from the Rust code and the TypeScript client is generated from that description.

## Decision

In plain words: the Rust code is the single source of truth. A command prints a machine-readable description of every endpoint (OpenAPI). That file is committed. The front end generates its types from it. CI regenerates both and fails if anything is out of date, so the two sides cannot disagree without someone noticing.

Technical detail:

**Generation chain**
1. Handlers and request and response types in `aegis-api` are annotated with `utoipa` (`ToSchema` on types, path annotations on handlers). The WP 1.5 builder confirms the current `utoipa` major version and whether to use its axum integration crate.
2. `aegis-api openapi` (a subcommand of the API binary; needs no database or configuration) prints OpenAPI 3.1 JSON to standard output.
3. The output is committed at `docs/api/openapi.json`.
4. The web app generates types with `openapi-typescript` into `web/src/api/schema.d.ts` and calls the API through `openapi-fetch`, a small typed wrapper around `fetch`. TanStack Query hooks are written by hand on top. The frontend builder confirms current versions.
5. CI runs both generators and fails if `git diff --exit-code` shows a change.

**Conventions for every endpoint**
- Base path `/api/v1`. A breaking change needs `/api/v2` alongside v1; additive changes stay in v1.
- JSON only, UTF-8, field names `snake_case`, enum values `snake_case`.
- Our own IDs are UUID v7 strings. ATLAS IDs are their own strings (`AML.T0051`).
- Times are RFC 3339 in UTC with `Z` (`2026-11-16T09:30:00Z`). Dates without time are `YYYY-MM-DD`.
- Lists use cursor pagination: `?limit=` (default 50, maximum 200) and `?cursor=`; responses are `{ "items": [...], "next_cursor": "..." | null }`. Cursors are opaque.
- Errors use Problem Details (RFC 9457), content type `application/problem+json`:

```json
{
  "type": "https://aegis.invalid/problems/validation_failed",
  "title": "Request validation failed",
  "status": 422,
  "code": "validation_failed",
  "detail": "Attribute 'autonomy' does not apply to assets of type 'dataset'.",
  "request_id": "0193...",
  "errors": [{ "field": "attributes.autonomy", "code": "not_applicable", "message": "..." }]
}
```

  `code` is a stable machine-readable value; clients switch on `code`, never on `title` or `detail`. The `type` URL base is a placeholder until a public documentation domain exists (WP 8.5).
- Standard codes and statuses: `unauthenticated` 401, `forbidden` 403, `not_found` 404 (also used for other tenants' records, ADR 0004), `conflict` 409, `validation_failed` 422, `payload_too_large` 413, `rate_limited` 429, `llm_not_configured` 409, `internal` 500 (no internal detail, just the `request_id`).
- Request bodies are limited to 1 MiB by default. Upload endpoints set their own limits (ADR 0011).
- Every response carries `X-Request-Id`.
- `GET /healthz` (process alive) and `GET /readyz` (database reachable) sit outside `/api/v1`, need no login, and reveal nothing else.
- Every operation declares its required permission (ADR 0005) in its OpenAPI description through an `x-aegis-permission` extension. The authorisation matrix test reads this.

**MCP**
MCP tools (phase 3) are a second front door to the same `aegis-db` operations. Their input and output schemas are defined in `aegis-mcp` and documented in `docs/mcp/`; they reuse the REST response types where they match.

## Consequences

Good:
- A field rename breaks the TypeScript build at once instead of failing in a customer's browser.
- `docs/api/openapi.json` doubles as the published API reference for customers and integrators.
- One error shape everywhere makes the front end and scripts simpler.

Bad:
- Builders must keep annotations accurate; `utoipa` cannot check that the annotation matches what the handler really returns. Integration tests that deserialise responses into the generated types close most of that gap.
- Committing generated files creates merge conflicts when two builders change the API at once. The orchestrator regenerates after merging.

## Alternatives considered

- **Contract-first (write OpenAPI by hand, generate Rust from it)**: the contract is reviewed before code, but Rust server generators are immature and the generated code is awkward.
- **GraphQL**: flexible queries for the dashboard, but harder to secure per field, cache and rate limit, and a heavier stack on both sides.
- **gRPC with a web proxy**: strong typing, but browsers need a proxy and the API becomes less friendly to customers' scripts.
- **A heavier client generator (Orval, Hey API) that also writes TanStack Query hooks**: less hand-written code, but more generated code to review and another tool's conventions to follow. Revisit if hand-written hooks become repetitive.
