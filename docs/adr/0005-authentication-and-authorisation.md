# ADR 0005: Authentication and authorisation

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Built in WP 1.5. The permission table may gain rows in later phases; changing an existing row needs an ADR update.
Amended by [ADR 0018](0018-user-records-roles-and-invitations.md): open invitations are accepted at every sign-in, not only when the person has no membership.

## Context

*Authentication* answers "who is this?". *Authorisation* answers "may they do this?". AEGIS must not store passwords or build its own multi-factor login: those are hard to get right and customers want their existing single sign-on. People use the web app in a browser; scripts and AI clients (through MCP) need a non-browser way in. The plan fixes four roles: admin, security analyst, developer, auditor (read only).

## Decision

In plain words: people sign in through an outside identity provider. After that, AEGIS gives the browser a session cookie that only AEGIS can read. Scripts and AI clients use API tokens: long random secrets, shown once, that expire, and that are limited to a list of allowed actions called scopes. A token can never do more than the person who created it is allowed to do today. Every request is checked against one central table of what each role may do.

Technical detail:

**Sign-in (OIDC authorisation code flow with PKCE)**
- One OIDC issuer per deployment, configured by `AEGIS_OIDC_ISSUER`, `AEGIS_OIDC_CLIENT_ID` and `AEGIS_OIDC_CLIENT_SECRET`. AEGIS is a confidential client (it holds a secret); the browser never sees IdP tokens.
- Hosted edition: the issuer is our own IdP, which can federate each customer's SSO (Keycloak calls this identity brokering). Self-hosted: the customer's own IdP.
- `GET /api/v1/auth/login` creates a `login_attempts` row (random state, nonce, PKCE verifier, 10 minute expiry), sets a short-lived `__Host-aegis_login` cookie with the row's random ID, and redirects to the IdP.
- `GET /api/v1/auth/callback` checks the state against the row, exchanges the code with the PKCE verifier, and validates the ID token: signature against the IdP's published keys (cached, refreshed on unknown key ID), issuer, audience, expiry, issued-at, nonce. It keeps only issuer, subject, email, `email_verified` and display name, and discards the IdP tokens.
- It then calls `aegis_memberships_for_subject(issuer, subject)` (ADR 0004):
  - no membership: if an open invitation exists for the same email and `email_verified` is true, the invitation is bound to this subject; otherwise show "no access" (and audit `auth.login_denied`);
  - one membership: create a session for that tenant;
  - several: show a tenant picker, then create the session.
- Library: the `openidconnect` crate is the expected choice; the WP 1.5 builder confirms its current version and API instead of assuming.

**Sessions**
- Server-side. The cookie `__Host-aegis_session` holds 32 random bytes (base64url); the `sessions` table stores only the SHA-256 hash, the tenant, the user, a CSRF token, created, last-seen and expiry times.
- Cookie attributes: `Secure`, `HttpOnly`, `SameSite=Lax`, `Path=/`, no `Domain` (the `__Host-` prefix enforces this).
- Idle timeout 30 minutes, absolute lifetime 12 hours (both configurable). Logout deletes the row and redirects to the IdP's end-session endpoint when it advertises one.
- The role is read from the database on every request, not cached in the session, so removing a person or changing their role takes effect immediately.

**CSRF protection**
- `GET /api/v1/session` returns the current user, tenant, role and the session's CSRF token.
- Every request that changes state (`POST`, `PUT`, `PATCH`, `DELETE`) with a session cookie must send `X-CSRF-Token` matching the session, and an `Origin` header equal to `AEGIS_PUBLIC_URL`. Requests authenticated by API token are exempt because browsers never attach tokens automatically.

**API tokens**
- Format: `aegis_pat_` followed by 32 random bytes in base64url. The prefix lets secret scanners recognise leaked tokens.
- Stored as a SHA-256 hash (the token is random enough that a slow password hash adds nothing). The first 8 characters after the prefix are stored for display.
- Shown once at creation. Must have an expiry: default 90 days, maximum 365. Revocable by the creator and by admins. `last_used_at` is recorded at most once a minute.
- Owned by the user who created it. Effective rights on every request are: token scopes ∩ the owner's current role permissions. If the owner leaves the tenant, the token stops working.
- Sent as `Authorization: Bearer <token>` to the API and the MCP server.
- Tokens can never perform admin actions (`members:manage`, `tenant:configure`, `tokens:manage_all`) or create other tokens. Those need a signed-in person.

**Scopes** (the list a token may hold)
`atlas:read`, `assets:read`, `assets:write`, `assessments:read`, `assessments:run`, `controls:read`, `controls:write`, `intel:read`, `scans:import`, `reports:export`, `audit:read`.
The web app offers an "MCP read-only" preset (`atlas:read`, `assets:read`, `assessments:read`, `assessments:run`, `controls:read`, `intel:read`). Write scopes are never preselected, which keeps the MCP `register_asset` tool off by default.

**Roles and permissions** (✓ allowed, – refused)

| Permission | admin | security analyst | developer | auditor |
|---|---|---|---|---|
| `atlas:read` (browse ATLAS) | ✓ | ✓ | ✓ | ✓ |
| `assets:read` | ✓ | ✓ | ✓ | ✓ |
| `assets:write` (register, edit, link, delete assets) | ✓ | ✓ | ✓ | – |
| `assessments:read` (threat profiles, findings, history) | ✓ | ✓ | ✓ | ✓ |
| `assessments:run` | ✓ | ✓ | ✓ | – |
| `controls:read` | ✓ | ✓ | ✓ | ✓ |
| `controls:write` (status, owner, due date, evidence) | ✓ | ✓ | – | – |
| `risk:approve` (approve a risk acceptance; never one you requested) | ✓ | ✓ | – | – |
| `intel:read` | ✓ | ✓ | ✓ | ✓ |
| `intel:review` (confirm or reject technique tags) | ✓ | ✓ | – | – |
| `scans:import` | ✓ | ✓ | ✓ | – |
| `reports:export` | ✓ | ✓ | – | ✓ |
| `audit:read` | ✓ | – | – | ✓ |
| `tokens:own` (create and revoke own tokens) | ✓ | ✓ | ✓ | ✓ (read scopes only) |
| `tokens:manage_all` | ✓ | – | – | – |
| `members:manage` (invite, remove, change roles) | ✓ | – | – | – |
| `tenant:configure` (settings, LLM connection, integrations, discovery connectors) | ✓ | – | – | – |
| `assistant:use` (only when an LLM is connected) | ✓ | ✓ | ✓ | ✓ |

The WP 2.1 controls lifecycle may let developers move a control to "implemented" while analysts verify; that would add a row, not change one.

**Enforcement**
- `aegis-db` holds the role-to-permission table as one `match` over two enums (`Role`, `Permission`). There is no other copy, including in the front end, which asks `GET /api/v1/session` for the current permission list.
- Every API route and MCP tool declares exactly one required permission. A test fails if any route in the OpenAPI document has none.
- Refusals return 403 with code `forbidden` and are audited as `authz.denied`.
- A tenant always has at least one admin; the last admin cannot be removed or demoted.

## Consequences

Good:
- No passwords, MFA or password resets to build or secure. Customers keep their SSO and MFA policies.
- One permission table drives the API, the MCP server, the front end and the authorisation matrix test.
- A leaked token is limited in scope and time, and dies when its owner leaves.

Bad:
- Development needs a running IdP (Keycloak in `docker-compose`).
- One issuer per deployment means a hosted customer's own SSO must be connected through our IdP rather than directly. Per-tenant issuers can be added later without changing sessions or roles.
- Server-side sessions need a database read on every request (indexed lookup by hash, fast).
- Personal tokens break when their owner leaves; long-running integrations will want service accounts later (WP 7.1).

## Alternatives considered

- **Stateless JWT sessions in the browser**: no database read, but cannot be revoked instantly and tempt storing tokens in JavaScript-readable storage.
- **Roles managed in the IdP (group claims)**: convenient for some customers, but every IdP names groups differently. SCIM (phase 7) is the planned way to sync groups to roles.
- **Per-tenant OIDC issuers from day one**: direct SSO for every hosted customer, but more configuration, discovery and testing. Deferred until a customer needs it.
- **Unlimited, non-expiring tokens**: simpler for users, unacceptable for a security product.
