# ADR 0008: Rule format, validation, versioning and sign-off

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Starts from the rule example in section 4 of the plan and completes it. The Curator writes rules in this format from WP 1.2; `aegis-engine` implements it in WP 1.3. Schema changes need a new ADR.
Amended by [ADR 0019](0019-rule-evaluation-clarifications.md): `linked` direction, derived attributes, operator truth table, and a correction to the worked example below (its condition does not match its rationale).

## Context

The rule set is AEGIS's intellectual core. Rules are written by the Curator, read by the product owner at sign-off, executed by the engine and shown to customers as explanations. So the format must be readable by a non-developer, strict enough that a typo is caught before release, and expressive enough for real situations: "an agent that reads untrusted content *and* can run commands, *unless* every action needs human approval", or "an agent that uses a knowledge base filled from the public web".

The plan's example `when: { asset_type: agent, has_tool: shell, reads_untrusted_input: true }` is a good start but cannot express "or", "not", linked assets, or what happens when a fact is missing.

## Decision

In plain words: each rule is a short YAML block with an ID, a title, which kinds of asset it is about, a condition, the ATLAS techniques it points to, a severity, a plain-language reason, and sources. Conditions are built from a small fixed set of building blocks (all of, any of, not, attribute tests, linked-asset tests) with no programming language inside. A checker rejects any rule that names an unknown fact, an unknown or outdated ATLAS ID, or a value that is not allowed. The whole rule set has a version number and a fingerprint (hash); the product owner signs off a specific fingerprint, and production refuses to run rules that nobody signed off.

Technical detail follows.

### Files

```
rules/
  ruleset.yaml        header: rule set ID, version, ATLAS release, vocabulary version
  vocabulary.yaml     asset types, link types and attributes (ADR 0009)
  coverage.yaml       ATLAS techniques that cannot be decided from attributes, each with a reason
  mapping/*.yaml      the rules, one file per topic, each file a YAML list of rules
  signoff.yaml        append-only list of sign-offs (not part of the hash)
data/atlas/id-changes.yaml   ID-change map (ADR 0007), part of the signed bundle
```

`rules/ruleset.yaml`:

```yaml
schema: 1                 # rule format version understood by the engine; anything else is an error
id: aegis-core            # lowercase letters, digits and hyphens, 3 to 40 characters
version: 1.0.0            # semantic version, see "Versioning"
atlas_release: "2026.10"  # must equal the release compiled into aegis-data
vocabulary: 1             # must equal `version` in vocabulary.yaml
title: AEGIS core mapping rules
```

### A rule

```yaml
# Example only, to show the format. Not a curated rule.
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
    - url: https://example.org/source-the-curator-used
      title: Title of that source
  notes: Internal curator note, not shown to customers.
```

| Field | Required | Rule |
|---|---|---|
| `id` | yes | `R-` and four digits. Unique in the rule set. Never reused: a rule that is withdrawn stays in its file with `status: retired` |
| `title` | yes | One line, 1 to 120 characters, plain text |
| `status` | no | `active` (default) or `retired`. Retired rules are kept for history and not evaluated; only `id` and `title` are validated |
| `applies_to` | yes | Non-empty list of asset types from the vocabulary, no duplicates. The rule is evaluated only for assets of these types |
| `when` | yes | One condition (grammar below) |
| `techniques` | yes | Non-empty list of ATLAS technique or sub-technique IDs, no duplicates, each current in the loaded release |
| `severity` | yes | `info`, `low`, `medium`, `high` or `critical` |
| `rationale` | yes | 20 to 1,200 characters of plain language, shown to customers as the reason for the finding. No templating |
| `references` | yes | At least one. Each is `atlas: <any current ATLAS ID>` or `url: <https URL up to 2,048 characters>` with `title` |
| `notes` | no | Curator notes, not shown to customers |

Unknown fields are an error everywhere (no silent typos).

### Condition grammar

A condition is a YAML map of exactly one of these shapes:

| Shape | Meaning |
|---|---|
| `all: [c1, c2, ...]` | every sub-condition holds (1 to 64 items) |
| `any: [c1, c2, ...]` | at least one sub-condition holds (1 to 64 items) |
| `not: c` | the sub-condition does not hold |
| `attr: <name>` plus exactly one operator | tests one attribute of the asset being assessed |
| `linked: { rel: <link type>, type: <asset type>, where: c }` | at least one directly linked asset of that type, through that link type, satisfies `where`. `where` is optional (then any such linked asset counts). `linked` may not appear inside `linked.where` |

Operators, by attribute type (types are defined in the vocabulary, ADR 0009):

| Operator | Value given in the rule | Attribute types | True when |
|---|---|---|---|
| `is` | one value | bool, enum, integer | the attribute equals the value |
| `in` | list of values | enum | the attribute is one of the values |
| `contains` | one value | set | the set includes the value |
| `contains_any` | list of values | set | the set includes at least one of the values |
| `contains_all` | list of values | set | the set includes all of the values |
| `at_least` | integer | integer | attribute ≥ value |
| `at_most` | integer | integer | attribute ≤ value |
| `known` | `true` or `false` | any | `true`: the attribute has a value. `false`: it has none |

No regular expressions, no free-text matching, no arithmetic, no custom functions. Free-text asset fields (name, description, tags) cannot be tested by rules.

### Evaluation (three-valued logic)

Each condition evaluates to true, false or unknown.

- An attribute test on a missing attribute is unknown. `known` is never unknown.
- `all`: false if any child is false; otherwise unknown if any child is unknown; otherwise true.
- `any`: true if any child is true; otherwise unknown if any child is unknown; otherwise false.
- `not`: true becomes false, false becomes true, unknown stays unknown.
- `linked`: true if `where` is true for any matching linked asset; otherwise unknown if it is unknown for any; otherwise false. No linked asset of that type gives false.
- Every child is always evaluated (no short-circuit) so the evidence is complete and its order is fixed.

Outcome per rule, for an asset whose type is in `applies_to`:

| `when` result | Output |
|---|---|
| true | finding, status `applies` |
| unknown | finding, status `undetermined`, with `missing_attributes`: every attribute that was missing anywhere in the evaluation, sorted, written as `<attribute>` for the asset itself and `<asset type>:<asset id>.<attribute>` for a linked asset |
| false | no finding; recorded in the evaluation trace only |

Evidence is recorded per evaluated node with its path in the rule (for example `when.all[1]`), the operator, the expected value, the actual value or "missing", the value's provenance, and the result.

Per technique, the profile combines findings: status `applies` if any finding applies, otherwise `undetermined`; severity is the highest among findings with that status.

### Validation

Validation turns parsed files into a `ValidatedRuleSet`; only that type can be evaluated. It collects all errors (not just the first) with file name, rule ID and path. It fails when any of these is true:

1. A file is not valid YAML, exceeds 1 MiB, or has an unknown field.
2. Header: `schema` is not 1; `atlas_release` differs from the loaded release; `vocabulary` differs from the vocabulary version; `version` is not a semantic version.
3. A rule ID is malformed or duplicated, a title is empty, too long or spans lines, or `rationale` is outside 20 to 1,200 characters.
4. `applies_to` is empty, has duplicates or names an unknown asset type.
5. A condition is malformed, an `all` or `any` is empty, nesting is deeper than 8, or a rule has more than 64 condition nodes.
6. An attribute is unknown, is deprecated (for active rules), does not apply to every type in `applies_to` (or, inside `linked.where`, to the linked type), is used with an operator its type does not allow, or is compared to a value outside its allowed values or range.
7. A `linked` uses a link type and asset type combination the vocabulary does not allow for every type in `applies_to`.
8. A technique ID is not a technique or sub-technique, or is not current in the loaded release. The error uses the ID-change map: "AML.T0057 was replaced by AML.T0085.002 in ATLAS 2026.10".
9. A reference has an ATLAS ID that is not current, a URL that is not `https`, or a URL without `title`.
10. Two active rules have identical `applies_to`, `when` and `techniques`.
11. Coverage (`coverage.yaml`): every technique and sub-technique in the loaded release must be either referenced by at least one active rule or listed as not decidable with a reason of at least 20 characters, and not both.

`coverage.yaml`:

```yaml
atlas_release: "2026.10"
not_decidable:
  AML.T0000: "Depends on what the adversary studies in public research, not on any property of the customer's asset."
```

Validation runs in three places: a unit test in `aegis-engine` against the pinned ATLAS release (CI), `aegis-cli rules check` for the Curator while writing rules, and at start-up of every program.

### Versioning

`version` in `ruleset.yaml` follows semantic versioning with these meanings:

- **Major**: rule format or vocabulary change that is not backwards compatible.
- **Minor**: any change that can change findings: a rule added, retired or edited in `applies_to`, `when`, `techniques` or `severity`; a new ATLAS release; a change to `id-changes.yaml` mappings.
- **Patch**: wording only: titles, rationales, references, notes, coverage reasons, ID-change sources.

Every change to the bundle needs a new version. Versions in `signoff.yaml` must be unique.

### Bundle hash and sign-off

The bundle fingerprint is SHA-256 over this exact byte sequence:

```
"aegis-ruleset-bundle-v1\n"
"atlas " <SHA-256 hex of the pinned ATLAS file> "\n"
then, for each bundle file in ascending byte order of its repository path (forward slashes):
"file " <path> " " <length in bytes of the content> "\n" <content> "\n"
```

Bundle files are `rules/ruleset.yaml`, `rules/vocabulary.yaml`, `rules/coverage.yaml`, every `rules/mapping/*.yaml` and `data/atlas/id-changes.yaml`. Content has every `\r\n` replaced by `\n` before measuring and hashing, so Windows and Linux checkouts give the same fingerprint.

`rules/signoff.yaml` (append-only):

```yaml
- rule_set: aegis-core
  version: 1.0.0
  bundle_sha256: "<64 hex characters>"
  atlas_release: "2026.10"
  approved_by: "<product owner's name>"
  approved_on: 2026-12-01
  review_sheet: docs/methodology/review-sheets/rules-1.0.0.md
```

- **CI**: the last entry must match the `version` in `ruleset.yaml` and the computed fingerprint. Otherwise CI fails with "rule set changed without sign-off". A Curator change therefore cannot merge until the product owner has approved it and the orchestrator has added the entry.
- **Run time**: each program computes the fingerprint of the rules compiled into it. If no sign-off entry matches, it refuses to start unless `AEGIS_ALLOW_UNSIGNED_RULES=true`, which is for development only; then every assessment is marked unsigned and the web app shows a banner.
- `aegis-cli migrate` copies the rule-set version and its sign-off into the global `rule_sets` and `signoffs` tables so screens and reports can show "Rule set aegis-core 1.0.0, signed off by ... on ...".
- Every assessment records the rule set ID, version and fingerprint.

### Delivery into programs

`aegis-engine` compiles the bundle files in at build time (a short `build.rs` lists `rules/mapping/*.yaml` and generates `include_str!` entries, with `cargo:rerun-if-changed=../../rules`). The build script runs at compile time, not in the product, so it carries `#![allow(clippy::disallowed_methods)]` to read the directory; the crate's own code stays pure. There are no tenant-specific rules.

## Consequences

Good:
- A non-developer can read every rule: the format has no code in it.
- Typos, outdated ATLAS IDs and impossible combinations are caught before release, with errors that name the file and rule.
- The coverage file makes the unmapped part of ATLAS an explicit, reviewed list instead of a silent gap.
- Sign-off is tied to an exact fingerprint, so what the product owner approved is provably what runs.

Bad:
- Any edit, even a comma in a rationale, needs a new version and a new sign-off. This is deliberate but adds friction to small fixes.
- No regular expressions or free text means some situations need new vocabulary attributes before a rule can express them.
- Customers cannot add their own rules. If they ask, a later ADR can add tenant rule sets on top of the signed core set.

## Alternatives considered

- **The flat map from the plan's example** (`when: {a: x, b: y}` meaning "all of"): shorter for simple rules but cannot express "or", "not" or linked assets, and hides how missing facts are treated.
- **A real policy language (Rego, CEL, JSONLogic)**: very expressive, but harder for the product owner to read, harder to bound, and pulls in a large dependency for a small need.
- **Rules as Rust code**: fully type-checked, but unreadable for review and sign-off, and every change becomes a code change.
- **Hash the parsed rules instead of the files**: would ignore comment and whitespace edits, but needs a canonical serialiser and makes "what exactly was signed" harder to explain. Hashing the files is simpler and stricter.
- **One rule per file**: easy diffs, but hundreds of tiny files are harder to review as a set than one file per topic.
