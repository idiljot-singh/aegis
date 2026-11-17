# ADR 0004: Tenancy with tenant id and PostgreSQL row-level security

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Detailed table list and policies are written in WP 1.1 and must follow this record.
Amended by [ADR 0018](0018-user-records-roles-and-invitations.md): two functions added to the pre-tenant lookup list, user role stored on the per-tenant `users` row.

## Context

In the hosted edition, many customer organisations (tenants) share one database. A list of a customer's AI agents and their unmitigated weaknesses is exactly what an attacker wants, so one tenant seeing another's data would be the worst possible failure. Relying only on every developer remembering `WHERE tenant_id = ...` in every query is not enough: one forgotten filter leaks everything.

## Decision

In plain words: every customer row carries the customer's ID, and the database itself refuses to show or change rows of any other customer. The application tells the database "this request is for tenant X" at the start of each piece of work. If it forgets, the database shows nothing at all rather than everything. The self-hosted edition uses the same mechanism with a single tenant.

Technical detail:

**Database roles**
- `aegis_owner`: owns all tables and functions, runs migrations, loads ATLAS data, has `BYPASSRLS`. Used only by `aegis-cli` (migrate and admin commands). Never used by a running server.
- `aegis_app`: the role every server program connects as. Not the table owner, `NOBYPASSRLS`, no DDL rights. Read-only on global content tables. No `UPDATE` or `DELETE` on `audit_log` (ADR 0013).

**Tenant-scoped tables**
- Every tenant-scoped table has `tenant_id uuid NOT NULL REFERENCES tenants(id) DEFAULT aegis_current_tenant()`.
- Every tenant-scoped table has `ENABLE ROW LEVEL SECURITY` and `FORCE ROW LEVEL SECURITY` and this policy (template; the helper function is created once):

```sql
CREATE FUNCTION aegis_current_tenant() RETURNS uuid
  LANGUAGE sql STABLE
  AS $$ SELECT NULLIF(current_setting('aegis.tenant_id', true), '')::uuid $$;

CREATE POLICY tenant_isolation ON <table>
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());
```

- If no tenant is set, `aegis_current_tenant()` is NULL, `tenant_id = NULL` is never true, so reads return nothing and inserts fail on `NOT NULL`. This is the fail-closed behaviour we want.
- The `tenants` table itself uses `id = aegis_current_tenant()`.
- Every index that serves tenant queries starts with `tenant_id`.

**Global tables** (no `tenant_id`, read-only for `aegis_app`, written only by `aegis_owner`):
`atlas_versions`, `atlas_tactics`, `atlas_techniques`, `atlas_mitigations`, `atlas_case_studies` (and any other ATLAS object tables), `rule_sets`, `signoffs` (for product content signed off by the product owner), `crosswalk_entries`, `detections`, `courses`, `lessons`, `quizzes`, and the migration bookkeeping table. Phase 4 decides whether `intel_sources` and `intel_items` (public threat intelligence) are global; tenant-specific tags and matches are tenant-scoped either way.

**System tables** (not visible to `aegis_app` at all, reached only through the functions below): `jobs` (ADR 0014).

**Pre-sign-in table**: `login_attempts` (ADR 0005) holds only random state values for sign-ins in progress, no tenant data. `aegis_app` may insert, read and delete its rows; it has no RLS.

**Setting the tenant per request**
- `aegis-db` exposes one way to run tenant work: `Db::begin_tenant(tenant_id) -> TenantTx`. It opens a transaction and runs `SELECT set_config('aegis.tenant_id', $1, true)`. The `true` makes the setting last only until the transaction ends, so a pooled connection never carries one tenant's setting into the next request.
- Every tenant-scoped query function in `aegis-db` takes `&mut TenantTx`. The raw connection pool is private to `aegis-db`.
- Session-level `SET aegis.tenant_id` is forbidden. Code review and a grep in CI reject it.
- The API and MCP server learn the tenant from the session or API token (ADR 0005), then call `begin_tenant` once per request.

**Setting the tenant per background job**
- Every job row has `tenant_id` (or NULL for a global job such as fetching a public feed).
- The worker claims a job through a function, then runs it inside `begin_tenant(job.tenant_id)`. One job, one tenant, one transaction.
- A global job only writes global tables. To act on tenants it enqueues one job per tenant. No code ever loops over tenants inside a single transaction.

**Lookups that must happen before the tenant is known**
Some steps happen before we know the tenant: checking a session cookie, checking an API token, finding which tenants a newly signed-in person belongs to, claiming the next job. These use a short list of `SECURITY DEFINER` functions owned by `aegis_owner`, each with `SET search_path = pg_catalog, public`, `EXECUTE` granted only to `aegis_app`, and each returning the minimum (for example tenant id, user id and expiry for a session hash):
- `aegis_auth_session(token_hash bytea)`
- `aegis_auth_api_token(token_hash bytea)`
- `aegis_memberships_for_subject(issuer text, subject text)`
- `aegis_enqueue_job(...)`, `aegis_claim_job(worker_id text)` and `aegis_finish_job(...)` (ADR 0014)
- `aegis_active_tenant_ids()`, used only by global jobs that fan out one job per tenant

Adding a function to this list needs an ADR update and Security and QA review.

**Users across tenants**
A person is identified by (OIDC issuer, subject). They have one user record per tenant they belong to, with exactly one role in that tenant. After sign-in they choose a tenant if they have more than one. A session belongs to exactly one tenant; switching tenant creates a new session.

**Single-tenant edition**
Identical schema, policies and code. `aegis-cli tenant create` makes the one tenant at install; the API never shows a tenant picker (ADR 0003).

**Safety nets**
- A CI test connects as `aegis_owner` after migrations and fails if any table with a `tenant_id` column, other than the system tables, lacks RLS, `FORCE`, or a policy, if `aegis_app` has any privilege on a system table, or if any table without `tenant_id` is missing from the global, system and pre-sign-in lists above.
- The cross-tenant test suite (ADR 0015) creates two tenants and proves neither can read, change or even detect the other's records.
- Records of another tenant are answered with 404 Not Found, never 403 Forbidden, so their existence is not revealed.

## Consequences

Good:
- A forgotten filter in application code returns nothing instead of leaking data.
- The same rules protect the API, MCP server, worker and CLI because they live in the database.
- Pooled connections are safe because the tenant setting ends with each transaction.

Bad:
- Every tenant query runs inside a transaction. This is a small overhead and stops long streaming reads outside a transaction (none are planned).
- `SECURITY DEFINER` functions bypass RLS by design; each one is a place where a bug could cross tenants, so the list is kept short and reviewed.
- Database administrators with `aegis_owner` can see everything. This is normal for any SaaS, but must be stated in the data processing agreement (phase 8).

Disagreement with the plan, recorded here: the plan says all main tables carry `tenant_id` with RLS. ATLAS tables, the product rule set, its sign-offs, crosswalks, detections and training content are product content shared by every tenant, so they are global. The plan already marks the ATLAS tables as global; this record extends the same reasoning to the other product content.

## Alternatives considered

- **Application-only filtering** (`WHERE tenant_id = ...` in each query): one mistake leaks data. Rejected as the only defence; still used in queries for index use.
- **One schema per tenant**: strong separation, but migrations run once per tenant and connection pooling gets harder as tenants grow.
- **One database per tenant**: strongest separation and simplest for very large customers, but expensive to operate for many small tenants. Could be offered later as a premium hosted option because the code does not change.
- **A `BYPASSRLS` runtime role for system work instead of `SECURITY DEFINER` functions**: simpler to write, but one leaked connection string would expose every tenant.
