# ADR 0031: Config import goes through a review queue, never stores secret values, and never removes risk on its own

## Status

Proposed 2026-11-24 (Architect, WP 2b.1). Follows [ADR 0030](0030-config-import-before-live-discovery.md). Contract: [phase 2b handoff](../architecture/phase-2b-handoff.md). Related: [ADR 0011](0011-untrusted-input.md), [ADR 0027](0027-fact-age-and-clearing-facts.md).

## Context

Phase 2b reads files the customer already has (MCP client configs, MCP `tools/list` output, OAuth scope lists) and turns them into inventory facts. Three questions decide whether that makes facts better or just faster to get wrong: can a file change the inventory without a person looking, what happens to the secrets these files often contain, and can an import quietly make an asset look safer.

## Decision

In plain words: a file never writes to the inventory directly. It produces proposals that a person confirms or ignores. Secret values are never kept anywhere, only the fact that one was there. An import can add capabilities but never take one away; removing risk stays a human edit.

- **Review queue.** Each upload is an `import_run` (file name, size, SHA-256, kind, who, when; never the bytes). Parsing yields `import_proposals` with status `new`, `confirmed` or `ignored`. Only confirming writes to `assets`, `asset_attributes` or `asset_links`, through the same `aegis-db` functions as a manual edit, so audit and re-assessment are unchanged. Phase 5 discovery connectors reuse these two tables with a different `kind`; the plan's `discovered_assets` is this table.
- **Provenance.** A confirmed value is stored with `source: import` and `source_ref = "<file name, max 120 chars> sha256:<64 hex>"`, so the profile badge needs no join and survives the run's purge.
- **No secret values.** Parsers return key names and a `secret_present` flag, never values of `env`, `headers` or argument values. The raw file is dropped after parsing. The gate plants canary secrets and checks the database, logs and API replies for them.
- **Sets only grow.** For set-valued facts (`capabilities`), a proposal is `existing ∪ imported`. Values the user entered that the file lacks are shown as a note, not removed. Single-valued facts (bool, enum) may be proposed either way, since a person confirms each one.
- **Capability mapping comes from a signed catalogue** (WP 2b.2), compiled into `aegis-scan` like crosswalks (ADR 0028). Until it is signed, imports propose no `capabilities` and say so.

## Consequences

Good:
- Imported facts carry a file hash a reviewer can check, which is the proof ADR 0027 said self-confirmation lacks.
- No new secret store, no network, nothing a file can change unseen.
- Phase 5 discovery lands in the same queue and screens.

Bad:
- One more click than auto-apply. Bulk "confirm all" keeps it cheap.
- A capability that really went away must be removed by hand.
- Name matching to existing assets is exact (type plus case-insensitive name); near-duplicates become new assets unless the user picks a target.

## Alternatives considered

- **Auto-apply imports, undo later**: fastest, but a hostile or wrong file changes profiles before anyone looks.
- **Store the raw file encrypted, like evidence**: useful for re-parsing, but keeps customer secrets at rest. The SHA-256 is enough to prove which file it was.
- **Let imports replace sets**: matches the file exactly, but a partial `tools/list` would silently clear risky capabilities.
