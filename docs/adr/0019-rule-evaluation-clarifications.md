# ADR 0019: Rule evaluation clarifications

## Status

Accepted 2026-11-17 after owner answers on scoring, unknown sensitivity, undetermined findings and deletion. Proposed 2026-11-16 (Architect, WP 1.1). Amends [ADR 0008](0008-rule-format-and-versioning.md) where it left a choice open or contained a mistake, and states how [ADR 0006](0006-rules-only-mapping.md)'s finding contents are stored. Nothing in the rule file format changes; two validation checks are added. Built in WP 1.3; the Curator follows it from WP 1.2.

## Context

While specifying the engine for WP 1.3, five points in ADR 0008 turned out to be open or wrong:

1. `linked` tests "a directly linked asset", but links have a direction (an agent *uses* a model). ADR 0008 does not say whether a rule on a model can look at the agents that use it.
2. A `linked.where` could test `effective_capabilities` of a linked agent. That value depends on the linked agent's own links, so the engine would need three hops instead of two (ADR 0006 limit 8).
3. ADR 0008 defines three-valued logic for plain attributes, but `effective_capabilities` is a set where some values can be known and others unknown at the same time (ADR 0009). The operator results for that case are not written down.
4. The worked rule example in ADR 0008 has a condition that does not match its rationale. Its rationale says "can run commands without a person approving each one", but the condition `not: { attr: autonomy, is: suggest_only }` is also true for `human_approves_actions`, where a person does approve each action.
5. ADR 0006 says every finding carries its evidence and every rule has a trace. Storing evidence twice (in the finding and in the trace) doubles the stored output and invites the two copies to disagree.

## Decision

In plain words: rules can only look along links in the direction they point, one step, and only at facts the customer gave about the linked asset. "Can do X" combined from several tools follows a written truth table. The ADR 0008 example is corrected so the Curator does not copy the mistake. Evidence is stored once per rule and every finding points to it.

Technical detail:

**1. Direction.** `linked: { rel, type, where }` follows **outgoing** links only: from the asset being assessed (`from`) to the linked asset (`to`). Validation rule 7 of ADR 0008 already checks the combination in that direction. A rule that needs "the models that use this dataset" is written on the model instead (`linked: { rel: trained_on, type: dataset, where: ... }`). If the Curator finds a technique that can only be decided from the incoming side, that needs a new ADR (a `direction` field), not a workaround.

**2. No derived attributes in `linked.where`.** New validation rule 12: inside `linked.where`, an attribute marked `derived: true` in the vocabulary is an error ("derived attribute 'effective_capabilities' cannot be tested on a linked asset"). The engine's input graph is the assessed asset plus outgoing links up to two steps, which is exactly what `effective_capabilities` of the assessed agent needs (agent, MCP server, tool).

**3. Operators on `effective_capabilities`.** For each capability value the derived attribute is *present*, *absent* or *unknown* (ADR 0009). Then:

| Operator | true when | false when | otherwise |
|---|---|---|---|
| `contains: v` | `v` present | `v` absent | unknown |
| `contains_any: [v...]` | any listed value present | every listed value absent | unknown |
| `contains_all: [v...]` | every listed value present | any listed value absent | unknown |
| `known: true` | the attribute is not wholly missing | it is wholly missing | never |
| `known: false` | it is wholly missing | it is not wholly missing | never |

"Wholly missing" means the agent's own `capabilities` is missing and it has no `uses` link to a tool or MCP server. Missing-attribute names for an unknown result are the sources that were missing `capabilities`: `capabilities` for the agent itself and `<type>:<asset id>.capabilities` for each linked tool or MCP server, sorted.

**4. Corrected example.** The ADR 0008 example should read:

```yaml
  when:
    all:
      - attr: reads_untrusted_input
        is: true
      - attr: effective_capabilities
        contains_any: [shell_exec, code_exec]
      - attr: autonomy
        is: autonomous
```

With `is: autonomous` the condition matches the rationale "without a person approving each one". If the Curator also wants a finding for `human_approves_actions` (approval fatigue is real), that is a separate rule with its own rationale and severity, not a widening of this one. Tool-level approval (`requires_human_approval` on a tool) is a different fact and is not covered by `autonomy`. The example is still only an illustration, not a curated rule.

**5. Evidence stored once.** The engine output has:
- `evaluations`: one entry per active rule whose `applies_to` contains the assessed asset's type, sorted by rule ID, each with `result` (`true`, `false`, `unknown`) and the full `evidence` list. This is ADR 0006's trace.
- `findings`: one entry per (technique, rule) where the rule's result is `true` (`applies`) or `unknown` (`undetermined`), sorted by technique ID then rule ID. A finding carries `rule_id`, status, severity, rationale, references and `missing_attributes`; its evidence is the `evidence` of the evaluation with the same `rule_id`. The API embeds that evidence when it returns a finding, so a client always sees the finding with its evidence.
- Rule set ID, version, fingerprint, ATLAS release, engine version and scoring version are recorded once per assessment and apply to every finding in it.

**Other clarifications**
- Value lists in `in`, `contains_any` and `contains_all` must be non-empty and contain no duplicates (validation rule 6 extended). `in` is allowed for `enum` only, as ADR 0008's table says; `is` on a `set` is an error.
- A rule that names a sub-technique produces a finding for that sub-technique only. The engine never rolls sub-technique findings up to the parent or down to children.
- `linked` with no `where` is true when at least one outgoing link of that type to an asset of that type exists, and false otherwise. It is never unknown (a missing link cannot be detected, ADR 0009).

## Consequences

Good:
- The engine builder and the Curator read the same, complete semantics; the golden tests can pin every case.
- The evaluation graph stays within two outgoing steps, so cost stays bounded.
- Stored assessments are smaller and cannot contain two different copies of the same evidence.

Bad:
- Rules cannot look "upstream" (who uses this asset). Some supply-chain situations must be written on the consuming asset, which may mean the same risk is phrased on several asset types.
- Two more validation checks for the Curator to satisfy.

## Alternatives considered

- **Follow links in both directions**: more expressive, but doubles the graph and makes "which asset does this finding belong to" ambiguous for reviewers.
- **Allow derived attributes in `linked.where` and widen the graph to three steps**: possible later; no rule needs it yet.
- **Edit the ADR 0008 example in place**: ADR 0008 is accepted; the rule is that accepted decisions are amended by a new record, so the correction lives here with a pointer from ADR 0008.
- **Copy evidence into every finding**: simpler to read raw, but the API can embed it at no cost and storage stays single-sourced.
