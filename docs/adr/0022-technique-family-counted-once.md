# ADR 0022: A technique family counts once in an asset's score

## Status

Accepted 2026-11-17 (owner decision during the WP 1.2 review). Amends the "Per asset" part of [ADR 0017](0017-risk-scoring-model.md). Everything else in ADR 0017 stands. `SCORING_VERSION` stays 1, because no assessment has been scored yet.

## Context

ATLAS techniques have narrower sub-techniques, for example LLM Prompt Injection (`AML.T0051`) and Indirect (`AML.T0051.001`). Many rules in rule set 1.0.0 name both, because both are true. Under ADR 0017 each one added its own score to the asset total, so one weakness was counted two to four times. Reference agent RA-1 scored 1,041, which tells an owner very little.

## Decision

In plain words: a technique and its sub-techniques are one family, and each family adds only its worst score to the asset's total. Every technique is still listed in the profile with its own score and reasons. Only the total changes.

Technical detail:

- Family = the parent technique ID: `AML.T0051.001` belongs to family `AML.T0051`. A parent technique with no sub-techniques is a family of one.
- Per family: `A` = the highest residual score `R` among its techniques with status `applies` (0 if none); `U` = the highest `R` among its `undetermined` techniques (0 if none).
- `score` = sum of `A` over all families.
- `potential` = sum of `max(0, U − A)` over all families. This is how much the total could still rise if the open questions are answered unfavourably, and it is never added into `score`.
- `rating` and `potential_rating` are unchanged: they come from the single worst technique (ADR 0017).
- Each technique entry in the profile shows its family and whether it counted towards the total, so every number can still be traced.

Reference results under this rule (from `tools/rules-reference/curator.py`): RA-1's agent drops from 1,041 to 693; its ratings do not change.

## Consequences

Good:
- Totals reflect distinct weaknesses, not how finely ATLAS splits a technique.
- Rule authors can name every sub-technique that applies without inflating scores.

Bad:
- Two different sub-techniques in one family, for example direct and indirect prompt injection, count as one risk in the total, even though they may need different defences. The profile still lists both.

## Alternatives considered

- **Keep summing everything** (ADR 0017 as written): simple, but the totals were inflated and hard to compare between assets.
- **Name only the most specific technique in rules**: changes the rule set and loses the parent technique where it is the better description.
- **Count only the parent**: loses a sub-technique that scores higher than its parent.
