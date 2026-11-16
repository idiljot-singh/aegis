# Planned data model

This page shows the main tables AEGIS will store and how they relate, grouped by module.

> **Status: planned, not built.** No database tables exist yet. This is the outline from [the plan, section 4](../PLAN.md) adjusted by the decision records. The exact schema (columns, types, keys, indexes, row-level security policies) is fixed in WP 1.1 for phase 1 tables, and by each later phase's Architect for its own tables. Table names may change.

## Per tenant or global

[ADR 0004](../adr/0004-tenancy-and-row-level-security.md) sorts tables into four kinds. Where the plan says "all main tables carry `tenant_id`", ADR 0004 is newer and is followed here.

| Kind | Meaning | Tables |
|---|---|---|
| **Per tenant** | Carries `tenant_id`. The database hides other tenants' rows (row-level security). | everything not listed below |
| **Global** | Product content shared by all tenants. No `tenant_id`. Read-only for the running programs; written only by `aegis-cli migrate` | `atlas_versions`, `atlas_tactics`, `atlas_techniques`, `atlas_mitigations`, `atlas_case_studies` (and any other ATLAS object tables), `rule_sets`, `signoffs`, `crosswalk_entries`, `detections`, `courses`, `lessons`, `quizzes`, migration bookkeeping |
| **System** | Not visible to the running programs at all; reached only through a few reviewed database functions | `jobs` ([ADR 0014](../adr/0014-postgres-as-the-only-state-store.md)) |
| **Pre-sign-in** | Holds only random values for sign-ins in progress, no tenant data | `login_attempts` ([ADR 0005](../adr/0005-authentication-and-authorisation.md)) |

Undecided: whether `intel_sources` and `intel_items` (public threat intelligence) are global is decided in phase 4. Tenant-specific tags and matches are per tenant either way.

Why product content is global: the ATLAS data, the signed rule set, crosswalks, detection guidance and training content are the same for every customer. Copying them per tenant would add nothing and could let copies drift.

Tables added by the decision records that are not in the plan's list: `sessions`, `login_attempts` (ADR 0005), `jobs` (ADR 0014). ADR 0005 also mentions invitations; the table name is set in WP 1.1.

## Diagrams

Mermaid entity diagrams cannot draw groups, so there is one diagram per module. `||--o{` reads "one to many". Tables marked **G** are global; all others are per tenant. Only key relationships are drawn, not columns.

### Tenancy, people and access (phase 1)

```mermaid
erDiagram
    tenants ||--o{ users : "has"
    users ||--o{ memberships : "role in tenant"
    tenants ||--o{ memberships : ""
    users ||--o{ api_tokens : "owns"
    users ||--o{ sessions : "signed in as"
    tenants ||--o{ audit_log : "records"
    tenants ||--o{ llm_connections : "configures (phase 6)"
```

Note: the plan lists `users` and `memberships(role)`. ADR 0004 says a person has "one user record per tenant, with exactly one role in that tenant", which could place the role on the user record instead. WP 1.1 settles which.

### Inventory and assessment (phase 1)

```mermaid
erDiagram
    assets ||--o{ asset_attributes : "facts (with provenance)"
    assets ||--o{ asset_links : "from"
    assets ||--o{ asset_links : "to"
    assets ||--o{ assessments : "assessed in"
    assessments ||--o{ assessment_findings : "produces"
    assessments ||--o{ assessment_snapshots : "coverage at a point in time"
    rule_sets ||--o{ assessments : "G: version used"
    atlas_versions ||--o{ assessments : "G: release used"
    atlas_techniques ||--o{ assessment_findings : "G: technique"
    rule_sets ||--o{ signoffs : "G: approved by owner"
```

### ATLAS content (phase 0 loader, phase 1 tables, all global)

```mermaid
erDiagram
    atlas_versions ||--o{ atlas_tactics : "contains"
    atlas_versions ||--o{ atlas_techniques : "contains"
    atlas_versions ||--o{ atlas_mitigations : "contains"
    atlas_versions ||--o{ atlas_case_studies : "contains"
    atlas_techniques }o--o{ atlas_tactics : "achieves"
    atlas_mitigations }o--o{ atlas_techniques : "mitigates"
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
- `audit_log` accepts inserts and reads only; a database trigger blocks edits and deletes.
- Stored secrets (LLM keys, integration credentials) are encrypted and never returned by the API.

A CI test checks after every migration that each per-tenant table has row-level security and a policy, and that every table without `tenant_id` is in the global, system or pre-sign-in list.
