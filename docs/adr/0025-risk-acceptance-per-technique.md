# ADR 0025: Risk acceptance per asset and technique, with expiry computed when read

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Deviates from the plan's `risk_acceptances(control, reason, approver, expires)`. Uses `risk:approve` from [ADR 0005](0005-authentication-and-authorisation.md) and adds `risk:request` (row listed in [ADR 0023](0023-controls-lifecycle.md)). Contract: [phase 2 handoff, Part R](../architecture/phase-2-handoff.md#part-r-risk-acceptance-wp-23b).

## Context

A risk acceptance says "we know this is exposed, we accept it until a date, and this person approved it". The plan attaches it to a control. Two facts from the pinned ATLAS release (2026.10) make that the wrong unit:
- 53 of the 221 techniques have no ATLAS mitigation at all, so they have no control to accept.
- One technique can have up to 13 mitigations. Accepting one of them says nothing about the risk; accepting all 13 is busywork.

The thing a reviewer or an auditor accepts is the exposure: "technique X on agent Y". That is also what the go/no-go summary (ADR 0026) must check.

The plan also asks for automatic reopening and a reminder on expiry, but there is no background worker until phase 4.

## Decision

In plain words: a risk acceptance names an asset and a technique, a reason and an end date (at most a year away). Someone asks for it; a different person with approval rights approves or rejects it. It is active from approval to the end of its end date. Nothing has to run at midnight: AEGIS works out "expired" whenever it reads the record, so an expired acceptance immediately counts as open again everywhere. Acceptances never lower the score; they only change the go/no-go summary from "no-go" to "go with conditions".

Technical detail:
- Table `risk_acceptances` (handoff Part M): `asset_id`, `technique_id`, `reason` (20 to 2,000 characters), `expires_on` (date, from tomorrow to 365 days after the request), `status` stored as `requested`, `approved`, `rejected` or `revoked`; requester, decider, revoker with times and notes.
- Effective status, computed on read (UTC dates): `active` when `approved` and `expires_on >= current_date`; `expired` when `approved` and `expires_on < current_date`; otherwise the stored status. `expiring_soon` is true when active and `expires_on <= current_date + 14`.
- The technique must be in the asset's latest profile (applies or undetermined) when requested. At most one `requested` row per (asset, technique) (partial unique index); a new request while one is active is `409 already_active`. Renewal is a new request.
- **Four eyes**: the approver must not be the requester, checked in the API (`409 self_approval`) and by a table `CHECK`. Requests, approvals, rejections and revocations need a signed-in person: `risk:request` and `risk:approve` are not token scopes.
- `risk:request`: admin, security analyst, developer. `risk:approve`: admin, security analyst (unchanged). Revoke: `risk:approve`, or the requester while still `requested`.
- **Reminders** in phase 2 are in the app: the dashboard and the exceptions register list acceptances expiring within 14 days and those expired in the last 30. Email and chat reminders arrive with the alert channels (phase 4) and integrations (phase 7). The audit action `risk.expire` is reserved for the phase 4 worker, which writes it once per expired acceptance.
- Acceptances do not enter the score (ADR 0017 is unchanged).

## Consequences

Good:
- Every exposure can be accepted, including the 53 techniques with no mitigation.
- Expiry is exact to the day with no scheduler, and cannot be missed by a stopped job.
- One record per decision keeps the exceptions register short and readable for auditors.

Bad:
- Different from the plan's wording; documentation and the data model page must follow this record.
- No email reminder until phase 4. Owner question 4 in the WP 2.1 report.
- A tenant with one approver cannot approve that person's own requests.

## Alternatives considered

- **Per control, as planned**: fails for techniques with no mitigation and multiplies records for techniques with many.
- **Per asset (accept everything on an agent)**: too coarse to audit.
- **A control state `risk_accepted`**: mixes two lifecycles in one column and still needs a control to exist.
- **Expire with a nightly job**: needs the phase 4 worker and can silently stop.
