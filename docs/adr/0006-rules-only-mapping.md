# ADR 0006: Asset-to-ATLAS mapping uses deterministic rules only

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Confirms a decision already made in the plan and defines the guarantees the engine must keep. The rule file format is in ADR 0008; the asset model is in ADR 0009.
See also [ADR 0017](0017-risk-scoring-model.md) (the scoring model required below) and [ADR 0019](0019-rule-evaluation-clarifications.md) (how finding evidence is stored once per rule).

## Context

AEGIS's central promise is: "for each of your AI systems, these ATLAS techniques apply, for these stated reasons". Competitors sell inventories and checklists; none was found whose core is explainable, repeatable mapping of a customer's own agents to ATLAS. That engine and its rule set are the product's main differentiator.

An auditor, a customer's security lead or a regulator must be able to ask "why does this technique apply to this agent?" and get the same answer today, next month and in court. An LLM cannot give that: its answers vary between runs, between model versions and with the wording of the input, and it can be steered by text hidden in the very data it reads (ATLAS's own case studies contain working prompt-injection text). The plan therefore decided: mapping is rules only, and no LLM takes part.

## Decision

In plain words: the mapping is done by a calculator, not a chatbot. It takes the facts a customer gave about an asset, applies a fixed, reviewed list of rules, and lists which ATLAS techniques apply and exactly why. Give it the same facts and the same rules and it gives the same answer, character for character, forever. When a fact is missing it says "we cannot decide this yet, please tell us X" rather than guessing.

Technical detail. The engine (`aegis-engine`) guarantees the following. Each guarantee has a test (ADR 0015).

1. **Pure.** `assess` is a function of its arguments only: the asset graph, the validated rule set, the ATLAS release and the vocabulary. No network, database, file, clock, environment variable, randomness or LLM. Enforced by the crate rules in ADR 0002.
2. **Deterministic.** Same inputs give byte-identical serialised output on any machine. All collections are ordered (`BTreeMap`, `BTreeSet`, sorted `Vec`), arithmetic is integer only, and output order is defined: findings sorted by technique ID, then rule ID.
3. **Total.** `assess` never panics and never fails. Everything that could be wrong (unknown attribute names, bad technique IDs, wrong value types, over-deep conditions) is rejected earlier by validation. `assess` only accepts a `ValidatedRuleSet` and a `ValidatedAssetGraph`, types that can only be built by the validators.
4. **Monotonic.** Rules only add findings. No rule removes, overrides or lowers another rule's finding, and there are no rule priorities. Adding a rule can never make a technique disappear, which makes reviews and diffs easy to reason about. "Not applicable" situations are written inside a rule's own condition (`not`), not as a separate overriding rule.
5. **Honest about missing facts.** Conditions use three-valued logic: true, false or unknown (an attribute the customer has not answered is unknown, never assumed false). A rule whose condition is true gives a finding with status `applies`; one whose condition is unknown gives a finding with status `undetermined` and the list of attributes that were missing. A false condition gives no finding but is still recorded in the evaluation trace.
6. **Recorded rationale.** Every finding carries: technique ID, rule ID, rule set ID, version and content hash, ATLAS release, engine version, severity, the rule's plain-language rationale, references, and evidence: each condition the rule tested, the expected value, the actual value (or "missing"), where that value came from (manual entry, scanner, discovery), and the result.
7. **Explainable both ways.** The output includes an evaluation trace for every rule that applies to the asset's type, including rules that evaluated to false, so the product can answer "why not?" as well as "why?".
8. **Bounded.** Validation caps condition nesting depth (8) and condition count per rule (64), and the asset graph given to the engine is the asset plus its neighbours up to two links away. Evaluation cost is linear in rules times conditions times neighbours.
9. **Reproducible later.** Each stored assessment keeps the exact input graph it was given, plus the rule set version and hash, ATLAS release and engine version. Re-running those inputs through the same engine version must reproduce the stored output exactly; a test does this for the golden cases.
10. **Signed off.** Production refuses to start with a rule set whose hash has no recorded sign-off by the product owner (ADR 0008).

Mitigations follow from techniques: for each technique found, the engine lists ATLAS's own `mitigates` links from the loaded release. Rules do not add or remove mitigations. Controls (whether a customer has a mitigation in place) are an input to scoring, not to mapping.

The risk scoring model is designed in WP 1.1 under these constraints: integer arithmetic, pure, documented in plain language, inputs limited to findings, ATLAS data, asset attributes and control states, and each score shows its calculation.

Where an LLM may appear, and where it may not: the assistant and feed-tagging suggestions (ADR 0012) may use a tenant's LLM. Neither writes findings, changes rules, sets attributes or decides mappings. A suggestion becomes data only after a person accepts it, and the audit log records that person.

## Consequences

Good:
- Every result is explainable and repeatable, which is what auditors and regulators need and what competitors lack.
- Works with no LLM, offline and air-gapped.
- Fast and cheap: evaluating a few hundred rules for an asset takes microseconds, so every change can trigger a fresh assessment.
- Golden tests can pin down behaviour exactly, so regressions are caught.

Bad:
- Coverage is limited to what rules can express from structured attributes. Techniques that depend on context nobody has recorded produce `undetermined` findings or none at all. The coverage file (ADR 0008) makes these gaps visible instead of hiding them.
- Customers must answer questions about their assets. Scanners and discovery (phase 5) reduce the effort but do not remove it.
- `undetermined` findings make early profiles look long. The interface must present them as questions to answer, not as alarms.
- Rule quality depends entirely on curation and review. A wrong rule is wrong consistently.

## Alternatives considered

- **LLM-based mapping**: handles free text and unusual assets, but is not repeatable, not auditable, needs a paid or local model, and can be manipulated by prompt injection in the very data it reads.
- **LLM proposes, rules decide**: an LLM could suggest attribute values from a description, with a person confirming. Not ruled out for a later phase as an optional helper for filling in attributes; it would never touch rules or findings.
- **Treat unknown as false**: shorter profiles, but silently under-reports risk, the worst failure mode for a security product.
- **Treat unknown as true**: over-reports and buries real findings in noise.
- **Rule priorities and overrides**: more expressive, but the result of a change becomes hard to predict and review. Rejected in favour of monotonic rules.
- **Machine-learned classifier trained on case studies**: too little data (77 case studies in ATLAS 2026.10) and not explainable.
