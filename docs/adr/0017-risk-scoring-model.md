# ADR 0017: Risk scoring model

## Status

Accepted 2026-11-17 after owner answers on scoring, unknown sensitivity, undetermined findings and deletion. Proposed 2026-11-16 (Architect, WP 1.1). Fills the gap left open in [ADR 0006](0006-rules-only-mapping.md) ("the risk scoring model is designed in WP 1.1"). Built in `aegis-engine` in WP 1.3. The weights and bands below need the product owner's agreement (owner questions in the WP 1.1 report). Amended by [ADR 0022](0022-technique-family-counted-once.md): a technique family counts once in the asset total.

## Context

A threat profile lists the ATLAS techniques that apply to an asset. People also need to know which assets and which techniques to deal with first. A score does that, but only if a security lead can check it by hand: "why is this agent 48 and that one 12?" must have an answer that names the inputs. ADR 0006 sets the limits: integer arithmetic, pure, explainable, inputs limited to findings, ATLAS data, asset attributes and control states, and each score shows its calculation.

Two traps to avoid. First, counting a missing fact as safe: a customer who answers fewer questions must never get a better score for it. Second, inflating the score with guesses: an "undetermined" finding (ADR 0006) is a question, not a confirmed risk, so it cannot be added to the main score as if it applied.

## Decision

In plain words: each technique that applies to an asset gets a score from three things everyone can look up: how bad the rule says it is (severity), how proven the attack is in the real world (ATLAS maturity), and how sensitive the asset's data is. The three numbers are multiplied. Defences that are in place lower the score (from phase 2, when controls exist). The asset's score is the total over its techniques, and its rating (critical to none) comes from its single worst technique. Techniques that are only "undetermined" are added up separately as "up to N more if the open questions turn out badly". When the data sensitivity question is unanswered, AEGIS assumes the most sensitive value and says so next to the score.

Technical detail:

**Inputs and weights** (all integers)

| Input | Source | Values and weight |
|---|---|---|
| Severity `S` | The highest `severity` among the rules that found this technique with the same status (ADR 0008) | `info` 1, `low` 2, `medium` 3, `high` 4, `critical` 5 |
| Likelihood `L` | ATLAS `maturity` of the technique or sub-technique in the release used | `Feasible` 1, `Demonstrated` 2, `Realized` 3 |
| Data at stake `D` | The assessed asset's own `data_sensitivity` attribute (ADR 0009) | `public` 1, `internal` 2, `confidential` 3, `restricted` 4. **Missing: 4**, recorded as an assumption |
| Defence factor `F` | Control states of the ATLAS mitigations linked to the technique (`mitigates`), for this asset | In quarters: 4 when no linked mitigation is recorded as in place (or the technique has no ATLAS mitigation); 2 when at least one is `implemented`; 1 when at least one is `verified`. Phase 1 has no controls, so `F` is always 4 |

The control states used here are the three generic states `not_recorded`, `implemented`, `verified`. WP 2.1 designs the controls lifecycle and maps its states onto these three; any state that is not clearly "in place" maps to `not_recorded`. Changing that mapping or `F` needs an ADR.

**Per technique**

- Inherent score `I = S × L × D` (range 1 to 60).
- Residual score `R = ceil(I × F / 4)`, computed as `(I × F + 3) / 4` in integer division (range 1 to 60).

**Per asset**

- `score` = sum of `R` over techniques with status `applies`.
- `potential` = sum of `R` over techniques with status `undetermined` (no applying finding). Shown as "up to `potential` more if the open questions are answered unfavourably". Never added into `score`.
- `rating` from the highest `R` among `applies` techniques: `critical` 40 to 60, `high` 20 to 39, `medium` 10 to 19, `low` 1 to 9, `none` when nothing applies. `potential_rating` is computed the same way over `undetermined` techniques, so a profile can say "rating low, could be high".
- `assumptions`: one entry per default the engine used (phase 1: only "data_sensitivity not answered, assumed restricted"). Every assumption also appears in the profile's questions list.

**Explanation on every score**

Each technique carries its calculation, for example:

```json
{ "severity": "high", "s": 4, "maturity": "Realized", "l": 3,
  "data_sensitivity": "confidential", "d": 3, "d_assumed": false,
  "inherent": 36, "defence": "not_recorded", "f": 4, "residual": 36 }
```

The asset total lists the techniques it adds up. Nothing else enters the score: no free text, no counts of case studies, no time, no LLM.

**Versioning.** The engine exports `SCORING_VERSION = 1`. Every assessment stores it. Any change to a weight, band, input or formula raises it and needs an ADR. Scores from different scoring versions are never compared in trend charts without saying so.

**Worked example.** An agent with `data_sensitivity: confidential`. Rule R-0101 (`high`) finds technique A, maturity `Realized`; rules R-0102 (`medium`) and R-0107 (`low`) both find technique B, maturity `Demonstrated`; rule R-0110 (`critical`) is undetermined for technique C, maturity `Feasible`. No controls.
- A: 4 × 3 × 3 = 36, residual 36.
- B: highest severity medium, 3 × 2 × 3 = 18, residual 18.
- C: 5 × 1 × 3 = 15, potential only.
- Score 54, rating high (worst technique 36); potential 15, potential rating medium.
If `data_sensitivity` were unanswered, `D` would be 4: A 48, B 24, score 72, rating critical, with the assumption and the question shown.

## Consequences

Good:
- Every number can be recomputed with a pencil from four values printed next to it.
- Answering a question can only lower a score that rested on an assumption, never raise a score for leaving a question blank. Missing facts cost points or appear as `potential`; they are never free.
- Same inputs always give the same score on every machine (integers only, pure function).

Bad:
- Severity is the Curator's judgement per rule. The score is only as good as the rule set; this is the same dependency as the mapping itself.
- The total grows with the number of techniques, so a big agent with many low items can out-score a small one with one critical item. The rating (worst single technique) is shown next to the total for that reason.
- "At least one mitigation in place halves the score" is a deliberate simplification: ATLAS lists up to 13 mitigations for one technique and they are not equally strong. Revisit in WP 2.1 with real control data.
- Assuming "restricted" for unanswered sensitivity makes early profiles look worse. That is intended.

## Alternatives considered

- **Add severities instead of multiplying**: easier arithmetic, but a well-proven attack on restricted data would rank barely above a theoretical one on public data.
- **CVSS-style vector with many factors**: familiar, but most CVSS factors (attack vector, privileges required) are already what the rules test, so they would be counted twice, and the result is harder to explain.
- **A 0 to 100 normalised asset score**: tidy on dashboards, but the normalisation hides which techniques drive it. The rating band gives the quick view instead.
- **Count undetermined findings at full weight**: never under-reports, but turns every unanswered question into an alarm and punishes honest "not sure yet" answers.
- **Count undetermined findings as zero**: treats missing facts as safe. Rejected.
- **Use the number of case studies as likelihood**: ATLAS case-study counts reflect what was published, not how likely an attack is. Maturity is MITRE's own judgement and is per technique.
