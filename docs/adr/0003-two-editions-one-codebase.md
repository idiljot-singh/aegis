# ADR 0003: Two editions from one build

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). The plan requires two editions from one codebase but does not say how they differ in code. This record fills that gap.

## Context

AEGIS ships as a hosted service shared by many customers and as a self-hosted copy that one customer runs inside their own network. The target customer is not decided, so neither edition may be a second-class citizen. Two code paths that drift apart would double the testing and hide bugs in whichever edition gets tested less.

## Decision

In plain words: there is one program build. A single setting, `AEGIS_EDITION`, tells it which edition it is. The self-hosted edition is simply the hosted edition with exactly one customer and stricter defaults for outside connections. Customer data separation (ADR 0004) is switched on in both.

Technical detail:
- `AEGIS_EDITION` is `saas` or `self_hosted`. It is read once at start-up into the configuration struct. Missing or unknown values stop the program with a clear error.
- No Cargo feature flags or `#[cfg]` for editions. Code branches on `config.edition` only at the points listed below. A new difference needs a new row in this table.

| Behaviour | `saas` | `self_hosted` |
|---|---|---|
| Number of tenants | Many. Created by `aegis-cli tenant create` now, by a signup flow in phase 8 | Exactly one, created at install by `aegis-cli tenant create`. Creating a second one fails |
| Tenant picker after login | Shown when a user belongs to more than one tenant | Never shown |
| Row-level security | On | On (same policies, same tests) |
| Outbound calls to private, loopback or link-local addresses | Refused | Allowed only when `AEGIS_OUTBOUND_ALLOW_PRIVATE=true`. Cloud metadata addresses (`169.254.169.254`, `fd00:ec2::254`) are always refused |
| Outbound features (feeds, discovery, integrations, LLM) | Available, each enabled per tenant | All off until an admin enables each one, so an air-gapped install makes no outbound calls |
| New ATLAS release and rule set | Arrive with an AEGIS release | Arrive with an AEGIS release or offline upgrade bundle (same content) |
| Platform operator console | Yes (phase 8) | No |
| Identity provider | One issuer per deployment (ADR 0005), normally our own IdP federating customer SSO | One issuer per deployment, normally the customer's IdP |

## Consequences

Good:
- Every test runs against the same code both editions use. The cross-tenant isolation tests also protect the self-hosted edition at no extra cost.
- A self-hosted customer who later moves to the hosted service (or the reverse) needs a data export and import, not a different product.

Bad:
- The self-hosted edition carries a `tenant_id` column and RLS policies it does not strictly need. The cost is small (one indexed column per table).
- Each new edition difference must be added deliberately to the table above, which is a small process cost.

## Alternatives considered

- **Compile-time feature flags per edition**: smaller binaries, but two builds to test and sign, and a real risk that the less-tested build breaks.
- **Separate single-tenant schema without `tenant_id`**: simpler queries for self-hosted, but every query would exist twice.
- **Self-hosted as "many tenants, customer chooses"**: useful for managed service providers, but not asked for. The data model allows it later by relaxing one check.
