# Planned data model

This page shows the main tables AEGIS will store and how they relate, grouped by module.

> **Status: phase 1 tables designed (WP 1.1), not built.** The exact DDL, grants and row-level security policies for phase 1 are in the [phase 1 handoff, Part B](phase-1-handoff.md#part-b-aegis-db-wp-14-builder-b); builder B creates them in WP 1.4. Tables for phases 2 to 7 are still the outline from [the plan, section 4](../PLAN.md) adjusted by the decision records, and each later phase's Architect fixes their schema. Their names may change.

## Per tenant or global

[ADR 0004](../adr/0004-tenancy-and-row-level-security.md) sorts tables into four kinds. Where the plan says "all main tables carry `tenant_id`", ADR 0004 is newer and is followed here.

| Kind | Meaning | Tables |
|---|---|---|
| **Per tenant** | Carries `tenant_id`. The database hides other tenants' rows (row-level security). | everything not listed below |
| **Global** | Product content shared by all tenants. No `tenant_id`. Read-only for the running programs; written only by `aegis-cli migrate` | `atlas_versions`, `atlas_tactics`, `atlas_techniques`, `atlas_mitigations`, `atlas_mitigation_links`, `atlas_case_studies`, `rule_sets`, `signoffs`, migration bookkeeping (phase 1); later `crosswalk_entries`, `detections`, `courses`, `lessons`, `quizzes`. ATLAS entities and software are not stored until a feature reads them |
| **System** | Not visible to the running programs at all; reached only through a few reviewed database functions | `jobs` ([ADR 0014](../adr/0014-postgres-as-the-only-state-store.md)), created when the worker arrives (not in phase 1) |
| **Pre-sign-in** | Holds only random values for sign-ins in progress, no tenant data | `login_attempts` ([ADR 0005](../adr/0005-authentication-and-authorisation.md)) |

Phase 1 per-tenant tables: `tenants` (isolated by its own `id`), `users`, `invitations`, `sessions`, `api_tokens`, `assets`, `asset_attributes`, `asset_links`, `assessments`, `assessment_findings`, `assessment_snapshots`, `audit_log`.

Every link between two per-tenant tables also carries `tenant_id` (a composite foreign key), because PostgreSQL checks foreign keys without row-level security: a plain key could otherwise point at another tenant's row.

Undecided: whether `intel_sources` and `intel_items` (public threat intelligence) are global is decided in phase 4. Tenant-specific tags and matches are per tenant either way.

Why product content is global: the ATLAS data, the signed rule set, crosswalks, detection guidance and training content are the same for every customer. Copying them per tenant would add nothing and could let copies drift.

Tables added by the decision records that are not in the plan's list: `sessions`, `login_attempts` (ADR 0005), `invitations` ([ADR 0018](../adr/0018-user-records-roles-and-invitations.md)), `atlas_mitigation_links` (the `mitigates` relationship), `jobs` (ADR 0014). The plan's `memberships(role)` is not a separate table: ADR 0018 stores the role on the per-tenant `users` row.

## Diagrams

Mermaid entity diagrams cannot draw groups, so there is one diagram per module. `||--o{` reads "one to many". Tables marked **G** are global; all others are per tenant. Only key relationships are drawn, not columns.

### Tenancy, people and access (phase 1)

```mermaid
erDiagram
    tenants ||--o{ users : "members (role on the row)"
    tenants ||--o{ invitations : "invites"
    invitations |o--o| users : "accepted as"
    users ||--o{ api_tokens : "owns"
    users ||--o{ sessions : "signed in as"
    tenants ||--o{ audit_log : "records"
    tenants ||--o{ llm_connections : "configures (phase 6)"
```

A person who works for two tenants has one `users` row in each; there is no global list of people ([ADR 0018](../adr/0018-user-records-roles-and-invitations.md)). Rows are created only when an invitation is accepted at sign-in. Removing a user deletes their sessions and tokens.

### Inventory and assessment (phase 1)

```mermaid
erDiagram
    assets ||--o{ asset_attributes : "facts (with provenance)"
    assets ||--o{ asset_links : "from"
    assets ||--o{ asset_links : "to"
    assets ||--o{ assessments : "assessed in"
    assessments ||--o{ assessment_findings : "produces"
    assessments ||--o{ assessment_snapshots : "triggers tenant-wide snapshot"
    rule_sets ||--o{ assessments : "G: bundle used"
    atlas_versions ||--o{ assessments : "G: release used"
    atlas_techniques ||--o{ assessment_findings : "G: technique"
    rule_sets ||--o| signoffs : "G: approved by owner"
```

- An asset is soft-deleted (`deleted_at`), so its past assessments stay readable. Its links are removed.
- An assessment stores the exact input graph and engine output with their SHA-256 hashes, and can be re-run to prove the same result. Assessments, findings and snapshots are append-only.
- `assessment_findings` holds one row per (technique, rule) for queries; the evidence lives once in the stored output ([ADR 0019](../adr/0019-rule-evaluation-clarifications.md)).
- A snapshot is the tenant-wide summary after each assessment run: assets, totals, ratings and counts per technique, for trend charts in phase 2.
- `rule_sets` is keyed by bundle fingerprint, not version.

### ATLAS content (phase 0 loader, phase 1 tables, all global)

```mermaid
erDiagram
    atlas_versions ||--o{ atlas_tactics : "contains"
    atlas_versions ||--o{ atlas_techniques : "contains"
    atlas_versions ||--o{ atlas_mitigations : "contains"
    atlas_versions ||--o{ atlas_case_studies : "contains"
    atlas_techniques }o--o{ atlas_tactics : "achieves"
    atlas_mitigations ||--o{ atlas_mitigation_links : "mitigates"
    atlas_techniques ||--o{ atlas_mitigation_links : "mitigated by"
    atlas_techniques |o--o{ atlas_techniques : "parent of"
    atlas_versions ||--o{ atlas_mitigation_links : "contains"
```

Rows are keyed by (release, ID), so several releases live side by side and old assessments stay reproducible ([ADR 0007](../adr/0007-atlas-releases-and-id-changes.md)).

### Controls, evidence and compliance (phase 2)

```mermaid
erDiagram
    assets ||--o{ controls : "has"
    atlas_mitigations ||--o{ controls : "G: which defence"
    controls ||--o{ evidence : "proved by (files in object storage)"
    controls ||--o{ risk_acceptances : "accepted until expiry"
    crosswalk_entries }o--|| atlas_techniques : "G: maps to other frameworks"
```

### Threat intelligence and detection (phase 4)

```mermaid
erDiagram
    intel_sources ||--o{ intel_items : "publishes (global or per tenant: phase 4)"
    intel_items ||--o{ intel_technique_tags : "tagged (status: suggested, accepted, rejected)"
    intel_items ||--o{ intel_matches : "affects"
    assets ||--o{ intel_matches : "matched"
    intel_matches ||--o{ alerts : "raises"
    alert_channels ||--o{ alerts : "delivered by"
    detections }o--|| atlas_techniques : "G: guidance per technique"
```

The tag status values shown are illustrative; phase 4 fixes them.

### Validation and discovery (phase 5)

```mermaid
erDiagram
    scan_runs ||--o{ scan_findings : "finds"
    redteam_runs ||--o{ redteam_results : "reports"
    redteam_results }o--o{ controls : "verifies or fails"
    discovery_connectors ||--o{ discovered_assets : "proposes (new, confirmed, ignored)"
    discovered_assets |o--o| assets : "becomes, once confirmed"
```

### Training and assistant (phase 6)

```mermaid
erDiagram
    courses ||--o{ lessons : "G"
    courses ||--o{ quizzes : "G"
    users ||--o{ enrolments : "enrols"
    courses ||--o{ enrolments : ""
    users ||--o{ quiz_attempts : "attempts"
    quizzes ||--o{ quiz_attempts : ""
    users ||--o{ assistant_conversations : "asks"
```

### Integrations (phase 7)

```mermaid
erDiagram
    integrations ||--o{ integration_links : "ticket for"
    controls ||--o{ integration_links : "linked to ticket"
```

## Rules that apply to every per-tenant table

From ADR 0004 and ADR 0013:
- `tenant_id` is required and defaults to the tenant set for the current database transaction. If no tenant is set, reads return nothing and writes fail.
- Row-level security is switched on and forced, even for the table owner.
- Indexes used by tenant queries start with `tenant_id`.
- Another tenant's record is answered with "not found", never "forbidden", so its existence is not revealed.
- `audit_log`, `assessments`, `assessment_findings` and `assessment_snapshots` accept inserts and reads only; a database trigger blocks edits, deletes and truncation. `audit_log` also holds sign-in refusals for people with no tenant (tenant ID empty), which only operators can read.
- Every link to another per-tenant row includes `tenant_id`.
- Stored secrets (LLM keys, integration credentials) are encrypted and never returned by the API.

A CI test checks after every migration that each per-tenant table has row-level security and a policy, and that every table without `tenant_id` is in the global, system or pre-sign-in list.
