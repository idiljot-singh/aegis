# ADR 0026: Go/no-go summary and "fix these controls first" ranking

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Answers owner decision 19 (2026-11-18). Builds on [ADR 0017](0017-risk-scoring-model.md) and [ADR 0022](0022-technique-family-counted-once.md) without changing them: the stored score, `SCORING_VERSION` and assessment output stay as they are. Uses acceptances from [ADR 0025](0025-risk-acceptance-per-technique.md) and fact age from [ADR 0027](0027-fact-age-and-clearing-facts.md). Contract: [phase 2 handoff, Part S](../architecture/phase-2-handoff.md#part-s-review-layer-decision-fix-first-list-facts-to-re-check).

## Context

The reference agents get between 27 and 92 techniques each. A list that long, sorted by ID, does not tell anyone what to do on Monday. The owner asked for two things on top of the threat profile: a short ranked list of controls to fix first, and a go/no-go summary. Both must be as checkable as the engine: fixed formulas, integers, no model, and every number traceable to the profile.

## Decision

In plain words: for each asset, AEGIS answers one question first: "may this go live as it is?" The answer is **no-go** when any technique that applies scores in the critical band (40 or more) and nobody has formally accepted that risk. It is **go with conditions** when there is no open blocker but something still needs attention: accepted blockers, a question that could reveal a blocker, an assumed data sensitivity, a profile that is out of date, or facts nobody has re-checked for too long. Otherwise it is **go**. Each answer lists its reasons.

Next to it, AEGIS lists the controls that would do the most good, in a fixed order: first those that would remove the most blockers, then those that would lower the score the most, then those that cover the most techniques. The number shown for each is exactly what the score would drop by if that control alone were implemented.

Technical detail (pure functions in `aegis-engine`, module `review`, with `REVIEW_VERSION = 1`; any change to a threshold, order or formula raises it and needs an ADR):

**Inputs.** The latest stored `Assessment` of the asset; current control statuses for the asset (only `implemented`, `verified`, `not_applicable` matter here); active risk acceptances (technique IDs); the profile's `stale_reasons`; the ages of the facts read by the assessment (ADR 0027); `today` (a date given by the caller; the engine still has no clock); the tenant's `fact_review_days`; the ATLAS `mitigates` links of the assessment's release.

Notation for one asset: `T` = techniques in the profile with status `applies`; for `t` in `T`: `I(t)` its inherent score, `f(t)` its stored defence factor, `R(t)` its stored residual, `fam(t)` its family (ADR 0022). `B` = 40, the lower edge of the critical band.

**Verdict**

1. No assessment: `not_assessed`.
2. Blockers `K = { t in T : R(t) >= B }`. Unaccepted blockers `K_u` = those without an active acceptance.
3. `no_go` if `K_u` is not empty. Reasons: one `blocker` per technique in `K_u` (technique, residual; screens link it to the technique's rules).
4. Otherwise `conditional` if any of these holds, each giving a reason in this order:
   - `accepted_blocker`: a technique in `K` (acceptance ID, expiry date);
   - `possible_blocker`: an `undetermined` technique with `R >= B` (technique, residual; screens link it to the profile questions that would settle it);
   - `assumed_sensitivity`: the score assumed `data_sensitivity`;
   - `stale_profile`: `stale_reasons` is not empty (the reasons);
   - `rules_unsigned`: the assessment used an unsigned rule set;
   - `stale_facts`: at least one fact read by the assessment is older than `fact_review_days` (count, oldest age in days).
5. Otherwise `go`.

Only the critical band blocks. A profile with many `high` techniques can be `go`; the fix list and the score still show them. The label in every screen and report is "Go", "Go with conditions" or "No-go" followed by "based on rule set <id> <version>, not a guarantee".

**Fix-first ranking for one asset**

Candidates: each ATLAS mitigation `m` linked to at least one `t` in `T`, whose control for this asset is not `implemented`, `verified` or `not_applicable`.

For a candidate `m`:
- `f'(t) = min(f(t), 2)` if `m` mitigates `t`, else `f(t)`; `R'(t) = ceil(I(t) × f'(t) / 4)`, computed as `(I × f' + 3) / 4`.
- `score(R) = Σ over families φ of max { R(t) : t in T, fam(t) = φ }` (the ADR 0022 total).
- `gain(m) = score(R) − score(R')`.
- `blockers_cleared(m) = |{ t in T : R(t) >= B and R'(t) < B }|` (accepted or not; acceptance is temporary).
- `covers(m) = |{ t in T : m mitigates t }|`.

Order: `blockers_cleared` descending, then `gain` descending, then `covers` descending, then mitigation ID ascending. Each entry shows `m`, the four numbers, and for each covered technique `R(t) → R'(t)`.

**Organisation ranking.** For each mitigation, sum `blockers_cleared`, `gain` and `covers` over all live assets' latest assessments where it is a candidate, and count those assets. Same order, with the asset count as the last tie-breaker before the ID.

**Technique order** (for every long list: profile, report, MCP later): `applies` before `undetermined`; then `R` descending; then technique ID ascending. Screens also offer grouping by tactic (matrix order) and by family. The stored output keeps its ID order.

Limits stated on screen: the gain is for one control on its own. Gains do not add up, because a technique's factor uses only its best control (ADR 0017); the list is recomputed after every change. Undetermined techniques are not ranked: answering their questions comes first, and the profile lists those questions.

## Consequences

Good:
- An owner sees one word and a short list instead of 27 to 92 rows.
- Every number can be rechecked from the profile with a pencil.
- Nothing is stored, so changing a threshold later changes no history; `REVIEW_VERSION` is printed on reports.

Bad:
- The 40 threshold inherits the rule set's severities; a wrong severity moves a technique in or out of "blocker".
- One-step gains can understate two controls that only together matter.
- With `data_sensitivity` unanswered, many techniques reach 40 and the asset is no-go until the question is answered. That is intended (ADR 0017).

## Alternatives considered

- **Verdict from the rating alone** (`critical` means no-go): ignores acceptances, open questions and stale data, which is what decision 18 is about.
- **A weighted 0 to 100 readiness score**: hides why; the owner asked for explainable.
- **Rank by summed inherent score of covered techniques**: ignores controls already in place and the family rule, so it double-counts.
- **Optimal set of controls (best k together)**: a combinatorial search that people cannot recheck by hand.
- **Ask an LLM to prioritise**: excluded by ADR 0006 and by the brief.
