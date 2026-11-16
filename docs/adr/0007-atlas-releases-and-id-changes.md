# ADR 0007: ATLAS releases, upgrades and changed IDs

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Loader built in WP 0.4; adoption tooling (`aegis-cli atlas diff`) in phase 1; first real upgrade follows the procedure below.

## Context

MITRE publishes a new ATLAS release roughly every month. Releases do more than add entries. Checking the pinned release 2026.10 against 2026.09 and 2026.06 on 2026-11-16 showed:

- **IDs disappear without a trace in the data.** 2026.10 removed `AML.T0024.000`, `AML.T0024.001`, `AML.T0024.002`, `AML.T0056` and `AML.T0057`; the 2026.07 to 2026.09 releases removed `AML.T0019`, `AML.T0058` and `AML.T0104`. The YAML file has no "deprecated", "revoked" or "replaced by" field.
- **Successors are only stated in prose.** The upstream `CHANGELOG.md` says, for example, that "Conversation Context and Memory" (`AML.T0085.002`) was "moved from LLM Data Leakage (AML.T0057)". For `AML.T0024.002` (Extract AI Model) no successor was found in the changelog summary.
- **UUIDs do not help.** Every object has a UUID, but no UUID survived an ID change between these releases.
- **Meaning drifts under unchanged IDs.** 14 objects kept their ID but changed name in 2026.10 alone. Some are cosmetic; others broaden the meaning, for example `AML.T0010` went from "AI Supply Chain Compromise" to "Supply Chain Compromise", and in 2026.08 `AML.T0072` went from "Reverse Shell" to "Cyber Communication Channel".
- **The data contains hostile text.** Case studies quote real attack payloads, for example an `<img src=...?secrets=...>` exfiltration tag inside `AML.T0077` and prompt-injection strings in case-study procedures. ADR 0011 covers how this is handled.

If AEGIS simply swapped in each new file, rules pointing at removed IDs would break, controls tied to a mitigation would lose their meaning, and old assessments would point at nothing.

## Decision

In plain words: AEGIS never downloads ATLAS by itself at run time. Each AEGIS release contains one exact, checked copy of ATLAS. Moving to a new ATLAS release is a deliberate update: we compare old and new, the Curator fixes rules and keeps a list of changed IDs, the product owner signs off, and then the update ships. Old results keep the IDs and ATLAS release they were made with and show what each ID is called now.

Technical detail:

**Pinning**
- The current release lives in `data/atlas/ATLAS-<release>.yaml` with its SHA-256 in `data/atlas/README.md` and as a constant in `aegis-data`. Only dated files are used; `dist/ATLAS-latest.yaml` upstream is a pointer, not data.
- `aegis-data` compiles the file into the program and checks its SHA-256 before parsing. A mismatch is an error, never a warning.
- `aegis-data` accepts format versions `6.1.x` only. Any other format version is an error that forces a conscious code change.
- Only the current release file is kept in `data/atlas/`. Earlier files stay in git history and in each installation's database.

**In the database**
- `aegis-cli migrate` loads the bundled release into the global ATLAS tables if that release is not there yet. Rows are keyed by (release, ID), so several releases live side by side.
- Every assessment, finding, snapshot, control and crosswalk view records which release it used.

**The ID-change map** (`data/atlas/id-changes.yaml`, curated, part of the signed rule-set bundle in ADR 0008)

```yaml
format: 1
changes:
  - from: AML.T0057
    to: [AML.T0085.002]
    release: "2026.10"          # first release in which `from` is absent
    source: "atlas-data CHANGELOG.md, 2026.10: \"moved from LLM Data Leakage (AML.T0057)\""
    note: ""
```

- `to` with one ID means replaced (renamed, moved or merged into). Several IDs means split. An empty list means removed with no successor.
- Rules: `from` must be absent from the current release; every ID reached by following `to` must exist in it; chains are followed (A to B in one release, B to C later gives A to C); cycles are an error. These are tested against the pinned file.
- Name-only changes under the same ID need no entry.
- `aegis-data` exposes `resolve(id) -> Current | Replaced(ids) | Removed | Unknown`. Everything that accepts an ATLAS ID from outside the current release goes through it.

**How each consumer stays valid**

| Consumer | Behaviour |
|---|---|
| Rules and crosswalks | Must use current IDs. Validation fails on a replaced or removed ID and the error names the successor ("AML.T0057 was replaced by AML.T0085.002 in 2026.10"). Split and removed IDs need a Curator decision |
| Stored findings, snapshots and history | Never rewritten. They keep the original ID and release. Screens and reports show "AML.T0057 (ATLAS 2026.09), now AML.T0085.002" using `resolve` |
| Controls (keyed by mitigation ID) | On upgrade, a per-tenant job re-points controls whose mitigation ID was replaced one-to-one and writes an audit entry; controls on split or removed IDs are marked "needs review" for the tenant, never deleted |
| External inputs (feeds, scanner tags, imported reports, crosswalk sources) | IDs are resolved on import. Replaced IDs are translated and the original kept; unknown IDs are kept as text and flagged |
| Assessments after upgrade | A per-tenant job re-runs every asset with the new rule set and release. The new snapshots are labelled "content upgrade" so trend charts show a step change with its reason |

**Adopting a new release** (target: within one month of upstream)
1. Download the dated file from `dist/v6/` and record its SHA-256 in `data/atlas/README.md`.
2. Run `aegis-cli atlas diff <old> <new>` (phase 1 tool). It lists: added, removed and renamed IDs; changed descriptions, platforms, maturity, tactics and mitigation links; and every rule, crosswalk row, detection and control that references a changed object.
3. The Curator updates `id-changes.yaml` from the diff and the upstream changelog, with a source for every entry; fixes rules and crosswalks; and re-confirms every rule whose technique changed meaning under the same ID.
4. CI validates everything against the new release (ADR 0008).
5. The product owner signs off the new rule-set version from a review sheet that lists all of the above.
6. AEGIS ships the new version. Installations pick it up on upgrade; `aegis-cli migrate` loads the release and the worker runs the re-pointing and re-assessment jobs.

The format change between 6.0.0 and 6.1.0 (new entity and software objects, renamed case-study date fields) means older releases cannot be parsed by the strict 6.1 model. The diff tool needs only IDs, names, descriptions and relationships, so it may read older files leniently; the runtime loader stays strict.

## Consequences

Good:
- Rules, controls and history never point at nothing. Every change of meaning passes through a person and a sign-off.
- Air-gapped self-hosted installs get ATLAS updates the same way as everything else: with an AEGIS upgrade.
- Old assessments remain exactly reproducible because their ATLAS release is still in the database.

Bad:
- AEGIS will lag upstream ATLAS by days to weeks. New techniques are not visible until we ship.
- The ID-change map is manual work each month, because upstream does not publish one in machine-readable form.
- Keeping every loaded release in the database grows the global tables by roughly 1 MB of text per release, which is negligible.

Disagreement with the plan, recorded here:
- WP 0.4 says "download and pin `dist/ATLAS-latest.yaml`". That file is a pointer; the dated release `ATLAS-2026.10.yaml` is already pinned in WP 0.1.
- The phase 0 exit says "counts matching the release manifest". The upstream `manifest.yaml` lists releases and file paths only, no counts. The loader tests instead assert counts measured independently from the pinned file (phase 0 handoff) plus the SHA-256.
- "ATLAS sync" in `aegis-worker` becomes a reviewed code release (ADR 0002).

## Alternatives considered

- **Automatic monthly sync at run time**: always current, but rules could silently change meaning or break, and nobody would have signed off what customers see.
- **Rewrite stored findings to new IDs on upgrade**: simpler queries, but destroys the audit trail of what was reported at the time.
- **Track objects by UUID across releases**: would be automatic if UUIDs were stable; they are not.
- **Infer successors automatically from text similarity**: useful as a hint in the diff report, but a guess cannot be the record.
