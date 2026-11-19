# ADR 0028: Crosswalk files, per-crosswalk sign-off, compiled into the programs

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Follows the pattern of [ADR 0008](0008-rule-format-and-versioning.md) (rule files and sign-off). Replaces the planned global table `crosswalk_entries` (plan section 4, [data model](../architecture/data-model.md)) with compiled-in data. Contract: [phase 2 handoff, Part X](../architecture/phase-2-handoff.md#part-x-crosswalks-wp-22).

## Context

Phase 2 maps ATLAS to seven other frameworks: OWASP Top 10 for LLM Applications, OWASP's agentic AI threats list, NIST AI RMF, NIST AI 600-1, ISO/IEC 42001, the EU AI Act and MITRE ATT&CK. The plan requires every row to carry a source and a confidence, and the owner signs off every crosswalk before it ships. Some links are published by the framework owner or MITRE (ATLAS itself gives an ATT&CK reference for 48 techniques); most are the Curator's judgement and must say so.

Frameworks differ in kind. OWASP and ATT&CK list threats, so they map to ATLAS techniques. NIST AI RMF, ISO/IEC 42001 and the EU AI Act list activities or obligations, which map better to ATLAS mitigations, and through them to the customer's controls. The frameworks also change on their own schedules, so the owner may want to approve one without re-approving all seven.

## Decision

In plain words: one YAML file per framework in `crosswalks/`, reviewed like the rules. Every row links one ATLAS technique or mitigation to one framework item, says how they relate, how sure the Curator is, and where that comes from. Each file is versioned and signed off on its own. The programs compile the files in, and an unsigned file is simply not shown in production.

Technical detail:
- Files `crosswalks/<id>.yaml`, format in the handoff (X1), parsed with the same strict `serde-saphyr` settings as rules (`deny_unknown_fields`, no anchors or aliases, 1 MiB per file).
- Each row: `atlas` (a technique or mitigation ID current in the pinned release), `item` (an item ID defined in the same file), `relation`, `confidence`, `source`, `note`.
  - `relation`: `equivalent` or `related` for technique rows; `supports` for mitigation rows (the mitigation helps meet the item).
  - `confidence`: `high` only when `source.kind` is `published` (the framework owner, MITRE or a standards body published this link); `medium` when the Curator's judgement is backed by cited text on both sides; `low` when the link is thematic.
  - `source`: `kind` (`published` or `curator`), `ref` (a source ID from the file's `sources` list), `locator` (section, table or page, 1 to 200 characters).
  - `note`: 20 to 600 characters, the reason in plain words.
- Each file carries the framework's name, version and URL, its `atlas_release` (must equal the pinned release), its own semantic `version`, and a `licence` note. Framework text under copyright (ISO/IEC 42001 in particular) is not copied: items carry the official identifier and a short title written by the Curator.
- **Fingerprint** per file: SHA-256 over the canonical file bytes followed by the pinned ATLAS file's SHA-256 (as for rules). **Sign-off** in `crosswalks/signoff.yaml`, append-only, written only by the orchestrator, one entry per approved (crosswalk, version, fingerprint). A crosswalk is *signed* when an entry matches.
- `aegis-engine` gains a `crosswalk` module (parse, validate, fingerprint) and compiles the files in through its `build.rs`, like the rules. `aegis-cli crosswalks check|fingerprint|sheet` mirrors `rules`.
- Production shows only signed crosswalks. With `AEGIS_ALLOW_UNSIGNED_RULES=true` (development; the variable now covers crosswalks too) unsigned ones are shown marked `signed: false`. The API never refuses to start over an unsigned crosswalk; a file that fails validation stops start-up, as an invalid rule set does (CI catches it first).
- `aegis-cli migrate` records each signed crosswalk in `signoffs` (new `content_kind` `crosswalk`). There is no `crosswalk_entries` table: the API reads the compiled data, as it does for rules and ATLAS.
- ATLAS release upgrades re-validate every row (ADR 0007 step 2 lists crosswalk rows that reference changed IDs).

## Consequences

Good:
- Same review, fingerprint and sign-off flow the owner already knows from the rules.
- One framework can ship while another is still in review.
- Mitigation rows connect frameworks to the customer's own controls, which gives the compliance coverage view in phase 2.

Bad:
- A crosswalk change needs a release, not a database update. That matches how rules work.
- Licence terms differ per framework (OWASP content is CC BY-SA); the Curator records each and the documentation agent adds attribution. Owner question 5 in the WP 2.1 report.

## Alternatives considered

- **`crosswalk_entries` table loaded by `migrate`**: allows SQL joins, but duplicates compiled data and adds a load step; the coverage queries are small enough to do in memory.
- **One file and one sign-off for all crosswalks**: simpler bookkeeping, but one change forces re-approval of all seven.
- **Map everything to techniques only**: obligations such as "keep logs" are not attacks; forcing them onto techniques would be guesswork.
- **Free-text confidence**: unsortable and unauditable.
