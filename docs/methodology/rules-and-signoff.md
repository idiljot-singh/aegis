# Mapping rules: how they are written, checked, versioned and signed off

The rules are the heart of AEGIS. They decide which ATLAS techniques apply to each of a customer's AI systems. This page explains, in plain language, how a rule is built and how it gets from the Curator's draft into the product.

> **Status: designed, not built.** This follows [ADR 0006](../adr/0006-rules-only-mapping.md) (rules only), [0007](../adr/0007-atlas-releases-and-id-changes.md) (ATLAS releases), [0008](../adr/0008-rule-format-and-versioning.md) (rule format) and [0009](../adr/0009-asset-model-and-vocabulary.md) (asset vocabulary). No rules have been written yet: the first rule set is WP 1.2, the engine WP 1.3, and the first sign-off WP 1.2b. The rule format in ADR 0008 replaces the shorter example in the plan.

## The idea in one paragraph

A rule is a short, readable statement: "if an asset of this kind has these facts, these ATLAS techniques apply, for this reason". The engine applies every rule to the facts a customer gave about an asset and lists what applies. No AI model takes part. The same facts and the same rules always give the same answer, and every answer names the rule that produced it. If a fact is missing, the engine says so instead of guessing.

## The building blocks

| Piece | What it is | File |
|---|---|---|
| **Vocabulary** | The one list of asset types (agent, application, model, dataset, tool, MCP server, knowledge base), link types (uses, provides, trained on, built from) and facts (*attributes*) with their allowed values and the question shown to customers | `rules/vocabulary.yaml` |
| **Rules** | The mapping rules, one file per topic | `rules/mapping/*.yaml` |
| **Coverage list** | Every ATLAS technique that no rule can decide from asset facts, each with a reason | `rules/coverage.yaml` |
| **Rule-set header** | Name, version, the ATLAS release and vocabulary version the rules were written for | `rules/ruleset.yaml` |
| **ID-change map** | ATLAS IDs that MITRE renamed or removed, with their successors and a source | `data/atlas/id-changes.yaml` |
| **Sign-off record** | Append-only list of the product owner's approvals | `rules/signoff.yaml` |

The first five together are the **rule bundle**. The sign-off record is kept beside it.

## Writing a rule

Each rule has these parts:

| Part | Meaning |
|---|---|
| `id` | `R-` and four digits. Never reused, even after a rule is retired |
| `title` | One line saying what situation the rule is about |
| `applies_to` | Which asset types the rule is checked for |
| `when` | The condition, built only from: *all of*, *any of*, *not*, a test of one fact, and a test of a linked asset. No programming, no free-text matching |
| `techniques` | The ATLAS techniques that apply when the condition holds |
| `severity` | `info`, `low`, `medium`, `high` or `critical` |
| `rationale` | The plain-language reason shown to customers (20 to 1,200 characters) |
| `references` | At least one source: an ATLAS ID or an `https` link with a title |
| `notes` | Optional internal notes for the Curator, not shown to customers |

Fact tests can ask: is it this value, is it one of these values, does a set contain this value (or any or all of these), is a number at least or at most this, and is the fact answered at all.

Two design choices keep rules predictable:
- **Rules only add.** No rule can remove, override or lower another rule's finding. Adding a rule can never make a technique disappear. Exceptions are written inside a rule's own condition with *not*.
- **Free text is never tested.** Asset names, descriptions and tags are for people. Rules test only the fixed facts from the vocabulary.

## Worked example

This is the example from ADR 0008. It shows the format; it is **not** a curated rule and will not ship as written.

```yaml
- id: R-0042
  title: Agent that reads untrusted content can run commands
  applies_to: [agent]
  when:
    all:
      - attr: reads_untrusted_input
        is: true
      - attr: effective_capabilities
        contains_any: [shell_exec, code_exec]
      - not:
          attr: autonomy
          is: suggest_only
  techniques: [AML.T0051]
  severity: high
  rationale: >
    Content from outside your control can carry hidden instructions. Because
    this agent can run commands without a person approving each one, those
    instructions can become actions on your systems.
  references:
    - atlas: AML.T0051
```

**Read aloud:**

> Rule R-0042, "Agent that reads untrusted content can run commands", is checked for AI agents only.
> It applies when **all** of these are true:
> 1. the agent reads content from outside the organisation's control; **and**
> 2. the agent, counting the tools and MCP servers connected to it, can run shell commands **or** run code; **and**
> 3. the agent is **not** limited to only suggesting actions.
>
> If so, ATLAS technique AML.T0051, LLM Prompt Injection, applies with high severity, for the reason given, citing that ATLAS entry.

Point 2 uses `effective_capabilities`, the one fact the engine works out itself: the agent's own capabilities plus those of every tool and MCP server it uses. A customer who forgets to answer for one tool does not silently hide a capability.

What the customer sees for each finding: the technique, the rule ID, the rationale, the severity, and the evidence, meaning each fact the rule tested, the value it expected, the value it found (or "missing"), and where that value came from (typed in, scanner, discovery).

## What "undetermined" means

AEGIS never treats an unanswered question as "no". Each condition evaluates to **true**, **false** or **unknown**. A fact the customer has not answered is unknown.

| Result of the rule's condition | What the customer sees |
|---|---|
| True | Finding with status **applies** |
| Unknown | Finding with status **undetermined**, plus the list of missing facts |
| False | No finding (recorded in the evaluation trace, so "why not?" can be answered) |

How unknowns combine:
- *All of*: false if any part is false; otherwise unknown if any part is unknown; otherwise true.
- *Any of*: true if any part is true; otherwise unknown if any part is unknown; otherwise false.
- *Not*: swaps true and false; unknown stays unknown.

Example with R-0042: the customer says the agent reads untrusted input and can run shell commands, but has not answered the autonomy question. Parts 1 and 2 are true, part 3 is unknown, so the rule is **undetermined**, with the message in effect: "Answer 'autonomy' so we can decide whether LLM Prompt Injection applies." If instead the customer had said the agent reads no untrusted input, part 1 would be false and the whole rule false, so no finding, even with autonomy unanswered.

Why: treating unknown as "no" would quietly under-report risk, the worst failure for a security product. Treating it as "yes" would bury real findings in noise. "Undetermined" turns a gap into a question the customer can answer. Whether these are shown in the threat profile by default is **owner question 1**, still open; the Architect recommends showing them, presented as questions rather than alarms.

## Checking (validation)

A checker reads the whole bundle and lists every problem at once, with file, rule and position. A rule set is rejected if, for example:
- a file is not valid, too large, or has a field nobody defined (so typos are caught);
- a rule names an unknown asset type, an unknown or retired fact, a value the fact does not allow, or an operator that does not fit the fact's type;
- a rule uses a link the vocabulary does not allow;
- a technique ID is not current in the pinned ATLAS release. The message names the successor, for example "AML.T0057 was replaced by AML.T0085.002 in ATLAS 2026.10";
- a reference link is not `https`, or has no title;
- two active rules are identical;
- a condition is nested more than 8 deep or has more than 64 parts;
- **coverage is incomplete**: every ATLAS technique and sub-technique must be either used by at least one active rule or listed in `coverage.yaml` as not decidable with a reason, and never both.

The coverage rule means the part of ATLAS that AEGIS cannot map is an explicit, reviewed list, not a silent gap.

The checker runs in three places: when the Curator runs `aegis-cli rules check`, in CI on every change, and at start-up of every AEGIS program.

## Versioning

The rule set has a version number of the form major.minor.patch:

| Change | Version part | Examples |
|---|---|---|
| Not backwards compatible | Major | Rule format or vocabulary changed incompatibly |
| Can change findings | Minor | Rule added, retired, or its condition, techniques, asset types or severity edited; new ATLAS release; ID-change map changed |
| Wording only | Patch | Titles, rationales, references, notes, coverage reasons |

Every change, even a comma, needs a new version. Rules are never deleted; a withdrawn rule stays with `status: retired`, so history remains readable. Whether wording-only changes should need a fresh sign-off is **owner question 2**, still open; the current design says yes.

## Sign-off

1. The Curator finishes a change and the checker passes.
2. CI computes the **bundle fingerprint**, a SHA-256 hash over the pinned ATLAS file's fingerprint and the exact content of every bundle file. Any change to any file changes the fingerprint. Windows and Linux line endings are normalised so both give the same result.
3. CI blocks the change: "rule set changed without sign-off".
4. The orchestrator prepares a **review sheet** in `docs/methodology/review-sheets/` listing every added, changed and retired rule in plain language, and any ATLAS changes behind them.
5. The product owner reads it, asks for corrections or approves.
6. On approval, the orchestrator appends an entry to `rules/signoff.yaml`: rule set, version, fingerprint, ATLAS release, approver's name, date, link to the review sheet.
7. CI re-runs, finds a matching sign-off, and the change can merge.
8. The rules are compiled into the programs. Each program recomputes the fingerprint at start-up and **refuses to start** if no sign-off matches. A development-only switch allows unsigned rules, and then every assessment is marked unsigned and the app shows a banner.
9. On installation, `aegis-cli migrate` copies the version and sign-off into the database, so screens and reports can say "Rule set aegis-core 1.0.0, signed off by … on …".

Every assessment records the rule set, version and fingerprint it used, so any old result can be traced to exactly what the product owner approved.

## When ATLAS changes

A new ATLAS release is adopted only through this same process ([ADR 0007](../adr/0007-atlas-releases-and-id-changes.md)): compare old and new, update the ID-change map with a source for each entry, fix rules that point at changed IDs, re-confirm rules whose technique changed meaning under the same ID, validate, sign off. Old findings keep the ID and release they were made with. See [data flow 4](../architecture/data-flows.md#4-adopting-a-new-atlas-release).

## Known limits

- Rules can only express what the vocabulary can describe. A new situation may need a new fact first, which is itself a signed vocabulary change.
- Coverage depends on what customers answer. Early profiles will have many undetermined items until questions are answered or scanners fill them in (phase 5).
- If a customer forgets to link a tool to an agent, the engine cannot know. The agent's own capabilities answer is the safety net.
- A wrong rule is wrong consistently for every customer. Quality rests on curation, sources for every rule, and review.
- Customers cannot add their own rules in this design.
