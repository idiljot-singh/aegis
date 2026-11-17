# ADR 0018: Where a user's role is stored, and how people join a tenant

## Status

Accepted 2026-11-17 after owner answers on scoring, unknown sensitivity, undetermined findings and deletion. Proposed 2026-11-16 (Architect, WP 1.1). Settles the open point recorded in `STATUS.md` (the plan has `memberships(role)`, [ADR 0004](0004-tenancy-and-row-level-security.md) implies one role on the user record). Amends ADR 0004 (adds two functions to the list of pre-tenant lookups) and [ADR 0005](0005-authentication-and-authorisation.md) (when an invitation is accepted). Built in WP 1.4 and WP 1.5.

## Context

A person signs in through the identity provider and is known by (issuer, subject). In the hosted edition the same person may work for two customers, for example a consultant. ADR 0004 says they have "one user record per tenant they belong to, with exactly one role in that tenant". The plan instead lists a `users` table and a separate `memberships(role)` table, which reads like one global person record plus a link per tenant.

The difference matters for isolation. A global person table has no `tenant_id`, so row-level security cannot hide it: names and email addresses of every customer's staff would sit in a table the running program can read in full. One forgotten filter would leak them.

ADR 0005 also says an open invitation is accepted only when the person has no membership at all. That means someone already in tenant A could never accept an invitation to tenant B, which is a mistake.

## Decision

In plain words: there is no global list of people. Each tenant has its own `users` table rows, and the role sits on that row. A person who belongs to two tenants has two separate rows that know nothing about each other. People join a tenant only by accepting an invitation, which happens automatically at sign-in when the identity provider confirms they own the invited email address. The very first admin of a new tenant is invited by the operator's command-line tool.

Technical detail:

**Tables** (full DDL in the [phase 1 handoff](../architecture/phase-1-handoff.md), Part B)
- `users`: tenant-scoped, one row per (tenant, issuer, subject), with `role` in `admin`, `security_analyst`, `developer`, `auditor`. Unique on `(tenant_id, oidc_issuer, oidc_subject)`. This row *is* the membership; the plan's `memberships(role)` is realised as `users.role`. There is no `memberships` table.
- `invitations`: tenant-scoped, (email, role, expiry, who invited, accepted or revoked). At most one open invitation per (tenant, lower-cased email).
- `aegis_app` has no `INSERT` on `users`. The only way a row is created is the function below, so the running program cannot make someone a member without an invitation.

**Joining**
1. An admin creates an invitation (`member.invite`), or `aegis-cli tenant create --admin-email` creates the first one for a new tenant.
2. At every sign-in, after the ID token is validated and *before* memberships are listed, the API calls `aegis_accept_invitations(issuer, subject, email, email_verified, display_name)`. It accepts every open, unexpired invitation for that email in any tenant where this (issuer, subject) is not yet a user, creates the `users` row with the invited role, marks the invitation accepted, and writes `member.join` into that tenant's audit log. It does nothing when `email_verified` is false. This replaces ADR 0005's "only when there is no membership".
3. The API then calls `aegis_memberships_for_subject(issuer, subject)` as before: none gives "no access", one gives a session, several give the tenant picker.

**Two functions added to ADR 0004's list of pre-tenant lookups** (same rules: `SECURITY DEFINER`, owned by `aegis_owner`, `SET search_path = pg_catalog, public`, `EXECUTE` only for `aegis_app`, minimum output):
- `aegis_accept_invitations(...)` as above, returning the number accepted.
- `aegis_record_login_denied(...)`: writes `auth.login_denied` for a person who has no membership. Such an entry belongs to no tenant, so it is stored in `audit_log` with `tenant_id` NULL, which `aegis_app` can never read back (row-level security) and operators read with the owner role. A `CHECK` allows NULL `tenant_id` only for this one action.

**Changing and removing**
- Role changes (`member.role_change`) and removal (`member.remove`) need `members:manage`. Removing a user deletes their sessions and API tokens in the same transaction (foreign keys with `ON DELETE CASCADE`), so access ends at once.
- The last admin of a tenant cannot be demoted or removed: the operation locks the tenant's admin rows (`SELECT ... FOR UPDATE`) and refuses with `409 last_admin` if none would remain.
- A removed person can be invited again; they get a new user row.

**Email and name**
- Copied from the ID token at each sign-in into every one of the person's user rows the session is for (only the chosen tenant's row is updated, inside that tenant's transaction). AEGIS does not keep a history of IdP profile changes beyond the audit log.

## Consequences

Good:
- Personal data of each customer's staff is protected by the same row-level security as everything else. There is no table of everyone.
- The role is read from the same row that identifies the person in that tenant, so ADR 0005's "role read from the database on every request" is one indexed lookup.
- The running program cannot create members by itself; membership always traces to an invitation and an audit entry.
- A person can join a second tenant.

Bad:
- A person in two tenants has two rows; their display name may differ between tenants until their next sign-in to each. Acceptable.
- The two new `SECURITY DEFINER` functions are more code that crosses tenants by design. Each is small and covered by the cross-tenant tests.
- Login-denied events for unknown people are visible only to operators, not to any customer. That is correct, since no customer owns them.

## Alternatives considered

- **Global `users` plus tenant-scoped `memberships(role)`** (the plan's reading): one row per person, but that row is readable across tenants by the running program and holds personal data. Rejected for isolation.
- **Global `users` reachable only through `SECURITY DEFINER` functions**: protects it, but every screen that shows a name would need a definer function. Too many cross-tenant doors.
- **Roles from IdP group claims**: rejected in ADR 0005; SCIM in phase 7 will write the same `users.role`.
- **Invitation links with a secret token in the email instead of email matching**: works without `email_verified`, but means AEGIS sends email in phase 1 and the link can be forwarded. Email matching on a verified address needs no mail system; a link flow can be added later as a second way in.
