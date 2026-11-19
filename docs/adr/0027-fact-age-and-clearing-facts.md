# ADR 0027: Fact age, re-confirmation, and the facts that keep techniques off a profile

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Answers the first half of owner decision 18 (2026-11-18). Adds two columns to `asset_attributes` and one tenant setting; the engine input and output formats do not change. Contract: [phase 2 handoff, Part S](../architecture/phase-2-handoff.md#part-s-review-layer-decision-fix-first-list-facts-to-re-check).

## Context

The rules are only as good as the facts typed into the inventory. Two failure modes were named: facts go stale (the agent gained a tool six months ago) and facts are answered conveniently ("reads untrusted input: no"). AEGIS already stores where each fact came from (`source`: manual, scan, discovery, import, mcp, api), who set it and when. It does not show any of that in a way that prompts a second look, and it has no way to say "still true" without changing the value.

A convenient answer is dangerous only when it removes risk. The stored evaluation trace (ADR 0019) already records, for every rule that came out false, which facts it tested and what they were. So AEGIS can name the answers that are keeping techniques off the profile.

## Decision

In plain words: every fact shows its age, and anyone who may edit an asset can confirm "still true" without changing it. Facts older than the tenant's review period (default 180 days) are flagged, and an asset with such facts cannot get a plain "go" (ADR 0026). Each profile also lists "answers that keep techniques off this profile": every fact that pushed a rule towards "does not apply", with how many techniques it kept off, who entered it and when. These are the answers worth a second look.

Technical detail:
- `asset_attributes` gains `confirmed_at timestamptz NULL` and `confirmed_by_user_id uuid NULL`. A value change clears both. **Age** = `today − date(coalesce(confirmed_at, set_at))` in days. **Stale** = age > `tenants.fact_review_days` (default 180, bounds 30 to 730).
- `POST /api/v1/assets/{id}/attributes/confirm` with `{ names: [..] }` or `{ all: true }` sets `confirmed_at = now()` for those facts; audited `asset.confirm` with the names. Confirmation does not change the engine input (`set_at` stays the last value change), so it never makes a profile stale.
- The facts considered for an asset are those of every asset in its latest assessment's `input_graph` (the asset and its two-step neighbourhood), read from the current rows.
- **Clearing facts** (pure function `review::clearing_facts(&Assessment, &Bundle)`): for each rule evaluation with `result: false`, take every evidence entry with `node: attr` and an actual value present. Let `n` be the number of `not` steps in its `path`. The entry *pushes towards false* when `(n` even and `result: false)` or `(n` odd and `result: true)`. Each such entry names a fact (`subject`, `attribute`) and the rule's techniques. For `effective_capabilities`, the entry names the `capabilities` fact of each listed source that had one. Facts are merged across rules; the list is sorted by number of techniques kept off (descending), then subject, then attribute. Each item carries value, provenance, age and the rules.
- This is a deliberate over-approximation: it lists every fact that pointed towards "no", even where another fact alone would also have settled the rule. It never misses one. Absent links (`linked_count: 0`) are not facts and are not listed.

## Consequences

Good:
- Stale and convenient answers become visible exactly where they matter, with no change to the engine, its hashes or the golden tests.
- "Confirm all still true" is one click, so the review period is cheap to honour, and the audit log records who confirmed.
- Provenance (manual against scanned) is shown next to each clearing fact, which is where config import (ADR 0030) adds the most value.

Bad:
- Confirmation is self-declared; it records a person's claim, not proof. Proof comes from imports and scans.
- The over-approximation can list facts that, alone, would not flip a rule.
- A periodic "confirm all" can become a habit. The audit trail shows it; nothing prevents it.

## Alternatives considered

- **Expire stale facts** (treat them as missing so rules go undetermined): forceful, but changes the engine input with time and makes profiles churn on a calendar.
- **Second-person approval for every risk-lowering answer**: strong, but heavy for small teams; kept for controls (ADR 0023), where the score effect is direct.
- **Exact counterfactual search** (re-run the engine with each fact flipped): precise, but costs one engine run per fact per asset and is harder to explain than the trace rule above.
