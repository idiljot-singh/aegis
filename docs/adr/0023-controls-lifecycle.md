# ADR 0023: Controls lifecycle and how it feeds the score

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Fills the gap left in [ADR 0017](0017-risk-scoring-model.md) ("WP 2.1 designs the controls lifecycle and maps its states onto these three"). Adds two rows to the permission table in [ADR 0005](0005-authentication-and-authorisation.md) (`controls:implement`, `risk:request`; the second is used by ADR 0025). Built in WP 2.3. Contract: [phase 2 handoff, Part K](../architecture/phase-2-handoff.md#part-k-controls-lifecycle).

## Context

A control is one ATLAS mitigation for one asset, for example "AML.M0015 Adversarial Input Detection for the support inbox agent". ADR 0017 lowers a technique's score when a linked mitigation is in place: half when `implemented`, a quarter when `verified`. That makes the control state the easiest number in AEGIS to game, which is the weak spot the owner named in decision 18: facts entered by hand, going stale or answered conveniently. The lifecycle has to make "in place" cost something (evidence, a second person) and has to expire what is no longer checked.

Three practical points shape it. Developers usually do the work, while security analysts sign it off (ADR 0005 already expected this). ATLAS links up to 13 mitigations to one technique, and many will not fit a given asset, so "does not apply here" must be recordable without lowering the score. And there is no background worker until phase 4, so nothing may depend on a scheduled job.

## Decision

In plain words: every mitigation that matters to an asset becomes a control the moment the asset is assessed. A developer can start it and mark it done, but only with evidence attached. A different person (an analyst or admin) verifies it. A verification is good for a year by default, then counts only as "implemented" again until someone re-checks it. "Does not apply" needs a written reason and never lowers the score. Any change that moves the score re-runs the assessment straight away, so the heatmap and dashboard are always current.

Technical detail:

**States and their effect on the score**

| State | Meaning | Engine `ControlState` (ADR 0017) |
|---|---|---|
| `open` | Nobody has started it (created by the assessment) | `not_recorded` |
| `in_progress` | Someone is working on it | `not_recorded` |
| `implemented` | In place, with at least one evidence item | `implemented` (F = 2) |
| `verified` | Checked by a second person, with evidence, within `verification_valid_days` | `verified` (F = 1) |
| `verified`, older than `verification_valid_days` | Verification has aged out ("re-verify due") | `implemented` (F = 2) |
| `not_applicable` | The mitigation does not fit this asset; reason required | `not_recorded` |

`verification_valid_days` is a tenant setting, default 365, bounds 30 to 730. The mapping is computed when control states are built for an assessment (handoff K4), so ageing needs no job: the next profile read sees `controls_changed` and the next run uses the lower factor.

**Who may do what**

| Transition | Permission | Extra rule |
|---|---|---|
| `open` → `in_progress`, `in_progress` → `open` | `controls:implement` | — |
| `open` or `in_progress` → `implemented` | `controls:implement` | at least one live evidence item |
| `implemented` → `verified`, `verified` → `verified` (re-verify) | `controls:write` | live evidence; verifier is not the person who set `implemented` |
| any → `not_applicable` | `controls:write` | `note` of 20 to 2,000 characters |
| `not_applicable`, `implemented` or `verified` → `open` (reopen) | `controls:write` | `note` of 20 to 2,000 characters |
| owner, due date, note | `controls:write` | — |

New permission `controls:implement`: admin ✓, security analyst ✓, developer ✓, auditor –; also a token scope. `controls:write` keeps its ADR 0005 row. Evidence rules are in ADR 0024.

**Creation and relevance.** `run_assessment` inserts an `open` control for every ATLAS mitigation linked to any technique in the new profile (applies or undetermined) that has none yet, and sets `relevant` on all the asset's controls (true when linked to a technique in the latest profile). Controls are never deleted; an irrelevant one is shown as "no longer needed".

**Re-assessment on change.** When a control change alters the engine state of that control (for example `in_progress` → `implemented`, or a reopen of a verified one), the same transaction runs `run_assessment(asset, trigger = 'control_change')`. Changes that do not move the engine state (owner, due date, `not_applicable`) do not.

**Reproducibility.** The `ControlStates` map passed to the engine is stored on the assessment (`assessments.control_states`), so a stored assessment still re-runs to the same `output_sha256` (phase 1 handoff A10 item 5). `get_profile` adds the stale reason `controls_changed` when the map built now differs from the stored one.

## Consequences

Good:
- Lowering a score needs evidence, and the bigger reduction needs a second person.
- Verification goes stale on its own, without a scheduler.
- The heatmap and trends move the moment a control changes, which the phase 2 exit test needs.
- "Not applicable" shrinks long mitigation lists without hiding risk.

Bad:
- A tenant with only one person holding `controls:write` cannot verify anything they implemented themselves. That is intended; owner question 1 in the WP 2.1 report.
- Every engine-relevant control change costs one assessment run (milliseconds, plus a snapshot row).
- Controls exist for undetermined techniques too, so lists are longer; the fix-first ranking (ADR 0026) is how people cope with that.

## Alternatives considered

- **Controls created only when someone edits one**: fewer rows, but every list and count needs a merge of real and "virtual" rows. Rejected for simpler queries.
- **Let `not_applicable` lower the score**: tempting, and exactly the convenient answer decision 18 warns about.
- **Evidence optional for `implemented`**: faster to use, but then half the score can be removed with one click.
- **A scheduled job that downgrades aged verifications**: needs the phase 4 worker; computing at read time gives the same result now.
