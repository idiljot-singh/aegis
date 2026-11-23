# Phase 1 handoff: engine, database, API and first rule set

Instructions for the four people who start after WP 1.1: backend builder A (`aegis-engine`, WP 1.3, and `aegis-cli`, WP 1.6), backend builder B (`aegis-db`, WP 1.4), backend builder C (`aegis-api` and `aegis-net`, WP 1.5) and the Curator (WP 1.2).

Phase 1 goal: register an asset through the API and get a deterministic threat profile. Exit test: an API test creates two tenants, proves neither can read the other's data, and returns the expected profile for five reference agents (Part D5).

Read first: [ADR 0002](../adr/0002-workspace-and-crate-boundaries.md), [0004](../adr/0004-tenancy-and-row-level-security.md), [0005](../adr/0005-authentication-and-authorisation.md), [0006](../adr/0006-rules-only-mapping.md), [0008](../adr/0008-rule-format-and-versioning.md), [0009](../adr/0009-asset-model-and-vocabulary.md), [0010](../adr/0010-api-contract.md), [0011](../adr/0011-untrusted-input.md), [0013](../adr/0013-errors-logging-audit.md), [0015](../adr/0015-testing-and-quality-gates.md), [0016](../adr/0016-pipeline-and-platform-asset-types.md) and the five new records from this work package: [0017](../adr/0017-risk-scoring-model.md) (risk scores), [0018](../adr/0018-user-records-roles-and-invitations.md) (user records and roles), [0019](../adr/0019-rule-evaluation-clarifications.md) (rule evaluation clarifications), [0020](../adr/0020-same-origin-and-security-headers.md) (same origin and headers), [0021](../adr/0021-identity-provider-calls-through-aegis-net.md) (identity provider calls). The [data model](data-model.md) page shows the tables as diagrams.

## Ground rules for every builder

In plain words: work only in your own folders, check library versions instead of guessing, and treat this document as the contract. If something here is impossible or wrong, stop and say so in your report rather than inventing a different design.

- **Confirm, do not guess.** Where this document names a library, confirm its current version and API on docs.rs and its licence against `deny.toml` (permissive licences only). Record each choice in your report.
- **File ownership** (parallel worktrees; the orchestrator merges):

| Owner | Files |
|---|---|
| Builder A | `crates/aegis-engine/**` (including its `clippy.toml`, `build.rs`, `tests/`, `fuzz/`), `crates/aegis-cli/**` |
| Builder B | `crates/aegis-db/**`, `migrations/**` |
| Builder C | `crates/aegis-api/**`, `crates/aegis-net/**`, `docs/api/openapi.json` (generated) |
| Curator | `rules/**` except `rules/signoff.yaml`, `data/atlas/id-changes.yaml`, `docs/methodology/review-sheets/**` |
| Orchestrator only | `rules/signoff.yaml`, `STATUS.md`, root `Cargo.toml` (builders send the lines they need), `.github/**` |
| Nobody in phase 1 | `web/**` (notes for phase 2 are at the end), other `docs/**` |

- **Order.** The Curator commits `rules/ruleset.yaml` and a complete `rules/vocabulary.yaml` first (D2), because builders A and C compile against them. Until the rule set is complete and signed, programs run with `AEGIS_ALLOW_UNSIGNED_RULES=true` and engine semantics are tested against fixture rules (A13). Builder C starts from builder B's function signatures (B10) and can stub them until B merges.
- **Dependencies.** Root `Cargo.toml` additions go through the orchestrator. Expected new workspace dependencies (confirm versions): `tokio`, `axum`, `tower`, `tower-http`, `sqlx` (postgres, runtime-tokio, tls-rustls, uuid, chrono, json, migrate), `uuid` (v7, serde), `serde_json`, `secrecy`, `tracing`, `tracing-subscriber`, `utoipa` (and its axum integration if used), `openidconnect`, `reqwest` (rustls, only in `aegis-net`), `rand`, `base64`, `subtle` (constant-time compare), `clap` (CLI), `insta` (dev), `testcontainers` and its postgres module (dev). Any other dependency needs a line in your report saying why.
- **No secrets in the repository.** Development values contain `dev-only`.

---

## Part A: `aegis-engine` (WP 1.3) and `aegis-cli` (WP 1.6), builder A

### A1. Purpose

In plain words: the engine is the calculator at the centre of AEGIS. It reads the signed rule set and the list of allowed facts, takes a description of one asset and the things connected to it, and returns which ATLAS techniques apply, which ones cannot be decided yet and which question would settle them, the evidence for each, and a risk score. It never touches the network, the database, files, the clock or randomness, so the same input always gives exactly the same output.

`aegis-engine` is a pure crate (ADR 0002). It depends only on `aegis-data`, `serde`, `serde_json`, `serde-saphyr`, `sha2`, `thiserror` and `chrono` (no clock feature). Its `clippy.toml` is a copy of `crates/aegis-data/clippy.toml`. The purity check in CI already covers it by name.

### A2. Files

```
crates/aegis-engine/Cargo.toml
crates/aegis-engine/clippy.toml
crates/aegis-engine/build.rs               lists rules/mapping/*.yaml (ADR 0008, "Delivery into programs")
crates/aegis-engine/src/lib.rs             #![forbid(unsafe_code)]; public API (A12)
crates/aegis-engine/src/...                suggested modules: vocabulary, rules, validate, graph, derive, eval, score, output, bundle
crates/aegis-engine/tests/fixtures/...     small fixture vocabularies and rule sets for semantics tests
crates/aegis-engine/tests/golden/<case>/input.yaml
crates/aegis-engine/tests/golden.rs, semantics.rs, properties.rs, bundle.rs
crates/aegis-engine/tests/snapshots/       insta snapshots (YAML)
crates/aegis-engine/fuzz/                  cargo-fuzz crate with its own [workspace] table
```

`build.rs` emits `include_str!` entries for `rules/ruleset.yaml`, `rules/vocabulary.yaml`, `rules/coverage.yaml`, every `rules/mapping/*.yaml` (sorted by path) and `rules/signoff.yaml`; `data/atlas/id-changes.yaml` comes from `aegis_data::PINNED_ID_CHANGES`. It prints `cargo:rerun-if-changed=../../rules` and carries `#![allow(clippy::disallowed_methods)]` (it runs at build time only).

### A3. Vocabulary file

In plain words: the vocabulary is the one list of asset types, connection types and facts. The engine checks the file itself before checking any rule against it.

Format as in ADR 0009, with ADR 0016's two types and four links. Parsed with `deny_unknown_fields` everywhere. Validation (all errors collected, each with file and path):

1. `version` is an integer ≥ 1.
2. `asset_types` has exactly these nine keys: `agent`, `application`, `model`, `dataset`, `tool`, `mcp_server`, `knowledge_base`, `pipeline`, `ml_platform`. Each has `label` (1 to 80 characters) and `description` (1 to 500).
3. `links` entries `{ from, rel, to: [...] }` together give exactly this set of (from, rel, to) triples, no duplicates:
   - `agent uses {model, tool, mcp_server, knowledge_base, agent}`
   - `application uses {model, agent, tool, mcp_server, knowledge_base}`
   - `mcp_server provides tool`, `model trained_on dataset`, `knowledge_base built_from dataset`
   - `pipeline produces {model, knowledge_base}`, `pipeline consumes {dataset, model}`, `pipeline runs_on ml_platform`, `{model, dataset} stored_in ml_platform`
   A change to this set needs an ADR, so the engine pins it as a constant and compares.
4. `value_sets`: names and value keys are `snake_case` (`^[a-z][a-z0-9_]{0,63}$`); each value has `label` (1 to 80) and `description` (1 to 500); at most 64 values per set.
5. `attributes`: name `snake_case` as above; `type` is `bool`, `enum`, `set` or `integer`; `enum` and `set` have `values` (a value-set name or an inline map) and no `min`/`max`; `integer` has `min` and `max` with `min ≤ max` and no `values`; `bool` has neither; `applies_to` non-empty, no duplicates, known types; `label` 1 to 80; `question` 1 to 300 (required unless `derived`); `help` up to 1,000; `derived` and `deprecated` optional booleans.
6. Exactly one attribute is `derived: true`: `effective_capabilities`, type `set`, values `capability`, `applies_to: [agent]`. Attribute `capabilities` must exist with type `set`, values `capability`, and `applies_to` containing `agent`, `tool` and `mcp_server`.
7. Every name reserved in ADR 0009's starting list exists with the type and `applies_to` given there (a rename is an error; the Curator may add values and attributes). `data_sensitivity` must exist as `enum` with exactly the values `public`, `internal`, `confidential`, `restricted` and `applies_to` containing every type (ADR 0017 depends on it).
8. File size at most 1 MiB.

### A4. Rule files, grammar and validation

In plain words: the rule format is the one in ADR 0008, with the clarifications of ADR 0019. This section lists every check in one place so the validator and the Curator work from the same list.

Grammar: ADR 0008 "A rule" and "Condition grammar", unchanged. YAML parsing uses the same strict `serde-saphyr` settings as `aegis-data` (no anchors, aliases or merge keys; one document; depth limit 32 for rule files because conditions nest), with `deny_unknown_fields`. A condition map with zero or more than one shape key is an error.

Validation produces `ValidatedRuleSet` or `RuleErrors { errors: Vec<RuleError> }` with every problem. `RuleError { file: String, rule: Option<String>, path: String, code: RuleErrorCode, message: String }`; `path` is like `when.all[2].not.attr`. Checks:

| # | Check | Code |
|---|---|---|
| 1 | Each file is valid YAML, at most 1 MiB, no unknown fields | `yaml`, `too_large`, `unknown_field` |
| 2 | `ruleset.yaml`: `schema` is 1; `id` matches `^[a-z0-9-]{3,40}$`; `version` is semantic `MAJOR.MINOR.PATCH` (digits, no leading zeros, no pre-release); `atlas_release` equals `aegis_data::PINNED_RELEASE`; `vocabulary` equals the vocabulary's `version`; `title` 1 to 120 | `header` |
| 3 | Rule `id` matches `^R-[0-9]{4}$`, unique across all mapping files; `title` 1 to 120 characters, no line breaks; `rationale` 20 to 1,200 characters after trimming | `rule_id`, `duplicate_id`, `title`, `rationale` |
| 4 | `applies_to` non-empty, no duplicates, known types | `applies_to` |
| 5 | Condition well formed; `all`/`any` have 1 to 64 items; nesting depth ≤ 8 (the root `when` is depth 1); ≤ 64 condition nodes per rule (every map counts as one node) | `condition`, `too_deep`, `too_many_nodes` |
| 6 | Attribute known; not deprecated in an active rule; applies to every type in `applies_to` (inside `linked.where`, to the linked `type`); operator allowed for its type; value of the right type, in the allowed values or `min`..`max`; value lists non-empty with no duplicates (ADR 0019) | `unknown_attribute`, `deprecated_attribute`, `not_applicable`, `bad_operator`, `bad_value` |
| 7 | `linked`: the (each `applies_to` type, `rel`, `type`) triple is allowed by the vocabulary; no `linked` inside `linked.where` | `bad_link`, `nested_linked` |
| 8 | Each technique is a `TechniqueId` that is current in the pinned release. Otherwise the message uses `IdChanges::resolve`: "AML.T0057 was replaced by AML.T0085.002 in ATLAS 2026.10", "... was removed in ATLAS 2026.10 with no successor", or "... is not an ATLAS technique". Non-empty, no duplicates | `technique` |
| 9 | Each reference is either `atlas:` with an ID current in the release (any kind), or `url:` starting `https://`, at most 2,048 characters, with `title` 1 to 200 characters | `reference` |
| 10 | No two active rules have identical `applies_to` (as sets), `when` (structurally equal after parsing) and `techniques` (as sets) | `duplicate_rule` |
| 11 | Coverage: every technique and sub-technique in the release is referenced by at least one active rule or listed in `coverage.yaml` `not_decidable` with a reason of at least 20 characters, never both; `coverage.yaml` `atlas_release` equals the pinned release; no unknown IDs in it | `coverage` |
| 12 | A `derived` attribute inside `linked.where` (ADR 0019) | `derived_in_linked` |
| 13 | `severity` is one of `info`, `low`, `medium`, `high`, `critical` | `severity` |
| 14 | Retired rules (`status: retired`): only `id` and `title` are validated; they still count for check 3 (IDs never reused) | — |

After validation, rules are held sorted by rule ID regardless of file order, so file order can never change output.

**Bundle fingerprint and sign-off**: exactly as ADR 0008 "Bundle hash and sign-off". `rules/signoff.yaml` is parsed with `deny_unknown_fields` into entries `{ rule_set, version, bundle_sha256, atlas_release, approved_by, approved_on, review_sheet }`; versions must be unique. The bundle is *signed* when an entry has the same `rule_set`, `version` and `bundle_sha256` as the compiled bundle.

### A5. Asset graph input

In plain words: the engine is given one asset and everything it points to, up to two steps away, with every fact and where it came from. The same structure is used by the database (from stored assets) and by the offline command-line tool (from a YAML file).

Types (shapes are binding, names of private helpers are yours):

```rust
// Interface specification, not code to paste.
pub struct AssetGraphInput {
    pub format: u32,                      // must be 1
    pub focus: String,                    // asset ID being assessed
    pub assets: Vec<AssetInput>,
    pub links: Vec<LinkInput>,
}
pub struct AssetInput {
    pub id: String,                       // UUID string from the database, or ^[a-z0-9][a-z0-9-]{0,63}$ in offline files
    pub asset_type: String,               // serialised as "type"
    pub name: String,                     // 1..=200 chars, shown in evidence; never tested by rules
    pub attributes: BTreeMap<String, AttributeInput>,
}
pub struct AttributeInput {
    pub value: serde_json::Value,         // encoding per ADR 0009
    pub source: Source,                   // manual | scan | discovery | import | mcp | api
    pub source_ref: Option<String>,       // <= 200 chars
    pub set_by: Option<String>,           // user or token ID, <= 64 chars
    pub set_at: Option<String>,           // RFC 3339 UTC, given by the caller (no clock in the engine)
}
pub struct LinkInput { pub from: String, pub rel: String, pub to: String }
```

`validate_graph(input, &Vocabulary) -> Result<ValidatedAssetGraph, GraphErrors>` checks, collecting all errors:
- `format` is 1; `focus` names an asset in `assets`.
- Asset IDs unique and well formed; types known; `name` length.
- Each attribute: known name; applies to the asset's type; not `derived`; value of the declared type; enum and set values allowed (deprecated values are accepted, ADR 0009); integers within `min`..`max`; sets without duplicates (a duplicate is an error, not silently removed) and at most 64 items. Values are normalised: sets sorted ascending.
- Each link: both ends exist; (from type, rel, to type) allowed by the vocabulary; `from ≠ to`; no duplicate (from, rel, to).
- Every asset is reachable from `focus` by at most two outgoing links, and every link starts at `focus` or at an asset one step from it. The caller supplies exactly the two-step outgoing neighbourhood (B11); extra assets are an error so the stored input is exactly what was used.
- Limits: at most 20,000 assets and 50,000 links per graph, at most 64 attributes per asset.

Offline YAML file for `aegis-cli assess` and golden tests (one file may hold several assets to assess):

```yaml
format: 1
assets:
  - id: ra1-agent
    type: agent
    name: Support inbox assistant
    attributes:
      autonomy: autonomous
      capabilities: [send_message]
links:
  - { from: ra1-agent, rel: uses, to: ra1-model }
```

In offline files attributes are plain values; the CLI fills `source: import`, `source_ref: <file name>`, `set_by: null`, `set_at: null`. For each asset assessed, the CLI builds that asset's two-step outgoing neighbourhood from the file and calls `validate_graph`. File limit 4 MiB, at most 2,000 assets and 10,000 links.

### A6. The derived attribute

`effective_capabilities` is computed for the focus asset only, and only when it is an `agent`, before rules run (ADR 0009, ADR 0019):
- Sources: the agent's own `capabilities`; `capabilities` of each tool it `uses`; `capabilities` of each MCP server it `uses`; `capabilities` of each tool those servers `provide`.
- For each value of the `capability` value set: *present* if any source that has `capabilities` contains it; otherwise *unknown* if any source lacks `capabilities`; otherwise *absent*.
- *Wholly missing* when the agent's own `capabilities` is missing and it has no `uses` link to a tool or MCP server.
- Agents reached through `agent uses agent` are not sources.
- Its provenance in evidence is `derived` with the list of sources (asset ID and whether each had `capabilities`), sorted by asset ID.

### A7. Evaluation semantics

In plain words: every condition comes out as true, false or unknown. Unknown means a fact needed to decide it has not been given. A rule whose condition is unknown produces an "undetermined" finding together with the question that would settle it, which is how undetermined findings reach the threat profile.

For each active rule, in rule-ID order, whose `applies_to` contains the focus asset's type, evaluate `when` against the focus asset. Every child is always evaluated (no short-circuit) so evidence is complete and in a fixed order.

| Node | Result |
|---|---|
| `attr` test, attribute present | operator result per ADR 0008 (true or false) |
| `attr` test, attribute missing | unknown |
| `attr` test on `effective_capabilities` | ADR 0019 truth table |
| `known: true/false` | true or false, never unknown |
| `all` | false if any child false; else unknown if any unknown; else true |
| `any` | true if any child true; else unknown if any unknown; else false |
| `not` | swaps true and false; unknown stays unknown |
| `linked` | over outgoing links of `rel` to assets of `type`, in ascending asset-ID order: true if `where` is true for any; else unknown if unknown for any; else false. No such link: false. No `where`: true if any such link exists |

Outcome per rule:

| `when` | Finding | `missing_attributes` |
|---|---|---|
| true | one finding per technique of the rule, status `applies` | empty |
| unknown | one finding per technique, status `undetermined` | every attribute that was missing anywhere in this rule's evaluation, written `<attribute>` for the focus asset and `<type>:<asset id>.<attribute>` for a linked asset (ADR 0008), plus the missing sources of `effective_capabilities` (ADR 0019); sorted, no duplicates |
| false | none; the evaluation is still recorded | — |

Note that `missing_attributes` lists every missing fact in the rule, including ones inside a branch that did not decide the result. That is deliberate: answering any of them may settle the rule.

Per technique, the profile combines findings (ADR 0008): status `applies` if any finding applies, else `undetermined`; severity is the highest among findings with that status; `rule_ids` lists those findings' rules.

**Questions.** The output lists one question per distinct missing fact across all undetermined findings, plus one for `data_sensitivity` when the score assumed it (ADR 0017). Each question has the subject (asset ID, type, name), the attribute, its vocabulary `label` and `question`, the techniques and rules it would help settle (sorted), and `used_by_score: bool`. For a missing source of `effective_capabilities`, the question is that source's `capabilities` question. Questions are sorted by subject asset ID (focus first), then attribute name.

**Mitigations.** For each technique in the profile, the engine lists `atlas.mitigations_for(technique)` (ID, name, and the link description, which is untrusted ATLAS text) with the asset's control state for that mitigation (phase 1: always `not_recorded`).

### A8. Output types

```rust
// Interface specification, not code to paste. All Vec fields are sorted as stated; maps are BTreeMap.
pub struct Assessment {
    pub output_format: u32,                       // 1
    pub engine_version: &'static str,             // env!("CARGO_PKG_VERSION")
    pub scoring_version: u32,                     // SCORING_VERSION (ADR 0017)
    pub rule_set: RuleSetRef,                     // id, version, bundle_sha256 (hex), signed: bool
    pub atlas_release: String,
    pub vocabulary_version: u32,
    pub asset: AssetRef,                          // id, type, name of the focus asset
    pub effective_capabilities: Option<DerivedSet>, // agents only; per value present|absent|unknown, plus sources
    pub evaluations: Vec<RuleEvaluation>,         // by rule_id
    pub findings: Vec<Finding>,                   // by technique_id, then rule_id
    pub techniques: Vec<TechniqueResult>,         // by technique_id
    pub questions: Vec<Question>,
    pub score: AssetScore,
}
pub struct RuleEvaluation { pub rule_id: String, pub title: String, pub result: Tri, pub evidence: Vec<Evidence> }
pub enum Tri { True, False, Unknown }             // serialised "true" | "false" | "unknown"
pub struct Evidence {
    pub path: String,                             // "when", "when.all[1]", "when.all[2].linked.where.any[0]"
    pub subject: String,                          // "self" or "<type>:<asset id>"
    pub node: NodeKind,                           // all | any | not | attr | linked
    pub attribute: Option<String>,
    pub operator: Option<String>,                 // is | in | contains | contains_any | contains_all | at_least | at_most | known
    pub expected: Option<serde_json::Value>,
    pub actual: Actual,                           // { "value": <json> } | "missing" | { "derived": {...} } | { "linked_count": n }
    pub provenance: Option<Provenance>,           // source, source_ref, set_by, set_at; "derived" for effective_capabilities
    pub result: Tri,
}
pub struct Finding {
    pub technique_id: String, pub rule_id: String,
    pub status: FindingStatus,                    // applies | undetermined
    pub severity: Severity,                       // info | low | medium | high | critical
    pub rationale: String,
    pub references: Vec<RuleReference>,
    pub missing_attributes: Vec<String>,
}
pub struct TechniqueResult {
    pub technique_id: String, pub name: String,   // name from the release used
    pub tactic_ids: Vec<String>,                  // matrix order
    pub maturity: String,                         // Feasible | Demonstrated | Realized
    pub status: FindingStatus, pub severity: Severity, pub rule_ids: Vec<String>,
    pub score: TechniqueScore,                    // ADR 0017 calculation, every field
    pub mitigations: Vec<MitigationRef>,          // id, name, control_state
}
pub struct AssetScore {
    pub total: u32, pub potential: u32,
    pub rating: Rating, pub potential_rating: Rating,  // critical | high | medium | low | none
    pub assumptions: Vec<Assumption>,             // { attribute: "data_sensitivity", assumed: "restricted", reason }
}
```

Evidence for a `linked` node: the node itself (with `actual: { "linked_count": n }`), then each linked asset's `where` subtree with `subject` set to that asset, in ascending asset-ID order.

### A9. Risk scoring

Implement ADR 0017 exactly: weights, `I = S × L × D`, `R = (I × F + 3) / 4`, totals, ratings, assumptions. Integer types only (`u32`). `D` is read from the focus asset's own `data_sensitivity`. `F` comes from the `ControlStates` argument (phase 1 callers pass an empty map, so `F = 4` and every `mitigations[].control_state` is `not_recorded`).

### A10. Determinism requirements

These are tested (A13) and reviewed at the gate:
1. No `HashMap`, `HashSet`, floating point, clock, randomness, environment or I/O in non-build code (clippy configuration plus CI purity check).
2. Output is serialised with `serde_json` in struct field declaration order; maps are `BTreeMap`; every `Vec` is sorted as stated in A8. The engine exports `fn canonical_json<T: Serialize>(&T) -> Vec<u8>` (compact, no trailing newline) and `fn sha256_hex(&[u8]) -> String`; the database stores `input_sha256` and `output_sha256` computed this way.
3. The output contains no time, no random ID and no machine-specific value. `engine_version` is a compile-time constant.
4. Input order never matters: shuffling assets, links, attribute map order, set value order, mapping file order or rule order within files gives byte-identical output.
5. Re-running a stored `input_graph` (parsed back into `AssetGraphInput`) through the same engine version and bundle reproduces `output_sha256` exactly.

### A11. IDs that changed upstream

`IdChanges::resolve` in `aegis-data` picks `since_release` by comparing release names as text (carry-over L2 in `STATUS.md`). **The engine does not depend on that ordering for any result.** It calls `resolve` only to build the wording of validation errors (A4 checks 8 and 9) and never stores or compares `since_release`. Text comparison is correct for every release name that exists today (`YYYY.MM` and `YYYY.MM.N` with one-digit `N`) and only goes wrong for two-digit point releases such as `2026.10.10`. The fix (compare year, month and point number as integers) remains assigned to WP 1.2 in `STATUS.md`; whoever makes it adds a test with `2026.10.9` and `2026.10.10`.

### A12. Public API

```rust
// Interface specification, not code to paste.
pub const ENGINE_VERSION: &str;
pub const SCORING_VERSION: u32 = 1;

/// The compiled-in bundle, validated against aegis_data::pinned() and pinned_id_changes(), built once.
pub fn bundled() -> Result<&'static Bundle, &'static BundleError>;
pub struct Bundle {
    pub rules: ValidatedRuleSet,
    pub vocabulary: Vocabulary,
    pub fingerprint_hex: String,
    pub signoff: Option<Signoff>,             // matching entry from rules/signoff.yaml, if any
}
/// Validate a bundle given as (repository path, bytes) pairs. Used by bundled(), `aegis-cli rules check` and the fuzz target.
pub fn validate_bundle(files: &[(String, Vec<u8>)], atlas: &Atlas, id_changes: &IdChanges) -> Result<Bundle, BundleError>;
pub fn fingerprint(files: &[(String, Vec<u8>)], atlas_sha256_hex: &str) -> String;

pub fn validate_graph(input: AssetGraphInput, vocabulary: &Vocabulary) -> Result<ValidatedAssetGraph, GraphErrors>;
pub fn parse_offline_file(bytes: &[u8]) -> Result<OfflineFile, GraphErrors>;
pub fn offline_graph(file: &OfflineFile, focus: &str) -> Result<AssetGraphInput, GraphErrors>;

pub fn assess(graph: &ValidatedAssetGraph, bundle: &Bundle, atlas: &Atlas, controls: &ControlStates) -> Assessment;
pub type ControlStates = BTreeMap<String /* mitigation ID */, ControlState>; // not_recorded | implemented | verified

impl Vocabulary {
    pub fn version(&self) -> u32;
    pub fn validate_attribute(&self, asset_type: &str, name: &str, value: &serde_json::Value) -> Result<serde_json::Value /* normalised */, AttributeError>;
    pub fn link_allowed(&self, from_type: &str, rel: &str, to_type: &str) -> bool;
    pub fn to_api(&self) -> VocabularyDoc;   // serialisable form for GET /api/v1/vocabulary
}
impl ValidatedRuleSet { pub fn id(&self) -> &str; pub fn version(&self) -> &str; pub fn rules(&self) -> &[Rule]; }
```

`assess` never panics and never returns an error (ADR 0006 guarantee 3). `BundleError` wraps `RuleErrors` and vocabulary errors; `GraphErrors` lists `{ path, code, message }` items, with `path` like `assets[3].attributes.autonomy`, and is what the API turns into `422 validation_failed` entries.

### A13. Tests

In plain words: the reviewed "expected output" files pin the engine's behaviour exactly, and property tests prove the promises (same answer every time, rules only add) directly.

- **Semantics** (`tests/semantics.rs`, fixture bundles under `tests/fixtures/`): the three-valued truth tables for `all`, `any`, `not`, `linked`; every operator on present, missing and wrong-type-impossible values; `effective_capabilities` truth table from ADR 0019 including "wholly missing" and a tool with missing `capabilities`; `missing_attributes` naming for linked assets; technique combination; question list; scoring worked example from ADR 0017 (both variants).
- **Validation** (`tests/bundle.rs`): one failing fixture per check in A4 and per vocabulary check in A3, asserting the error `code` and `path`; a test that the shipped bundle (`bundled()`) validates against the pinned release and, once WP 1.2b is done, is signed.
- **Golden** (`tests/golden.rs`): the five reference cases from Part D5 in `tests/golden/ra-1-support-inbox/input.yaml` ... `ra-5-public-chatbot/input.yaml`. The test assesses every asset in each file against `bundled()` and records one insta YAML snapshot per (case, asset) named `golden__<case>__<asset id>.snap`. Case files are included with `include_str!` from a fixed list in the test (no directory reading). Snapshot updates are reviewed like rule changes (ADR 0015) and are accepted only after the rule set they reflect is signed off.
- **Properties** (`tests/properties.rs`): for every golden case: assess twice gives identical bytes; reversed and rotated orders of assets, links, attributes, set values and mapping files give identical bytes; removing any one rule from the bundle never adds a finding and never changes another rule's finding (monotonicity); round-trip of `input_graph` through JSON reproduces `output_sha256`.
- **Fuzz** (`fuzz/fuzz_targets/`): `rule_bundle` takes arbitrary bytes, splits them into up to eight files at `\0` bytes (first file `rules/ruleset.yaml`, second `rules/vocabulary.yaml`, third `rules/coverage.yaml`, rest `rules/mapping/f<n>.yaml`), and calls `validate_bundle` with the pinned ATLAS; `offline_file` feeds bytes to `parse_offline_file` and, if that succeeds, `validate_graph` and `assess` for every asset. Seed corpora: the real `rules/` files and the golden inputs. Pass: no panic, no timeout over 1 s per input, at 60 s per target in CI and 1 hour per target at the gate (ADR 0015).

### A14. `aegis-cli` (WP 1.6)

In plain words: one command-line program for operators and the Curator. Most commands talk to the database with the owner role; `assess`, `rules` and `atlas diff` work entirely offline.

`#![allow(clippy::print_stdout, clippy::print_stderr)]` at crate level. `clap` with subcommands. Exit codes: 0 success, 1 runtime failure, 2 invalid input or arguments, 3 rule bundle invalid or unsigned.

| Command | Database | Behaviour |
|---|---|---|
| `aegis-cli assess <file.yaml> [--asset <id>] [--format json\|yaml\|text] [--allow-unsigned]` | none, no network | Assesses every asset in the file (or one), in ascending asset-ID order. `json` prints `{ "assessments": [ ... ] }` with each `Assessment` in canonical form; `yaml` the same as YAML; `text` a readable summary (technique, status, score, questions). Refuses with exit 3 when the compiled bundle is unsigned unless `--allow-unsigned`, in which case every output carries `signed: false` |
| `aegis-cli rules check [--dir <path>]` | none | Reads the bundle files from disk (default: `rules/` and `data/atlas/id-changes.yaml` relative to the current directory), runs `validate_bundle`, prints every error as `file:rule:path: code: message`, exit 0 or 3 |
| `aegis-cli rules fingerprint [--dir <path>]` | none | Prints the bundle fingerprint and whether `signoff.yaml` matches |
| `aegis-cli rules sheet [--dir <path>] [--since <old dir>] --out <file.md>` | none | Writes the review sheet skeleton (Part D3) from the bundle: every rule in read-aloud form with ATLAS names, coverage list, vocabulary changes, ID-change entries, and, with `--since`, what was added, changed and retired |
| `aegis-cli atlas diff <old.yaml> <new.yaml>` | none | ADR 0007 step 2. Reads the old file leniently (IDs, names, descriptions, relationships only); lists added, removed and renamed IDs, changed descriptions, maturity, platforms, tactics and mitigation links, and every rule, coverage entry and ID-change entry that references a changed object |
| `aegis-cli migrate` | owner | B12 |
| `aegis-cli tenant create --name <name> --admin-email <email> [--invite-days <1..30>]` | owner | Creates the tenant and an admin invitation (default 7 days) and audits `tenant.create`. With `AEGIS_EDITION=self_hosted`, refuses when a tenant already exists. Prints the tenant ID |
| `aegis-cli purge-expired` | owner | Deletes sessions past `expires_at` or `idle_expires_at` and login attempts past `expires_at`. Prints counts. Run on a schedule by the operator until the worker takes it over (ADR 0014) |

Owner commands read `AEGIS_OWNER_DATABASE_URL` from the environment and never print it. The CLI loads the bundle through `aegis_engine::bundled()` (the compiled-in rules), except `rules check|fingerprint|sheet`, which read the given directory.

### A15. Done when

- A3 to A14 implemented; all tests in A13 pass; clippy and fmt clean; purity check passes for `aegis-engine`.
- Report: library versions, anything in ADR 0008, 0017 or 0019 that could not be implemented as written, and fuzz results if you could run them (Linux and nightly only).

---

## Part B: `aegis-db` (WP 1.4), builder B

### B1. Purpose

In plain words: this crate is the only door to the database. It makes sure every piece of customer work happens inside a transaction that names the customer, so the database itself hides every other customer's rows. It also holds the shared operations (register an asset, run an assessment, write the audit log) so the API, the MCP server and the CLI behave the same.

Files:

```
migrations/0001_foundation.sql ... 0008_functions.sql   (B2 to B8)
crates/aegis-db/Cargo.toml, src/lib.rs (#![forbid(unsafe_code)]) and modules
crates/aegis-db/tests/            testcontainers suites, all #[ignore = "needs docker"]
```

Migrations are embedded with `sqlx::migrate!("../../migrations")` and run only by `aegis-cli migrate` as `aegis_owner`. Use compile-time-checked queries (`sqlx::query!`) with `SQLX_OFFLINE=true` and the `.sqlx/` folder committed, or explain in the report why not.

### B2. Database roles and grants

`aegis_owner` (`LOGIN BYPASSRLS`) owns everything and runs migrations. `aegis_app` (`LOGIN NOBYPASSRLS NOSUPERUSER NOCREATEDB NOCREATEROLE`) is what servers use. Both are created outside migrations (dev: `deploy/postgres/init/01-roles.sh`; production: WP 8.1).

| Table | Kind | `aegis_app` privileges |
|---|---|---|
| `atlas_versions`, `atlas_tactics`, `atlas_techniques`, `atlas_mitigations`, `atlas_mitigation_links`, `atlas_case_studies`, `rule_sets`, `signoffs`, `_sqlx_migrations` | global | `SELECT` (none on `_sqlx_migrations`) |
| `tenants` | per tenant (by `id`) | `SELECT`, `UPDATE (name, updated_at)` |
| `users` | per tenant | `SELECT`, `UPDATE (email, display_name, role, last_login_at, updated_at)`, `DELETE` |
| `invitations` | per tenant | `SELECT`, `INSERT`, `UPDATE (revoked_at)` |
| `sessions` | per tenant | `SELECT`, `INSERT`, `UPDATE (last_seen_at, idle_expires_at)`, `DELETE` |
| `api_tokens` | per tenant | `SELECT`, `INSERT`, `UPDATE (last_used_at, revoked_at, revoked_by)` |
| `assets` | per tenant | `SELECT`, `INSERT`, `UPDATE (name, description, owner_user_id, tags, updated_at, deleted_at)` |
| `asset_attributes` | per tenant | `SELECT`, `INSERT`, `UPDATE`, `DELETE` |
| `asset_links` | per tenant | `SELECT`, `INSERT`, `DELETE` |
| `assessments`, `assessment_findings`, `assessment_snapshots` | per tenant, append-only | `SELECT`, `INSERT` |
| `audit_log` | per tenant, append-only | `SELECT`, `INSERT` |
| `login_attempts` | pre-sign-in | `SELECT`, `INSERT`, `UPDATE`, `DELETE` |

No `jobs` table in phase 1: there is no worker yet (ADR 0014 applies when phase 4 adds it). `aegis_app` has no `INSERT` on `users` (ADR 0018) and no `TRUNCATE`, `REFERENCES` or `TRIGGER` anywhere.

### B3. `0001_foundation.sql`

```sql
-- Functions created by aegis_owner are not executable by PUBLIC unless granted.
ALTER DEFAULT PRIVILEGES FOR ROLE aegis_owner REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;

CREATE FUNCTION aegis_current_tenant() RETURNS uuid
  LANGUAGE sql STABLE
  AS $$ SELECT NULLIF(current_setting('aegis.tenant_id', true), '')::uuid $$;

-- UUID v7 for rows created inside SECURITY DEFINER functions (application code generates its own).
CREATE FUNCTION aegis_uuid_v7() RETURNS uuid
  LANGUAGE sql VOLATILE
  AS $$
    SELECT encode(
      set_bit(set_bit(
        overlay(uuid_send(gen_random_uuid())
                placing substring(int8send((extract(epoch FROM clock_timestamp()) * 1000)::bigint) FROM 3)
                FROM 1 FOR 6),
        52, 1), 53, 1), 'hex')::uuid
  $$;

CREATE FUNCTION aegis_text_array_ok(a text[], max_items int, max_len int) RETURNS boolean
  LANGUAGE sql IMMUTABLE
  AS $$ SELECT cardinality(a) <= max_items
           AND NOT EXISTS (SELECT 1 FROM unnest(a) t WHERE t IS NULL OR char_length(t) NOT BETWEEN 1 AND max_len) $$;

CREATE FUNCTION aegis_reject_change() RETURNS trigger
  LANGUAGE plpgsql
  AS $$ BEGIN
    RAISE EXCEPTION '% is append-only', TG_TABLE_NAME USING ERRCODE = 'insufficient_privilege';
  END $$;

GRANT EXECUTE ON FUNCTION aegis_current_tenant(), aegis_text_array_ok(text[], int, int) TO aegis_app;
```

A test confirms `aegis_uuid_v7()` returns version 7 values that sort by creation time.

### B4. Global tables: `0002_atlas.sql` and `0003_rule_sets.sql`

In plain words: ATLAS and the signed rule-set record are the same for every customer, so they live once. Rows are keyed by ATLAS release so old assessments keep pointing at what they used (ADR 0007). Entities and software are not loaded in phase 1 because nothing reads them; the phase that adds a screen for them adds the tables.

```sql
CREATE TABLE atlas_versions (
  release        text PRIMARY KEY CHECK (release ~ '^[0-9]{4}\.[0-9]{2}(\.[0-9]{1,3})?$'),
  format_version text NOT NULL,
  sha256         bytea NOT NULL UNIQUE CHECK (octet_length(sha256) = 32),
  modified       date NOT NULL,
  loaded_at      timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE atlas_tactics (
  release     text NOT NULL REFERENCES atlas_versions (release),
  id          text NOT NULL CHECK (id ~ '^AML\.TA[0-9]{4}$'),
  position    int  NOT NULL CHECK (position >= 1),
  name        text NOT NULL,
  description text NOT NULL,               -- untrusted ATLAS Markdown, verbatim
  refs        jsonb NOT NULL,              -- [{id, title, url}]
  created     date NOT NULL,
  modified    date NOT NULL,
  PRIMARY KEY (release, id),
  UNIQUE (release, position)
);

CREATE TABLE atlas_techniques (
  release     text NOT NULL REFERENCES atlas_versions (release),
  id          text NOT NULL CHECK (id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  parent_id   text NULL,
  name        text NOT NULL,
  description text NOT NULL,
  refs        jsonb NOT NULL,
  maturity    text NOT NULL CHECK (maturity IN ('Feasible', 'Demonstrated', 'Realized')),
  platforms   text[] NOT NULL CHECK (cardinality(platforms) >= 1),
  tactic_ids  text[] NOT NULL CHECK (cardinality(tactic_ids) >= 1),   -- matrix order
  created     date NOT NULL,
  modified    date NOT NULL,
  PRIMARY KEY (release, id),
  FOREIGN KEY (release, parent_id) REFERENCES atlas_techniques (release, id)
);

CREATE TABLE atlas_mitigations (
  release          text NOT NULL REFERENCES atlas_versions (release),
  id               text NOT NULL CHECK (id ~ '^AML\.M[0-9]{4}$'),
  name             text NOT NULL,
  description      text NOT NULL,
  refs             jsonb NOT NULL,
  categories       text[] NOT NULL,
  lifecycle_phases text[] NOT NULL,
  created          date NOT NULL,
  modified         date NOT NULL,
  PRIMARY KEY (release, id)
);

CREATE TABLE atlas_mitigation_links (
  release       text NOT NULL,
  mitigation_id text NOT NULL,
  technique_id  text NOT NULL,
  description   text NOT NULL,
  PRIMARY KEY (release, mitigation_id, technique_id),
  FOREIGN KEY (release, mitigation_id) REFERENCES atlas_mitigations (release, id),
  FOREIGN KEY (release, technique_id)  REFERENCES atlas_techniques (release, id)
);
CREATE INDEX atlas_mitigation_links_by_technique ON atlas_mitigation_links (release, technique_id);

CREATE TABLE atlas_case_studies (
  release           text NOT NULL REFERENCES atlas_versions (release),
  id                text NOT NULL CHECK (id ~ '^AML\.CS[0-9]{4}$'),
  name              text NOT NULL,
  description       text NOT NULL,
  refs              jsonb NOT NULL,
  kind              text NOT NULL CHECK (kind IN ('Exercise', 'Incident')),
  target            text NOT NULL,
  actor             text NULL,
  reporter          text NULL,
  start_date        date NOT NULL,
  start_granularity text NOT NULL CHECK (start_granularity IN ('Year', 'Month', 'Day')),
  end_date          date NULL,
  end_granularity   text NULL CHECK (end_granularity IN ('Year', 'Month', 'Day')),
  procedure         jsonb NOT NULL,        -- [{step_id, technique_id, tactic_id, description, leads_to}] in file order
  technique_ids     text[] NOT NULL,       -- distinct, ascending
  created           date NOT NULL,
  modified          date NOT NULL,
  PRIMARY KEY (release, id)
);

CREATE TABLE rule_sets (
  bundle_sha256      bytea PRIMARY KEY CHECK (octet_length(bundle_sha256) = 32),
  id                 text NOT NULL CHECK (id ~ '^[a-z0-9-]{3,40}$'),
  version            text NOT NULL CHECK (char_length(version) BETWEEN 5 AND 64),
  title              text NOT NULL,
  atlas_release      text NOT NULL REFERENCES atlas_versions (release),
  vocabulary_version int  NOT NULL CHECK (vocabulary_version >= 1),
  loaded_at          timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE signoffs (
  content_kind  text NOT NULL CHECK (content_kind IN ('rule_set')),   -- phase 2 adds crosswalk kinds
  content_id    text NOT NULL,
  version       text NOT NULL,
  bundle_sha256 bytea NOT NULL UNIQUE CHECK (octet_length(bundle_sha256) = 32),
  atlas_release text NOT NULL,
  approved_by   text NOT NULL CHECK (char_length(approved_by) BETWEEN 1 AND 200),
  approved_on   date NOT NULL,
  review_sheet  text NOT NULL CHECK (char_length(review_sheet) BETWEEN 1 AND 300),
  loaded_at     timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (content_kind, content_id, version)
);

GRANT SELECT ON atlas_versions, atlas_tactics, atlas_techniques, atlas_mitigations,
  atlas_mitigation_links, atlas_case_studies, rule_sets, signoffs TO aegis_app;
```

`rule_sets` is keyed by fingerprint, not by version, so a development build with unsigned edits under an unchanged version number cannot collide with the signed one.

### B5. Per-tenant tables: `0004_tenancy.sql`

In plain words: every customer row carries the customer's ID, and every link between two rows also repeats that ID. This second point matters: PostgreSQL checks foreign keys without row-level security, so a plain link to "asset X" could point at another customer's asset if someone knew its ID. Repeating the customer ID inside the link makes that impossible.

Every per-tenant table follows four rules:
1. `tenant_id uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id)`.
2. `UNIQUE (tenant_id, id)` so other tables can reference `(tenant_id, id)`.
3. **Every reference to another per-tenant row is a composite foreign key `(tenant_id, <col>) REFERENCES <table> (tenant_id, id)`.** A plain `REFERENCES <table> (id)` between per-tenant tables is forbidden; B14 test 9 checks the catalogue.
4. RLS enabled, forced, and the policy in B7.

```sql
CREATE TABLE tenants (
  id         uuid PRIMARY KEY,
  name       text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE users (
  id            uuid PRIMARY KEY,
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  oidc_issuer   text NOT NULL CHECK (char_length(oidc_issuer) BETWEEN 1 AND 2048),
  oidc_subject  text NOT NULL CHECK (char_length(oidc_subject) BETWEEN 1 AND 255),
  email         text NOT NULL CHECK (char_length(email) BETWEEN 3 AND 320),
  display_name  text NOT NULL DEFAULT '' CHECK (char_length(display_name) <= 200),
  role          text NOT NULL CHECK (role IN ('admin', 'security_analyst', 'developer', 'auditor')),
  created_at    timestamptz NOT NULL DEFAULT now(),
  updated_at    timestamptz NOT NULL DEFAULT now(),
  last_login_at timestamptz NULL,
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, oidc_issuer, oidc_subject)
);
CREATE INDEX users_subject ON users (oidc_issuer, oidc_subject);      -- for aegis_memberships_for_subject
CREATE INDEX users_tenant_role ON users (tenant_id, role);

CREATE TABLE invitations (
  id               uuid PRIMARY KEY,
  tenant_id        uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  email            text NOT NULL CHECK (char_length(email) BETWEEN 3 AND 320),
  role             text NOT NULL CHECK (role IN ('admin', 'security_analyst', 'developer', 'auditor')),
  invited_by       uuid NULL,                                -- NULL when created by aegis-cli
  created_at       timestamptz NOT NULL DEFAULT now(),
  expires_at       timestamptz NOT NULL,
  accepted_at      timestamptz NULL,
  accepted_user_id uuid NULL,
  revoked_at       timestamptz NULL,
  UNIQUE (tenant_id, id),
  CHECK (expires_at > created_at AND expires_at <= created_at + interval '30 days'),
  CHECK (NOT (accepted_at IS NOT NULL AND revoked_at IS NOT NULL)),
  FOREIGN KEY (tenant_id, invited_by)       REFERENCES users (tenant_id, id) ON DELETE SET NULL (invited_by),
  FOREIGN KEY (tenant_id, accepted_user_id) REFERENCES users (tenant_id, id) ON DELETE SET NULL (accepted_user_id)
);
CREATE UNIQUE INDEX invitations_one_open ON invitations (tenant_id, lower(email))
  WHERE accepted_at IS NULL AND revoked_at IS NULL;
CREATE INDEX invitations_open_by_email ON invitations (lower(email))
  WHERE accepted_at IS NULL AND revoked_at IS NULL;                   -- for aegis_accept_invitations

CREATE TABLE sessions (
  id              uuid PRIMARY KEY,
  tenant_id       uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  user_id         uuid NOT NULL,
  token_hash      bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),  -- SHA-256 of the cookie value
  csrf_token      text NOT NULL CHECK (char_length(csrf_token) = 43),
  created_at      timestamptz NOT NULL DEFAULT now(),
  last_seen_at    timestamptz NOT NULL DEFAULT now(),
  idle_expires_at timestamptz NOT NULL,
  expires_at      timestamptz NOT NULL,
  ip              inet NULL,
  user_agent      text NULL CHECK (char_length(user_agent) <= 200),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, user_id) REFERENCES users (tenant_id, id) ON DELETE CASCADE
);
CREATE INDEX sessions_tenant_user ON sessions (tenant_id, user_id);
CREATE INDEX sessions_expiry ON sessions (expires_at);

CREATE TABLE api_tokens (
  id             uuid PRIMARY KEY,
  tenant_id      uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  user_id        uuid NOT NULL,
  name           text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
  token_hash     bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),   -- SHA-256 of the full token string
  display_prefix text NOT NULL CHECK (char_length(display_prefix) = 8),
  scopes         text[] NOT NULL CHECK (
                   cardinality(scopes) BETWEEN 1 AND 11
                   AND scopes <@ ARRAY['atlas:read','assets:read','assets:write','assessments:read',
                     'assessments:run','controls:read','controls:write','intel:read','scans:import',
                     'reports:export','audit:read']::text[]),
  created_at     timestamptz NOT NULL DEFAULT now(),
  expires_at     timestamptz NOT NULL,
  last_used_at   timestamptz NULL,
  revoked_at     timestamptz NULL,
  revoked_by     uuid NULL,
  UNIQUE (tenant_id, id),
  CHECK (expires_at > created_at AND expires_at <= created_at + interval '365 days'),
  FOREIGN KEY (tenant_id, user_id)    REFERENCES users (tenant_id, id) ON DELETE CASCADE,
  FOREIGN KEY (tenant_id, revoked_by) REFERENCES users (tenant_id, id) ON DELETE SET NULL (revoked_by)
);
CREATE INDEX api_tokens_tenant_user ON api_tokens (tenant_id, user_id);
```

Scopes for phase 2 to 4 permissions are already allowed in the list (ADR 0005) even though no phase 1 route uses them; a token holding them does nothing extra until those routes exist.

### B6. Inventory, assessments and audit: `0005_inventory.sql`, `0006_assessments.sql`, `0007_audit.sql`

In plain words: assets, their facts and their connections can be edited. Assessments, findings, snapshots and the audit log can only be added to: the database rejects any attempt to change or delete them, even from a program bug.

```sql
-- 0005_inventory.sql
CREATE TABLE assets (
  id            uuid PRIMARY KEY,
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  type          text NOT NULL CHECK (type IN ('agent','application','model','dataset','tool',
                  'mcp_server','knowledge_base','pipeline','ml_platform')),
  name          text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
  description   text NOT NULL DEFAULT '' CHECK (char_length(description) <= 5000),
  owner_user_id uuid NULL,
  tags          text[] NOT NULL DEFAULT '{}' CHECK (aegis_text_array_ok(tags, 20, 50)),
  origin        text NOT NULL CHECK (origin IN ('manual','api','mcp','scan','discovery')),
  created_at    timestamptz NOT NULL DEFAULT now(),
  updated_at    timestamptz NOT NULL DEFAULT now(),
  deleted_at    timestamptz NULL,
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, owner_user_id) REFERENCES users (tenant_id, id) ON DELETE SET NULL (owner_user_id)
);
CREATE INDEX assets_live ON assets (tenant_id, type, id) WHERE deleted_at IS NULL;
CREATE INDEX assets_live_name ON assets (tenant_id, lower(name)) WHERE deleted_at IS NULL;

CREATE TABLE asset_attributes (
  tenant_id       uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id        uuid NOT NULL,
  name            text NOT NULL CHECK (name ~ '^[a-z][a-z0-9_]{0,63}$'),
  value           jsonb NOT NULL CHECK (jsonb_typeof(value) IN ('boolean','string','array','number')
                                        AND octet_length(value::text) <= 4096),
  source          text NOT NULL CHECK (source IN ('manual','scan','discovery','import','mcp','api')),
  source_ref      text NULL CHECK (char_length(source_ref) <= 200),
  set_by_user_id  uuid NULL,      -- provenance only, no foreign key: survives the user's removal
  set_by_token_id uuid NULL,
  set_at          timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, asset_id, name),
  FOREIGN KEY (tenant_id, asset_id) REFERENCES assets (tenant_id, id)
);

CREATE TABLE asset_links (
  id                  uuid PRIMARY KEY,
  tenant_id           uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  from_asset_id       uuid NOT NULL,
  rel                 text NOT NULL CHECK (rel IN ('uses','provides','trained_on','built_from',
                        'produces','consumes','runs_on','stored_in')),
  to_asset_id         uuid NOT NULL,
  created_at          timestamptz NOT NULL DEFAULT now(),
  created_by_user_id  uuid NULL,
  created_by_token_id uuid NULL,
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, from_asset_id, rel, to_asset_id),
  CHECK (from_asset_id <> to_asset_id),
  FOREIGN KEY (tenant_id, from_asset_id) REFERENCES assets (tenant_id, id),
  FOREIGN KEY (tenant_id, to_asset_id)   REFERENCES assets (tenant_id, id)
);
CREATE INDEX asset_links_to ON asset_links (tenant_id, to_asset_id);

-- 0006_assessments.sql
CREATE TABLE assessments (
  id                    uuid PRIMARY KEY,
  tenant_id             uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id              uuid NOT NULL,
  trigger               text NOT NULL CHECK (trigger IN ('manual','api')),   -- 'mcp' (phase 3), 'content_upgrade' (worker) added later
  requested_by_user_id  uuid NULL,
  requested_by_token_id uuid NULL,
  created_at            timestamptz NOT NULL DEFAULT now(),
  engine_version        text NOT NULL,
  scoring_version       int  NOT NULL,
  rule_bundle_sha256    bytea NOT NULL REFERENCES rule_sets (bundle_sha256),
  rules_signed          boolean NOT NULL,
  atlas_release         text NOT NULL REFERENCES atlas_versions (release),
  vocabulary_version    int  NOT NULL,
  input_graph           jsonb NOT NULL,      -- AssetGraphInput (A5)
  input_sha256          bytea NOT NULL CHECK (octet_length(input_sha256) = 32),
  output                jsonb NOT NULL,      -- Assessment (A8)
  output_sha256         bytea NOT NULL CHECK (octet_length(output_sha256) = 32),
  applies_count         int  NOT NULL CHECK (applies_count >= 0),
  undetermined_count    int  NOT NULL CHECK (undetermined_count >= 0),
  score                 int  NOT NULL CHECK (score >= 0),
  potential_score       int  NOT NULL CHECK (potential_score >= 0),
  rating                text NOT NULL CHECK (rating IN ('critical','high','medium','low','none')),
  potential_rating      text NOT NULL CHECK (potential_rating IN ('critical','high','medium','low','none')),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id) REFERENCES assets (tenant_id, id)
);
CREATE INDEX assessments_by_asset ON assessments (tenant_id, asset_id, created_at DESC, id DESC);

CREATE TABLE assessment_findings (
  tenant_id          uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  assessment_id      uuid NOT NULL,
  asset_id           uuid NOT NULL,
  technique_id       text NOT NULL CHECK (technique_id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  rule_id            text NOT NULL CHECK (rule_id ~ '^R-[0-9]{4}$'),
  status             text NOT NULL CHECK (status IN ('applies','undetermined')),
  severity           text NOT NULL CHECK (severity IN ('info','low','medium','high','critical')),
  atlas_release      text NOT NULL,
  missing_attributes text[] NOT NULL DEFAULT '{}',
  PRIMARY KEY (tenant_id, assessment_id, technique_id, rule_id),
  FOREIGN KEY (tenant_id, assessment_id) REFERENCES assessments (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id)      REFERENCES assets (tenant_id, id),
  FOREIGN KEY (atlas_release, technique_id) REFERENCES atlas_techniques (release, id)
);
CREATE INDEX assessment_findings_by_technique ON assessment_findings (tenant_id, technique_id);

CREATE TABLE assessment_snapshots (
  id                     uuid PRIMARY KEY,
  tenant_id              uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  created_at             timestamptz NOT NULL DEFAULT now(),
  assessment_id          uuid NOT NULL,      -- the run that produced this snapshot
  reason                 text NOT NULL CHECK (reason IN ('assessment')),   -- 'content_upgrade' added with the worker
  rule_bundle_sha256     bytea NOT NULL REFERENCES rule_sets (bundle_sha256),
  atlas_release          text NOT NULL REFERENCES atlas_versions (release),
  scoring_version        int  NOT NULL,
  assets_total           int  NOT NULL,      -- live assets
  assets_assessed        int  NOT NULL,      -- live assets with at least one assessment
  assets_on_old_rules    int  NOT NULL,      -- latest assessment used another rule bundle
  score_total            int  NOT NULL,      -- sum of latest scores of live assets
  potential_score_total  int  NOT NULL,
  rating_counts          jsonb NOT NULL,     -- {"critical":n,"high":n,"medium":n,"low":n,"none":n}
  technique_counts       jsonb NOT NULL,     -- {"AML.T0051":{"applies":n,"undetermined":m}, ...} keys ascending
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, assessment_id) REFERENCES assessments (tenant_id, id)
);
CREATE INDEX assessment_snapshots_by_time ON assessment_snapshots (tenant_id, created_at DESC, id DESC);

-- 0007_audit.sql
CREATE TABLE audit_log (
  id          uuid PRIMARY KEY,
  tenant_id   uuid NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  occurred_at timestamptz NOT NULL DEFAULT now(),
  actor_type  text NOT NULL CHECK (actor_type IN ('user','api_token','system','scim')),
  actor_id    uuid NULL,
  token_id    uuid NULL,
  action      text NOT NULL CHECK (action ~ '^[a-z_]+\.[a-z_]+$'),
  target_type text NULL CHECK (char_length(target_type) <= 50),
  target_id   text NULL CHECK (char_length(target_id) <= 100),
  outcome     text NOT NULL CHECK (outcome IN ('success','denied','failed')),
  request_id  uuid NULL,
  ip          inet NULL,
  user_agent  text NULL CHECK (char_length(user_agent) <= 200),
  details     jsonb NOT NULL DEFAULT '{}' CHECK (octet_length(details::text) <= 16384),
  UNIQUE (tenant_id, id),
  CHECK (tenant_id IS NOT NULL OR action = 'auth.login_denied')     -- ADR 0018
);
CREATE INDEX audit_log_by_time   ON audit_log (tenant_id, occurred_at DESC, id DESC);
CREATE INDEX audit_log_by_target ON audit_log (tenant_id, target_type, target_id);

-- Append-only, for every role including the owner (an owner-run retention procedure in WP 8.1 disables the trigger explicitly).
CREATE TRIGGER audit_log_append_only BEFORE UPDATE OR DELETE ON audit_log
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER audit_log_no_truncate BEFORE TRUNCATE ON audit_log
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();
-- The same two triggers on assessments, assessment_findings and assessment_snapshots.
```

Asset deletion is soft (`deleted_at`): assessments and the audit log keep pointing at it, and history stays readable. Deleting an asset in the same transaction deletes all links to and from it; attributes are kept with the soft-deleted row. A deleted asset is invisible to every endpoint except `GET /assessments/{id}` for its old assessments. Owner question 2 in the WP 1.1 report asks whether that is what the owner wants.

### B7. Row-level security policies

Exactly this for each of `users`, `invitations`, `sessions`, `api_tokens`, `assets`, `asset_attributes`, `asset_links`, `assessments`, `assessment_findings`, `assessment_snapshots`, `audit_log`:

```sql
ALTER TABLE <t> ENABLE ROW LEVEL SECURITY;
ALTER TABLE <t> FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON <t>
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());
```

and for `tenants`:

```sql
ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tenants
  USING (id = aegis_current_tenant())
  WITH CHECK (id = aegis_current_tenant());
```

Consequences to rely on: with no tenant set, every read returns no rows and every insert fails. `audit_log` rows with NULL `tenant_id` are never visible to `aegis_app` and cannot be inserted by it except through `aegis_record_login_denied`. One policy per table, applying to all commands, so no command is accidentally left open. `login_attempts` (B8) and the global tables have no RLS.

### B8. Pre-sign-in table and `SECURITY DEFINER` functions: `0008_functions.sql`

```sql
CREATE TABLE login_attempts (
  id_hash       bytea PRIMARY KEY CHECK (octet_length(id_hash) = 32),   -- SHA-256 of the __Host-aegis_login cookie value
  state         text NOT NULL CHECK (char_length(state) = 43),
  nonce         text NOT NULL CHECK (char_length(nonce) = 43),
  pkce_verifier text NOT NULL CHECK (char_length(pkce_verifier) BETWEEN 43 AND 128),
  return_to     text NOT NULL DEFAULT '/' CHECK (char_length(return_to) <= 512),
  -- filled after the callback when the person must choose a tenant:
  oidc_issuer   text NULL,
  oidc_subject  text NULL,
  email         text NULL,
  display_name  text NULL,
  created_at    timestamptz NOT NULL DEFAULT now(),
  expires_at    timestamptz NOT NULL CHECK (expires_at <= created_at + interval '15 minutes')
);
CREATE INDEX login_attempts_expiry ON login_attempts (expires_at);
GRANT SELECT, INSERT, UPDATE, DELETE ON login_attempts TO aegis_app;
```

Phase 1 functions. Each is `SECURITY DEFINER`, owned by `aegis_owner`, `SET search_path = pg_catalog, public`, uses schema-qualified names, and has `REVOKE ALL ... FROM PUBLIC; GRANT EXECUTE ... TO aegis_app`. The list is ADR 0004's, minus the job functions (no worker yet) and `aegis_active_tenant_ids` (no global jobs yet), plus ADR 0018's two.

```sql
CREATE FUNCTION aegis_auth_session(p_token_hash bytea)
RETURNS TABLE (session_id uuid, tenant_id uuid, user_id uuid, role text, csrf_token text,
               expires_at timestamptz, idle_expires_at timestamptz)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  SELECT s.id, s.tenant_id, s.user_id, u.role, s.csrf_token, s.expires_at, s.idle_expires_at
  FROM public.sessions s
  JOIN public.users u ON u.tenant_id = s.tenant_id AND u.id = s.user_id
  WHERE s.token_hash = p_token_hash AND s.expires_at > now() AND s.idle_expires_at > now()
$$;

CREATE FUNCTION aegis_auth_api_token(p_token_hash bytea)
RETURNS TABLE (token_id uuid, tenant_id uuid, user_id uuid, role text, scopes text[], expires_at timestamptz)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  SELECT t.id, t.tenant_id, t.user_id, u.role, t.scopes, t.expires_at
  FROM public.api_tokens t
  JOIN public.users u ON u.tenant_id = t.tenant_id AND u.id = t.user_id
  WHERE t.token_hash = p_token_hash AND t.revoked_at IS NULL AND t.expires_at > now()
$$;

CREATE FUNCTION aegis_memberships_for_subject(p_issuer text, p_subject text)
RETURNS TABLE (tenant_id uuid, tenant_name text, user_id uuid, role text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  SELECT u.tenant_id, t.name, u.id, u.role
  FROM public.users u JOIN public.tenants t ON t.id = u.tenant_id
  WHERE u.oidc_issuer = p_issuer AND u.oidc_subject = p_subject
  ORDER BY t.name, u.tenant_id
$$;

CREATE FUNCTION aegis_accept_invitations(p_issuer text, p_subject text, p_email text,
    p_email_verified boolean, p_display_name text, p_request_id uuid, p_ip inet, p_user_agent text)
RETURNS integer
LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
DECLARE inv record; new_user uuid; n integer := 0;
BEGIN
  IF NOT coalesce(p_email_verified, false) OR p_email IS NULL
     OR char_length(p_email) NOT BETWEEN 3 AND 320
     OR char_length(p_issuer) NOT BETWEEN 1 AND 2048
     OR char_length(p_subject) NOT BETWEEN 1 AND 255 THEN
    RETURN 0;
  END IF;
  FOR inv IN
    SELECT i.id, i.tenant_id, i.role
    FROM public.invitations i
    WHERE lower(i.email) = lower(p_email)
      AND i.accepted_at IS NULL AND i.revoked_at IS NULL AND i.expires_at > now()
      AND NOT EXISTS (SELECT 1 FROM public.users u
                      WHERE u.tenant_id = i.tenant_id AND u.oidc_issuer = p_issuer AND u.oidc_subject = p_subject)
    ORDER BY i.tenant_id
    FOR UPDATE OF i
  LOOP
    new_user := public.aegis_uuid_v7();
    INSERT INTO public.users (id, tenant_id, oidc_issuer, oidc_subject, email, display_name, role)
      VALUES (new_user, inv.tenant_id, p_issuer, p_subject, p_email, left(coalesce(p_display_name, ''), 200), inv.role);
    UPDATE public.invitations SET accepted_at = now(), accepted_user_id = new_user WHERE id = inv.id;
    INSERT INTO public.audit_log (id, tenant_id, actor_type, actor_id, action, target_type, target_id,
                                  outcome, request_id, ip, user_agent, details)
      VALUES (public.aegis_uuid_v7(), inv.tenant_id, 'user', new_user, 'member.join', 'user', new_user::text,
              'success', p_request_id, p_ip, left(p_user_agent, 200),
              jsonb_build_object('invitation_id', inv.id, 'role', inv.role));
    n := n + 1;
  END LOOP;
  RETURN n;
END $$;

CREATE FUNCTION aegis_record_login_denied(p_issuer text, p_subject text, p_email text, p_reason text,
    p_request_id uuid, p_ip inet, p_user_agent text)
RETURNS void
LANGUAGE sql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  INSERT INTO public.audit_log (id, tenant_id, actor_type, action, outcome, request_id, ip, user_agent, details)
  VALUES (public.aegis_uuid_v7(), NULL, 'user', 'auth.login_denied', 'denied', p_request_id, p_ip,
          left(p_user_agent, 200),
          jsonb_build_object('issuer', left(p_issuer, 300), 'subject', left(p_subject, 255),
                             'email', left(p_email, 320),
                             'reason', CASE WHEN p_reason IN ('no_membership','email_not_verified','idp_error','invalid_response')
                                            THEN p_reason ELSE 'other' END))
$$;
```

`aegis-db` checks argument lengths before calling (the functions check again). A test asserts that a role with no grant (create a throwaway role in the test) cannot execute any of them, and that `aegis_app` can.

### B9. Tenant context: `TenantTx`

In plain words: there is exactly one way to do customer work, and it always starts by telling the database which customer, for this transaction only.

```rust
// Interface specification, not code to paste.
pub struct Db { /* pool is private */ }
impl Db {
    /// Connects as aegis_app. Fails if the role is superuser, has BYPASSRLS, or owns any table in `public`.
    pub async fn connect(url: &SecretString, opts: DbOptions) -> Result<Db, DbError>;
    /// Opens a transaction for one tenant.
    pub async fn begin_tenant(&self, tenant: TenantId) -> Result<TenantTx<'_>, DbError>;
    /// Opens a transaction with no tenant set, for global tables only (ATLAS, rule sets).
    pub async fn begin_global(&self) -> Result<GlobalTx<'_>, DbError>;
    /// The pre-sign-in functions and the login_attempts table, each in its own short transaction.
    pub fn pre_auth(&self) -> PreAuth<'_>;
    pub async fn ping(&self) -> Result<(), DbError>;   // for /readyz
}
pub struct TenantTx<'a> { /* sqlx::Transaction, tenant id */ }
impl TenantTx<'_> {
    pub fn tenant(&self) -> TenantId;
    pub async fn commit(self) -> Result<(), DbError>;   // dropping without commit rolls back
}
pub struct OwnerDb { /* separate pool for aegis-cli: migrate, tenant create, purge */ }
```

`begin_tenant` runs, as the first statement of the transaction:

```sql
SELECT set_config('aegis.tenant_id', $1::text, true), set_config('statement_timeout', '5000', true);
```

Rules: every tenant-scoped query function takes `&mut TenantTx`; the pool is never exposed; session-level `SET` is forbidden (CI: `grep -rnE "SET +(SESSION +)?aegis\.|set_config\('aegis\.tenant_id', *[^,]+, *false" crates/` must find nothing); pool size from `AEGIS_DB_MAX_CONNECTIONS` (default 20), acquire timeout 5 s. `TenantId` and `UserId` are newtypes over `Uuid` so they cannot be swapped.

### B10. Shared operations

Every write operation takes an `Actor` and writes its audit entry with `audit::record` in the same `TenantTx`, so a change without its audit entry cannot be committed. Read operations take no `Actor`.

```rust
pub struct Actor {
    pub kind: ActorKind,                 // User | ApiToken | System
    pub user_id: Option<UserId>,
    pub token_id: Option<TokenId>,
    pub request_id: Option<Uuid>,
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,      // truncated to 200 by audit::record
}
```

| Module | Operations (all take `&mut TenantTx` unless noted) | Audit action |
|---|---|---|
| `authz` | `enum Role`, `enum Permission`, `enum Scope`, `fn role_allows(Role, Permission) -> bool` (ADR 0005 table, one `match`), `fn scope_permission(Scope) -> Permission`, `fn effective(role, Option<&[Scope]>) -> BTreeSet<Permission>` | — |
| `pre_auth` (`PreAuth`) | `create_login_attempt`, `get_login_attempt(id_hash)`, `set_login_identity`, `delete_login_attempt`, `delete_expired_login_attempts`, `auth_session(hash)`, `auth_api_token(hash)`, `memberships_for_subject`, `accept_invitations`, `record_login_denied` | `member.join`, `auth.login_denied` (inside the functions) |
| `sessions` | `create_session` (also sets `users.last_login_at` and copies email and display name), `touch_session` (at most once per 60 s), `delete_session` | `auth.login`, `auth.logout` |
| `tenancy` | `get_tenant`, `update_tenant`, `list_members`, `change_role`, `remove_member` (last-admin guard with `SELECT ... FOR UPDATE` on the tenant's admin rows), `list_invitations`, `create_invitation`, `revoke_invitation` | `tenant.update`, `member.role_change`, `member.remove`, `member.invite`, `member.invite_revoke` |
| `tokens` | `create_token` (returns the plaintext once), `list_own_tokens`, `list_all_tokens`, `revoke_token`, `touch_token` (at most once per 60 s) | `token.create`, `token.revoke` |
| `assets` | `create_asset` (with initial attributes), `get_asset`, `list_assets`, `update_asset`, `delete_asset` (soft; deletes links), `set_attributes` (merge: value sets, null clears), `list_links`, `create_link`, `delete_link` | `asset.create`, `asset.update` (also for attribute changes, `details.attributes` lists changed names with old and new values), `asset.delete`, `asset_link.create`, `asset_link.delete` |
| `assessments` | `run_assessment` (B11), `get_profile`, `list_assessments`, `get_assessment`, `list_findings`, `list_snapshots` | `assessment.run` |
| `atlas` (`GlobalTx`) | `list_releases`, `list_tactics`, `list_techniques`, `get_technique`, `list_mitigations`, `get_mitigation`, `list_case_studies`, `get_case_study` | — |
| `audit` | `record(tx, &Actor, action, target, outcome, details)`, `record_denied(db, ...)` in its own short transaction (for `authz.denied`), `list` | — |
| `owner` (`OwnerDb`) | `migrate`, `create_tenant` (tenant plus admin invitation), `purge_expired`, `rls_coverage_problems() -> Vec<String>` | `tenant.create` (actor `system`) |

Tenant quotas enforced in these operations: 10,000 live assets per tenant (`409 quota_exceeded`), 100 outgoing links per asset, 200 open invitations per tenant, 50 unrevoked unexpired tokens per user.

`AuditAction` is one Rust enum in `aegis-db` whose `as_str()` gives the catalogue in C9. Details never contain secrets, token values, cookie values or file contents.

### B11. Assessments, profiles and snapshots

In plain words: running an assessment collects the asset and everything it points to, hands that to the engine, and stores the exact input and output together with a tenant-wide snapshot and an audit entry, all in one transaction. A stored assessment never changes. When the asset or the rules change later, the profile says it is out of date.

`run_assessment(tx, asset_id, trigger, &Actor) -> AssessmentSummary`, in one `TenantTx`:
1. Load the live focus asset (404 if missing or deleted).
2. Load its two-step outgoing neighbourhood: live assets reachable by one or two outgoing links, all their attributes, and the links that start at the focus or at a one-step neighbour. Two queries (links level 1, then level 2) plus one attribute query; no recursion.
3. Build `AssetGraphInput`: asset IDs as UUID strings, attributes with `source`, `source_ref`, `set_by` (user or token ID), `set_at` (RFC 3339 UTC); then `validate_graph`. A validation failure here means stored data no longer fits the vocabulary; return `internal` and log it.
4. `assess` with `aegis_engine::bundled()`, pinned ATLAS and an empty `ControlStates` (phase 1).
5. Insert into `assessments` with `canonical_json` hashes, then one `assessment_findings` row per finding.
6. Compute and insert the snapshot: over live assets, take each one's latest assessment (`DISTINCT ON (asset_id) ... ORDER BY asset_id, created_at DESC, id DESC`), then the counts and totals in B6, with `technique_counts` from those assessments' findings.
7. Audit `assessment.run` with `details: { asset_id, score, rating, rule_set_version }`.

`get_profile(tx, asset_id) -> Profile` returns the latest assessment's output plus:
- `is_current`: true when its `rule_bundle_sha256` equals the compiled bundle and its `input_sha256` equals the hash of the input graph built now (steps 2 and 3, without assessing);
- `stale_reasons`: any of `rules_changed`, `inputs_changed`.
No assessment yet gives `404 not_assessed`.

Re-assessment of every asset after a rule-set upgrade is a worker job (ADR 0007) and arrives with the worker. In phase 1, profiles simply show `rules_changed` until someone re-runs them.

### B12. `aegis-cli migrate`

Runs as `aegis_owner`, idempotent, safe to run on every deploy:
1. Apply pending migrations (`sqlx::migrate!`).
2. ATLAS: if `atlas_versions` has the pinned release with the same SHA-256, skip; with a different SHA-256, fail ("release 2026.10 already loaded with different content"); otherwise insert the release and all tactics, techniques, mitigations, mitigation links and case studies from `aegis_data::pinned()` in one transaction. Text is stored verbatim.
3. Rule set: insert the compiled bundle into `rule_sets` if its fingerprint is absent. If `bundled().signoff` is present, insert it into `signoffs` if absent; if a row exists with the same (kind, id, version) and a different fingerprint, fail.
4. Run `rls_coverage_problems()` (the query in B14 test 1) and fail if it returns anything.
5. Print what was loaded.

### B13. Expired rows

Expired sessions and login attempts are inert (the functions and lookups ignore them). `aegis-cli purge-expired` deletes them as the owner. `create_login_attempt` also deletes expired login attempts in the same statement batch, so that table stays small without a schedule.

### B14. Tests (testcontainers, PostgreSQL 16)

In plain words: these tests prove, against a real database, that one customer can never see or change another's data even when the program asks the wrong question, and that history cannot be rewritten.

Setup per test module: start PostgreSQL 16, create `aegis_owner` and `aegis_app` exactly as `deploy/postgres/init/01-roles.sh` does, run `migrate` as owner, create tenants A and B with one admin user each (through `create_tenant` and `accept_invitations`), and two assets with attributes, links, one assessment and audit entries in each.

1. **RLS coverage**: as owner, this query returns no rows:
   ```sql
   SELECT c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
   WHERE n.nspname = 'public' AND c.relkind = 'r'
     AND (EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped)
          OR c.relname = 'tenants')
     AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity
          OR NOT EXISTS (SELECT 1 FROM pg_policy p WHERE p.polrelid = c.oid));
   ```
   and every table without `tenant_id` is in the global or pre-sign-in list of B2 (fixed list in the test).
2. **No tenant set**: as `aegis_app` in a plain transaction, `SELECT count(*)` on every per-tenant table is 0, and an `INSERT` into each fails.
3. **Read isolation**: in `begin_tenant(B)`, selecting every per-tenant table with `WHERE tenant_id = A` (and with no filter) returns no A row; selecting A's rows by primary key returns nothing.
4. **Write isolation**: in `begin_tenant(B)`, `UPDATE` and `DELETE` targeting A's rows by ID affect 0 rows; `INSERT` with explicit `tenant_id = A` fails with a row-level security error.
5. **Composite keys**: in `begin_tenant(B)`, inserting an `asset_links` row from B's asset to A's asset ID fails (foreign key), and so does an `asset_attributes` row for A's asset ID, an `assessments` row for A's asset, and setting `assets.owner_user_id` to A's user.
6. **Setting does not leak**: on one pooled connection (pool size 1), run `begin_tenant(A)`, commit, then a plain transaction: `aegis_current_tenant()` is NULL and A's rows are invisible. Repeat with rollback.
7. **Append-only**: as `aegis_app` and as `aegis_owner`, `UPDATE`, `DELETE` and `TRUNCATE` on `audit_log`, `assessments`, `assessment_findings`, `assessment_snapshots` fail.
8. **Privileges**: `aegis_app` has no `BYPASSRLS`, is not superuser, owns no table; has exactly the privileges in B2 (compare `information_schema.role_table_grants` and column grants with a fixed expected list); has no `INSERT` on `users`; cannot execute the definer functions' underlying writes directly.
9. **Foreign key shape**: every foreign key from a per-tenant table to another per-tenant table includes `tenant_id` (catalogue query on `pg_constraint`).
10. **Definer functions**: `aegis_memberships_for_subject` returns only the given subject's rows and only the four columns; `aegis_auth_session` and `aegis_auth_api_token` ignore expired, idle-expired and revoked rows; `aegis_accept_invitations` does nothing when `email_verified` is false, accepts invitations in two tenants at once for one subject, never accepts an expired or revoked one, and writes `member.join` in each tenant; `aegis_record_login_denied` writes a row that `aegis_app` cannot read.
11. **Operations**: every write operation in B10 writes exactly one audit row with the expected action in the same transaction, and none when the transaction rolls back; the last-admin guard holds under two concurrent demotions (two connections, one must fail).
12. **Assessment storage**: `run_assessment` then re-running the stored `input_graph` through the engine reproduces `output_sha256`; `get_profile` flips `is_current` to false after an attribute change on a linked tool.

### B15. Done when

- Migrations, functions, `Db`, `TenantTx`, `OwnerDb` and every operation in B10 exist; B14 passes in CI with `--include-ignored`; clippy and fmt clean.
- Report: library versions, any DDL that PostgreSQL 16 rejected and how you changed it, and query counts for `run_assessment`.

---

## Part C: `aegis-api` and `aegis-net` (WP 1.5), builder C

### C1. Purpose

In plain words: the API is the front door. It signs people in through the identity provider, gives the browser a cookie only the server can read, accepts API tokens from scripts, checks every request against the role table, and turns the shared database operations into web endpoints. The table of endpoints below is the contract: the OpenAPI file generated from the code must match it.

Files: `crates/aegis-api/**` (binary `aegis-api` with subcommands `serve` and `openapi`), `crates/aegis-net/**` (ADR 0021). `aegis-api openapi` prints OpenAPI 3.1 JSON with no configuration and no database; the output is committed as `docs/api/openapi.json`.

### C2. Configuration (environment only)

| Variable | Required | Meaning |
|---|---|---|
| `AEGIS_EDITION` | yes | `saas` or `self_hosted` (ADR 0003) |
| `AEGIS_DATABASE_URL` | yes | `aegis_app` connection string (secret) |
| `AEGIS_PUBLIC_URL` | yes | The single origin, for example `https://aegis.example.com`; dev `http://localhost:5173` |
| `AEGIS_LISTEN` | no | Default `127.0.0.1:8080` |
| `AEGIS_OIDC_ISSUER`, `AEGIS_OIDC_CLIENT_ID`, `AEGIS_OIDC_CLIENT_SECRET` | yes | ADR 0005; the secret is a `SecretString` |
| `AEGIS_OIDC_ALLOW_HTTP` | no | `true` only in development (ADR 0021) |
| `AEGIS_SESSION_IDLE_MINUTES`, `AEGIS_SESSION_MAX_HOURS` | no | Defaults 30 and 12; bounds 5 to 240 and 1 to 24 |
| `AEGIS_ALLOW_UNSIGNED_RULES` | no | Development only (ADR 0008) |
| `AEGIS_WEB_DIR` | no | Default `web/dist` |
| `AEGIS_TRUSTED_PROXIES` | no | Comma-separated CIDRs whose `X-Forwarded-For` is trusted for the client IP; empty by default (use the socket address) |
| `AEGIS_LOG`, `AEGIS_LOG_FORMAT` | no | ADR 0013 |
| `AEGIS_DB_MAX_CONNECTIONS` | no | B9 |

Unknown or malformed values stop start-up with a message naming the variable, never its value.

### C3. Start-up checks (refuse to start on any failure)

1. Configuration parses.
2. `aegis_data::pinned()` and `aegis_engine::bundled()` load. If the bundle has no matching sign-off and `AEGIS_ALLOW_UNSIGNED_RULES` is not `true`: exit with "rule set aegis-core <version> (<fingerprint>) has no sign-off". If it is `true`: log a warning; every assessment stores `rules_signed = false` and `GET /session` reports `rules.signed: false` so the web app can show its banner.
3. `Db::connect` succeeds and the role checks in B9 pass (not the owner, no `BYPASSRLS`).
4. The database has the pinned ATLAS release with the same SHA-256 and a `rule_sets` row with the compiled fingerprint; otherwise "run aegis-cli migrate".
5. OIDC discovery succeeds and every endpoint shares the issuer's origin (ADR 0021). If the IdP is unreachable, start anyway, retry discovery every 30 s, and report not ready on `/readyz` until it succeeds.

### C4. Request pipeline (in this order)

1. Request ID (UUID v7) generated, set on the span and the `X-Request-Id` response header; incoming `X-Request-Id` logged as `upstream_request_id` (64 characters max).
2. Security headers (ADR 0020) on every response, including errors.
3. Limits: URI at most 2,048 bytes; header limits as the server defaults; request body limit per route (C6), enforced before parsing; request timeout 30 s, answered `408` with `code: request_timeout`.
4. Rate limiting (C6).
5. Authentication (C5): token if `Authorization` is present, otherwise session cookie, otherwise anonymous.
6. CSRF and `Origin` check for cookie-authenticated `POST`, `PUT`, `PATCH`, `DELETE`.
7. Authorisation: the route's declared permission against the caller's effective permissions (C8). Refusal: `403 forbidden` and `authz.denied` audited in its own transaction.
8. Handler: one `TenantTx` per request (`begin_tenant(caller.tenant)`), committed on success.
9. Errors become Problem Details (ADR 0010).

The web app is served for every `GET` that is not under `/api/` or a health route: existing files from `AEGIS_WEB_DIR`, otherwise `index.html` (client-side routes). Unknown `/api/...` paths are `404` problem JSON.

### C5. Sign-in, sessions, CSRF and API tokens

In plain words: a person clicks "sign in", the browser goes to the identity provider and comes back with a one-time code, AEGIS checks it with the identity provider directly, joins any open invitations, and then gives the browser a session cookie. Scripts use tokens that start with `aegis_pat_`. Neither the cookie nor the token is ever stored in readable form.

**Login** `GET /api/v1/auth/login?return_to=<path>`
1. `return_to` is kept only if it is a path starting with `/`, not `//` or `/\`, at most 512 characters, no control characters; otherwise `/`.
2. Generate 32-byte random values (base64url, 43 characters) for the login cookie, `state` and `nonce`, and a PKCE verifier (S256 challenge). Insert `login_attempts` with `id_hash = SHA-256(cookie value)` and `expires_at = now + 10 minutes`.
3. Set `__Host-aegis_login=<value>; Secure; HttpOnly; SameSite=Lax; Path=/; Max-Age=600`.
4. `302` to the IdP authorisation endpoint with `response_type=code`, `scope=openid email profile`, `state`, `nonce`, `code_challenge`, `code_challenge_method=S256`, `redirect_uri=<AEGIS_PUBLIC_URL>/api/v1/auth/callback`.

**Callback** `GET /api/v1/auth/callback?code&state` (or `error`)
1. Look up the attempt by the login cookie's hash; missing or expired: redirect to `/sign-in?error=expired`.
2. Compare `state` in constant time; mismatch: delete the attempt, redirect `/sign-in?error=invalid`. An `error` parameter from the IdP: delete, record `auth.login_denied` (`idp_error`), redirect `/sign-in?error=idp`. The IdP's `error_description` is never echoed.
3. Exchange the code with the PKCE verifier through `aegis-net`. Validate the ID token: algorithm `RS256`, `PS256` or `ES256` only (reject `none` and HMAC), signature against the IdP keys (cache; refresh on unknown `kid`, at most once per 60 s), `iss`, `aud` contains the client ID (and `azp` equals it when present), `exp`, `iat` not in the future beyond 60 s skew, `nonce`. Keep only `iss`, `sub`, `email`, `email_verified`, `name` (truncated to 200). Discard all IdP tokens; never log them.
4. Call `accept_invitations(...)` (ADR 0018), then `memberships_for_subject(iss, sub)`.
5. None: `record_login_denied` (`no_membership`, or `email_not_verified` when that blocked an invitation), delete the attempt, redirect `/sign-in?error=no_access`.
6. One: create the session (below), delete the attempt, clear the login cookie, redirect to `return_to`.
7. Several: store `iss`, `sub`, `email`, `name` on the attempt, set `expires_at = now + 5 minutes`, redirect `/choose-tenant`.

**Tenant picker**
- `GET /api/v1/auth/tenants` (login cookie in the picker stage): `{ "items": [{ "tenant_id", "tenant_name", "role" }] }` from `memberships_for_subject`.
- `POST /api/v1/auth/select-tenant` `{ "tenant_id": uuid }`: requires the `Origin` check and the login cookie; re-checks the tenant against `memberships_for_subject`; creates the session; deletes the attempt; clears the login cookie; returns `200 { "redirect_to": "<return_to>" }`. A tenant not in the list: `404`.

**Session creation**: inside `begin_tenant(chosen tenant)`: 32 random bytes (base64url) as the cookie value, its SHA-256 stored; a separate 32-byte CSRF token; `idle_expires_at = now + idle`, `expires_at = now + max`; IP and user agent; update `users.email`, `display_name`, `last_login_at`; audit `auth.login`. Cookie: `__Host-aegis_session=<value>; Secure; HttpOnly; SameSite=Lax; Path=/` (no `Max-Age`: a browser-session cookie; the server enforces expiry).

**Every request with a session cookie**: `auth_session(SHA-256(cookie))`; none: `401 unauthenticated` (and the cookie is cleared). Then `touch_session`. The role comes from the function's join, so it is the current role (ADR 0005).

**CSRF**: for cookie-authenticated state-changing requests, require `X-CSRF-Token` equal (constant time) to the session's token and `Origin` equal to `AEGIS_PUBLIC_URL`; otherwise `403 csrf_failed` (audited as `authz.denied` with `details.reason = "csrf"`). `POST /auth/select-tenant` has no session yet: it requires `Origin` only (the login cookie is `SameSite=Lax`, so cross-site posts do not carry it).

**Logout** `POST /api/v1/auth/logout` (session and CSRF): delete the session, audit `auth.logout`, clear the cookie, return `200 { "redirect_to": "<IdP end_session_endpoint>?client_id=...&post_logout_redirect_uri=<AEGIS_PUBLIC_URL>/" }` or `{ "redirect_to": "/" }` when the IdP advertises none.

**API tokens**: `aegis_pat_` plus 32 random bytes in base64url (43 characters), 53 characters total; anything else in `Authorization: Bearer` is `401` without a database call. Lookup `auth_api_token(SHA-256(full token string))`. Effective permissions = scopes ∩ the owner's current role permissions (C8). `touch_token`. CSRF does not apply. When `Authorization` is present the session cookie is ignored. `display_prefix` is the first 8 characters after `aegis_pat_`.

Randomness from the operating system generator (`rand::rngs::OsRng` or `getrandom`). Every comparison of a secret uses `subtle::ConstantTimeEq`.

### C6. Conventions, limits and rate limits

Conventions from ADR 0010 apply to every endpoint: `/api/v1`, `snake_case`, UUID v7 IDs, RFC 3339 UTC times, cursor pagination (`limit` default 50, 1 to 200; `cursor` opaque, at most 512 characters, base64url of the last row's sort key; a cursor that does not decode is `422`), Problem Details errors with `code`, `request_id` on every error, `x-aegis-permission` on every operation. SHA-256 values are lowercase hex strings.

**Body limits**: every phase 1 route accepts at most 64 KiB (`413 payload_too_large`), checked before parsing; routes without a body reject one. JSON must be `Content-Type: application/json` (`415 unsupported_media_type`). Request types use `#[serde(deny_unknown_fields)]`.

**Field limits** (beyond the database checks in Part B, all `422 validation_failed` with per-field errors):

| Field | Limit |
|---|---|
| Any string | valid UTF-8, no NUL; no control characters except `\n`, `\r`, `\t` in `description` |
| `tenant.name` | 1 to 200 characters |
| `asset.name` / `description` / `tags` | 1 to 200 / 0 to 5,000 / up to 20 tags of 1 to 50 characters, no duplicates |
| `attributes` object | up to 100 entries; each validated by `Vocabulary::validate_attribute` (ADR 0009); `null` clears |
| `invitation.email` | 3 to 320 characters, exactly one `@`, no whitespace |
| `token.name` / `scopes` / `expires_in_days` | 1 to 100 / 1 to 11 known scopes, no duplicates / 1 to 365, default 90 |
| `q` (search) | 1 to 100 characters; matched with `ILIKE` after escaping `%`, `_` and `\` |
| `return_to` | C5 |
| Path IDs | must parse as UUID, otherwise `404 not_found`; ATLAS IDs must parse as their ID kind, otherwise `404` |

**Rate limits** (in memory per process, ADR 0014; token bucket; `429 rate_limited` with `Retry-After` in seconds):

| Key | Routes | Limit |
|---|---|---|
| Client IP | `/api/v1/auth/*` | 30 per minute, burst 10 |
| Client IP | any request answered `401` | 30 per minute; above it every request from that IP is `429` for the rest of the minute |
| Session or token | all authenticated routes | 300 per minute, burst 60 |
| Tenant | `POST /assets/{id}/assessments` | 60 per minute |
| — | `/healthz`, `/readyz`, static files | none |

Client IP is the socket address unless the peer is in `AEGIS_TRUSTED_PROXIES`, then the right-most untrusted address in `X-Forwarded-For`. The builder confirms a permissively licensed limiter crate or writes a small token bucket (a `BTreeMap` behind a mutex with periodic pruning is enough).

### C7. Endpoints

In plain words: this is every address the API answers in phase 1, what it takes, what it returns and who may call it. "Perm" is the permission each route declares; the authorisation matrix in C8 shows which roles and tokens have it.

**Shared types** (JSON, all fields always present unless marked `?`):

```
AssetRef      { id, type, name }
Attribute     { name, value, source, source_ref|null, set_by_user_id|null, set_by_token_id|null, set_at }
Asset         { id, type, name, description, owner_user_id|null, tags[], origin, created_at, updated_at, attributes: Attribute[] (by name) }
AssetLink     { id, from: AssetRef, rel, to: AssetRef, created_at }
Member        { id, email, display_name, role, created_at, last_login_at|null }
Invitation    { id, email, role, invited_by|null, created_at, expires_at, status: open|accepted|revoked|expired }
Token         { id, name, display_prefix, scopes[], created_at, expires_at, last_used_at|null, revoked_at|null, owner: { id, display_name } }
RuleSetRef    { id, version, bundle_sha256, signed }
AssessmentSummary { id, asset: AssetRef, created_at, trigger, rule_set: RuleSetRef, atlas_release, engine_version,
                    scoring_version, applies_count, undetermined_count, score, potential_score, rating, potential_rating }
Finding       { assessment_id, asset: AssetRef, technique_id, technique_name, rule_id, rule_title, status, severity,
                rationale, references[], missing_attributes[], evidence: Evidence[] (from the rule's evaluation) }
Profile       { asset: AssetRef, assessment: AssessmentSummary, is_current, stale_reasons[],
                score: AssetScore, techniques: TechniqueResult[], questions: Question[],
                current_ids: { "<technique id>": Resolution } (only for IDs not current in the pinned release) }
Snapshot      { id, created_at, assessment_id, reason, rule_set: RuleSetRef, atlas_release, scoring_version, assets_total,
                assets_assessed, assets_on_old_rules, score_total, potential_score_total, rating_counts, technique_counts }
AuditEntry    { id, occurred_at, actor_type, actor_id|null, token_id|null, action, target_type|null, target_id|null,
                outcome, request_id|null, ip|null, user_agent|null, details }
Page<T>       { items: T[], next_cursor: string|null }
```

`AssetScore`, `TechniqueResult`, `Question` and `Evidence` are the engine types in A8, serialised as stored. `Resolution` is `{ status: current|replaced|removed|unknown|malformed, by[], since_release|null }`.

Every authenticated route can also return `401 unauthenticated`, `403 forbidden`, `429 rate_limited`, `500 internal`; every route with a body `413`, `415`, `422`. Only additional codes are listed.

**Health and auth**

| Method and path | Perm | Request | Response | Extra errors |
|---|---|---|---|---|
| `GET /healthz` | `public` | — | `200 {"status":"ok"}` | — |
| `GET /readyz` | `public` | — | `200 {"status":"ready"}` or `503 {"status":"not_ready"}` (database ping and OIDC discovery) | — |
| `GET /api/v1/auth/login` | `public` | `?return_to` | `302` to IdP | — |
| `GET /api/v1/auth/callback` | `public` | `?code&state` or `?error` | `302` | — |
| `GET /api/v1/auth/tenants` | `public` (login cookie) | — | `200 { items: [{tenant_id, tenant_name, role}] }` | `401` without a picker-stage login cookie |
| `POST /api/v1/auth/select-tenant` | `public` (login cookie, `Origin`) | `{ tenant_id }` | `200 { redirect_to }` and session cookie | `401`, `403 csrf_failed`, `404` |
| `POST /api/v1/auth/logout` | `authenticated` (session only) | — | `200 { redirect_to }` | `403 csrf_failed` |
| `GET /api/v1/session` | `authenticated` | — | `200 { auth: "session"|"api_token", user: {id, email, display_name}, tenant: {id, name}, role, permissions[], scopes[]|null, csrf_token|null, expires_at, edition, rules: RuleSetRef }` | — |

**Tenant, members, invitations**

| Method and path | Perm | Request | Response | Extra errors |
|---|---|---|---|---|
| `GET /api/v1/tenant` | `authenticated` | — | `200 { id, name, created_at }` | — |
| `PATCH /api/v1/tenant` | `tenant:configure` | `{ name }` | `200` tenant | — |
| `GET /api/v1/members` | `members:manage` | `?cursor&limit` | `200 Page<Member>` by display name, id | — |
| `PATCH /api/v1/members/{user_id}` | `members:manage` | `{ role }` | `200 Member` | `404`, `409 last_admin` |
| `DELETE /api/v1/members/{user_id}` | `members:manage` | — | `204` | `404`, `409 last_admin` |
| `GET /api/v1/invitations` | `members:manage` | `?status&cursor&limit` | `200 Page<Invitation>` newest first | — |
| `POST /api/v1/invitations` | `members:manage` | `{ email, role }` | `201 Invitation` (expires in 7 days) | `409 already_member`, `409 invitation_exists`, `409 quota_exceeded` |
| `DELETE /api/v1/invitations/{id}` | `members:manage` | — | `204` (revokes) | `404`, `409 not_open` |

**API tokens**

| Method and path | Perm | Request | Response | Extra errors |
|---|---|---|---|---|
| `GET /api/v1/tokens` | `tokens:own` | `?cursor&limit` | `200 Page<Token>` (caller's own) | — |
| `POST /api/v1/tokens` | `tokens:own` | `{ name, scopes[], expires_in_days? }` | `201 { token: Token, secret: "aegis_pat_..." }` (shown once; `Cache-Control: no-store`) | `422 scope_not_allowed` (a scope the caller's role does not grant), `409 quota_exceeded` |
| `DELETE /api/v1/tokens/{id}` | `tokens:own` | — | `204` (own tokens only; another user's token is `404`) | `404` |
| `GET /api/v1/admin/tokens` | `tokens:manage_all` | `?user_id&cursor&limit` | `200 Page<Token>` | — |
| `DELETE /api/v1/admin/tokens/{id}` | `tokens:manage_all` | — | `204` | `404` |

**Vocabulary, rule set, ATLAS**

| Method and path | Perm | Request | Response |
|---|---|---|---|
| `GET /api/v1/vocabulary` | `assets:read` | — | `200` `Vocabulary::to_api()`: `{ version, asset_types, links, value_sets, attributes }` as in `rules/vocabulary.yaml`, except `links` has one `{ from, rel, to }` entry per triple (`to` a single type) |
| `GET /api/v1/rule-set` | `assessments:read` | — | `200 { id, version, title, bundle_sha256, atlas_release, vocabulary_version, signed, signoff: { approved_by, approved_on, review_sheet } \| null }` |
| `GET /api/v1/rule-set/rules` | `assessments:read` | `?technique_id&applies_to&cursor&limit` | `200 Page<{ id, title, status, applies_to[], when, techniques[], severity, rationale, references[] }>` by ID (current compiled rules) |
| `GET /api/v1/atlas/releases` | `atlas:read` | — | `200 { items: [{ release, format_version, modified, sha256, current }] }` |
| `GET /api/v1/atlas/tactics` | `atlas:read` | `?release` | `200 { items: [{ id, name, description, position }] }` matrix order |
| `GET /api/v1/atlas/techniques` | `atlas:read` | `?release&q&tactic_id&parent_id&cursor&limit` | `200 Page<{ id, name, maturity, platforms[], tactic_ids[], parent_id }>` by ID |
| `GET /api/v1/atlas/techniques/{id}` | `atlas:read` | `?release` | `200 { id, name, description, refs, maturity, platforms, tactic_ids, parent_id, subtechnique_ids[], mitigations: [{ id, name, description }], case_study_ids[] }` |
| `GET /api/v1/atlas/mitigations` | `atlas:read` | `?release&q&cursor&limit` | `200 Page<{ id, name, categories, lifecycle_phases }>` |
| `GET /api/v1/atlas/mitigations/{id}` | `atlas:read` | `?release` | `200 { ..., description, refs, techniques: [{ id, name, description }] }` |
| `GET /api/v1/atlas/case-studies` | `atlas:read` | `?release&technique_id&cursor&limit` | `200 Page<{ id, name, kind, start_date }>` |
| `GET /api/v1/atlas/case-studies/{id}` | `atlas:read` | `?release` | `200` full case study including `procedure` |
| `GET /api/v1/atlas/resolve/{id}` | `atlas:read` | — | `200 Resolution` (against the pinned release and ID-change map) |

`release` defaults to the pinned release; an unknown release is `404`. All ATLAS text fields are returned verbatim and are untrusted (ADR 0011).

**Assets and links**

| Method and path | Perm | Request | Response | Extra errors |
|---|---|---|---|---|
| `GET /api/v1/assets` | `assets:read` | `?type&q&owner_user_id&tag&cursor&limit` | `200 Page<Asset without attributes>` by `created_at`, `id` | — |
| `POST /api/v1/assets` | `assets:write` | `{ type, name, description?, owner_user_id?, tags?, attributes? }` | `201 Asset`; `origin` is `manual` for a session, `api` for a token; attribute `source` likewise | `404` owner not in tenant, `409 quota_exceeded` |
| `GET /api/v1/assets/{id}` | `assets:read` | — | `200 Asset` | `404` |
| `PATCH /api/v1/assets/{id}` | `assets:write` | any of `{ name, description, owner_user_id (nullable), tags }` | `200 Asset` | `404` |
| `DELETE /api/v1/assets/{id}` | `assets:write` | — | `204` (soft delete, links removed) | `404` |
| `PATCH /api/v1/assets/{id}/attributes` | `assets:write` | `{ attributes: { "<name>": value \| null } }` | `200 Asset` | `404` |
| `GET /api/v1/assets/{id}/links` | `assets:read` | `?direction=outgoing\|incoming&cursor&limit` (default outgoing) | `200 Page<AssetLink>` | `404` |
| `POST /api/v1/asset-links` | `assets:write` | `{ from_asset_id, rel, to_asset_id }` | `201 AssetLink` | `404` either asset, `409 link_exists`, `409 quota_exceeded`, `422 link_not_allowed` |
| `DELETE /api/v1/asset-links/{id}` | `assets:write` | — | `204` | `404` |

**Assessments, findings, snapshots**

| Method and path | Perm | Request | Response | Extra errors |
|---|---|---|---|---|
| `POST /api/v1/assets/{id}/assessments` | `assessments:run` | — | `201 { summary: AssessmentSummary, profile: Profile }` | `404` |
| `GET /api/v1/assets/{id}/assessments` | `assessments:read` | `?cursor&limit` | `200 Page<AssessmentSummary>` newest first | `404` |
| `GET /api/v1/assets/{id}/profile` | `assessments:read` | — | `200 Profile` | `404`, `404 not_assessed` |
| `GET /api/v1/assessments/{id}` | `assessments:read` | — | `200 { summary, input_graph, output, input_sha256, output_sha256 }` (also for soft-deleted assets) | `404` |
| `GET /api/v1/findings` | `assessments:read` | `?technique_id&status&severity&asset_id&cursor&limit` | `200 Page<Finding>` from each live asset's latest assessment, by technique, asset, rule | — |
| `GET /api/v1/snapshots` | `assessments:read` | `?from&to&cursor&limit` | `200 Page<Snapshot>` newest first | — |

**Audit**

| Method and path | Perm | Request | Response |
|---|---|---|---|
| `GET /api/v1/audit-log` | `audit:read` | `?action&actor_id&target_type&target_id&outcome&from&to&cursor&limit` | `200 Page<AuditEntry>` newest first |

Records of another tenant, and IDs that do not exist, are `404 not_found` in every case (ADR 0004).

### C8. Authorisation matrix

In plain words: who may call what. The gate tests every cell: each route as each role (signed in), and each route with tokens holding and lacking the needed scope.

Effective permissions: for a session, `role_allows(role, p)`; for a token, `role_allows(owner role, p) AND p is a scope the token holds`. `public` needs nothing; `authenticated` needs any valid session or token. Permissions that are not scopes (`tokens:own`, `tokens:manage_all`, `members:manage`, `tenant:configure`) can therefore never be used with a token, which gives ADR 0005's "tokens can never do admin actions or create tokens" without a special case.

| Route group | Permission | admin | security analyst | developer | auditor | API token |
|---|---|---|---|---|---|---|
| `/healthz`, `/readyz`, `auth/login`, `auth/callback`, `auth/tenants`, `auth/select-tenant` | `public` | ✓ | ✓ | ✓ | ✓ | ✓ (no token needed) |
| `GET /session`, `GET /tenant` | `authenticated` | ✓ | ✓ | ✓ | ✓ | ✓ any scope |
| `POST /auth/logout` | `authenticated`, session only | ✓ | ✓ | ✓ | ✓ | – (`401`) |
| `PATCH /tenant` | `tenant:configure` | ✓ | – | – | – | – never |
| `GET/PATCH/DELETE /members...`, `GET/POST/DELETE /invitations...` | `members:manage` | ✓ | – | – | – | – never |
| `GET/POST/DELETE /tokens...` | `tokens:own` | ✓ | ✓ | ✓ | ✓ (read scopes only, enforced by `scope_not_allowed`) | – never |
| `GET/DELETE /admin/tokens...` | `tokens:manage_all` | ✓ | – | – | – | – never |
| `GET /atlas/...` | `atlas:read` | ✓ | ✓ | ✓ | ✓ | `atlas:read` |
| `GET /vocabulary`, `GET /assets`, `GET /assets/{id}`, `GET /assets/{id}/links` | `assets:read` | ✓ | ✓ | ✓ | ✓ | `assets:read` |
| `POST /assets`, `PATCH /assets/{id}`, `DELETE /assets/{id}`, `PATCH /assets/{id}/attributes`, `POST /asset-links`, `DELETE /asset-links/{id}` | `assets:write` | ✓ | ✓ | ✓ | – | `assets:write` |
| `GET /rule-set`, `GET /rule-set/rules`, `GET /assets/{id}/profile`, `GET /assets/{id}/assessments`, `GET /assessments/{id}`, `GET /findings`, `GET /snapshots` | `assessments:read` | ✓ | ✓ | ✓ | ✓ | `assessments:read` |
| `POST /assets/{id}/assessments` | `assessments:run` | ✓ | ✓ | ✓ | – | `assessments:run` |
| `GET /audit-log` | `audit:read` | ✓ | – | – | ✓ | `audit:read` |

Matrix test (`crates/aegis-api/tests/authz_matrix.rs`): reads `docs/api/openapi.json`, fails if any operation lacks `x-aegis-permission` or uses a value outside the permission list plus `public` and `authenticated`, and fails if the set of operations differs from the table above. For every operation: no credentials gives `401` (except `public`); each role's session gives `403 forbidden` exactly where the table has –, and not `401` or `403` where it has ✓ (the fixture makes `404` or `2xx` the expected outcome); a token with every scope except the required one gives `403`; a token with only the required scope gives the allowed outcome; a token whose owner is then demoted to a role without the permission gives `403`; a token whose owner is removed gives `401`. Every `403` has a matching `authz.denied` audit row.

### C9. Audit catalogue for phase 1

`auth.login`, `auth.login_denied`, `auth.logout`, `authz.denied`, `tenant.create` (CLI), `tenant.update`, `member.invite`, `member.invite_revoke` (new), `member.join` (new, ADR 0018), `member.role_change`, `member.remove`, `token.create`, `token.revoke`, `asset.create`, `asset.update`, `asset.delete`, `asset_link.create`, `asset_link.delete`, `assessment.run`. The two new values extend ADR 0013's catalogue; none is renamed.

Not audited, because they are bookkeeping rather than changes a person made: `last_seen_at` and `last_used_at` updates, login attempt rows, rate-limit counters. Reads are not audited in phase 1 (none of ADR 0013's sensitive reads exist yet).

### C10. Logging and secrets

- Never logged (ADR 0013): the session cookie, login cookie, CSRF token, API token, PKCE verifier, `state`, `nonce`, authorisation code, ID token, client secret, database URLs, request and response bodies. Secrets are `secrecy::SecretString`; the HTTP trace layer records only method, route template, status and latency, and redacts the headers `authorization`, `cookie`, `set-cookie`, `x-csrf-token`.
- Untrusted strings in logs are truncated to 200 characters with control characters escaped (ADR 0011 rule 8).
- The span fields in ADR 0013 (`request_id`, `route`, `tenant_id`, `user_id` or `token_id`).

### C11. Tests

- **Exit test** (`crates/aegis-api/tests/phase1_exit.rs`, testcontainers, real HTTP against the API started in-process): create tenants A and B through `OwnerDb::create_tenant`; accept their admin invitations through `PreAuth::accept_invitations`; create sessions through the same operations the callback uses and API tokens through `POST /tokens`. As A, register every asset, attribute and link of the five reference cases (Part D5) through `POST /assets`, `PATCH /assets/{id}/attributes` and `POST /asset-links`, run `POST /assets/{id}/assessments` for each focus agent, and compare the profile's (technique, status, rule IDs, residual score) list, total, potential, rating and question list with the engine's golden snapshot for the same case (asset IDs mapped from file IDs to UUIDs). Then prove isolation: as B (session and token), every `GET`, `PATCH`, `DELETE` and `POST` on A's asset, link, assessment, invitation, member and token IDs returns `404`; every list endpoint returns none of A's records; `POST /asset-links` from a B asset to an A asset is `404`; B's `GET /findings`, `/snapshots` and `/audit-log` contain nothing of A's. Finally register the same five cases in B and show the profiles are identical to A's apart from IDs.
- **Authorisation matrix**: C8.
- **Sign-in flow** (`tests/oidc.rs`): a fake IdP in the test (small axum server with discovery, JWKS, token endpoint, keys generated per test; a JWT library such as `jsonwebtoken` as a dev-dependency, licence confirmed). Cases: happy path; state mismatch; expired attempt; wrong `iss`, `aud`, `nonce`; expired token; `alg: none` and HS256 tokens rejected; unknown `kid` triggers one key refresh; `email_verified: false` with an open invitation gives no access and a NULL-tenant `auth.login_denied` row; two memberships lead to the picker and `select-tenant` with a tenant outside the list is `404`; open redirect attempts in `return_to` (`//evil.example`, `/\evil.example`, `https://evil.example`) land on `/`.
- **Session and CSRF**: idle and absolute expiry; logout invalidates the cookie; state-changing request without `X-CSRF-Token`, with a wrong one, or with a foreign `Origin` is `403 csrf_failed`; a removed member's session is `401` on the next request; a demoted member's next request uses the new role.
- **Tokens**: malformed token rejected without a database call (count queries); expired and revoked tokens `401`; `scope_not_allowed` for an auditor requesting `assets:write`; token creation with a token is `403`.
- **Limits**: a 64 KiB + 1 body is `413`; wrong content type `415`; unknown JSON field `422`; every field limit in C6 at its boundary; quotas; `429` after the documented limits with `Retry-After`.
- **Headers**: every route (including errors and static files) carries the ADR 0020 headers; HTML carries the HTML CSP; JSON carries `Cache-Control: no-store`; no `Access-Control-Allow-*` header ever.
- **No secret in logs**: run the exit, sign-in and token suites with a capturing `tracing` subscriber at `trace` level, collect every secret value the tests generated (cookie values, CSRF tokens, token secrets, the fake IdP's code, ID token and client secret, the database password), and assert none appears in the captured output.
- **Audit completeness**: for every state-changing route, one successful call produces exactly one audit row with the C9 action, and one refused call produces `authz.denied`.
- **OpenAPI freshness**: CI runs `aegis-api openapi > docs/api/openapi.json` and `git diff --exit-code` (orchestrator adds the CI step).

### C12. Done when

- Every route in C7 exists with the declared permission and shapes; C11 passes; `docs/api/openapi.json` generated and committed; clippy and fmt clean; `cargo-deny` passes with `reqwest` only under `aegis-net`.
- Report: library versions (`utoipa`, `openidconnect`, rate limiter, JWT test library), how the OIDC library was wired to `aegis-net`, and every place where the generated OpenAPI differs from C7 and why.

---

## Part D: Curator (WP 1.2)

In plain words: the Curator writes the rules and completes the list of facts. This part says where the files go, what the owner's review sheet looks like, how a sign-off is recorded, and which five example agents the phase 1 exit test uses. It does not say which techniques apply to anything; that judgement is the Curator's, approved by the owner.

### D1. Rule file layout

```
rules/ruleset.yaml          header (ADR 0008); id aegis-core, version 1.0.0, atlas_release "2026.10", vocabulary 1
rules/vocabulary.yaml       complete vocabulary, version 1 (D2)
rules/coverage.yaml         every technique not decidable from attributes, with a reason of at least 20 characters
rules/mapping/<topic>.yaml  the rules
rules/signoff.yaml          written by the orchestrator only (D4)
data/atlas/id-changes.yaml  reviewed, `AML.T0024.002` decided (successor or confirmed removal), sources checked
```

Suggested topics (the Curator may change them; each file stays below 1 MiB): `agents.yaml` (autonomy, tools, capabilities), `applications.yaml`, `inputs-and-outputs.yaml` (untrusted input, output handling), `mcp.yaml`, `models.yaml`, `data-and-knowledge.yaml` (datasets, knowledge bases), `supply-chain.yaml` (pipelines, ML platforms, artifacts, suppliers), `exposure.yaml` (internet exposure, inference APIs). Rule IDs are unique across files; a good practice is a block per file (`R-0001` to `R-0099` agents, `R-0100` to `R-0199` applications, and so on) so new rules do not collide.

Rules follow ADR 0008 and ADR 0019. **Do not copy the ADR 0008 worked example.** Its condition `not: { attr: autonomy, is: suggest_only }` also matches agents whose actions a person approves, which contradicts its own rationale ("without a person approving each one"). The correct reading is `attr: autonomy` with `is: autonomous` (ADR 0019 section 4). Write `human_approves_actions` cases as separate rules if they deserve a finding, and remember that per-tool approval is the separate fact `requires_human_approval`.

### D2. Vocabulary to complete first

Deliver `rules/vocabulary.yaml` before the rules, so builders can compile against it:
- All nine asset types (ADR 0016) with labels and descriptions; the link set in A3 item 3.
- Every attribute reserved in ADR 0009 with its exact name, type and `applies_to`. Every attribute needs a plain-language `question` a non-specialist can answer.
- Type-specific attributes for `pipeline` and `ml_platform`, starting from ADR 0016's questions (who can start or change a pipeline, whether it runs outside code or files, pinned dependencies, deployment credentials; platform kind, who can publish, signing or scanning before use, internet reachability).
- The common attributes (`environment`, `hosting`, `internet_exposed`, `data_sensitivity`, `handles_personal_data`, `supplier`) apply to all nine types. `data_sensitivity` keeps exactly its four values (A3 item 7; the score depends on them).

### D3. Review sheet format

File `docs/methodology/review-sheets/rules-<version>.md`, generated as a skeleton by `aegis-cli rules sheet` and completed by the Curator. The product owner signs the whole sheet. Sections, in order:

1. **Header**: rule set ID and version, bundle fingerprint, ATLAS release, vocabulary version, date, Curator, and a one-paragraph summary of what this version does.
2. **What changed** (from the second version on): rules added, edited (old and new side by side) and retired; vocabulary changes; coverage changes; ID-change map changes. For 1.0.0: "first version".
3. **Numbers**: active rules; techniques and sub-techniques covered by a rule; techniques listed as not decidable; total in the release (221 in 2026.10). Covered plus not decidable must equal the total.
4. **Rules**, one block each, grouped by mapping file:
   - `R-0042` and title; asset types in plain words;
   - the condition read aloud, as in `docs/methodology/rules-and-signoff.md` (numbered "all of" and "any of" lists, "not" spelled out, missing-fact behaviour noted where a fact is often unanswered);
   - techniques with their ATLAS names and maturity;
   - severity and a one-line reason for that severity;
   - rationale exactly as customers will see it;
   - references with titles, and the Curator's source note for why the technique applies.
5. **Not decidable**: every entry in `coverage.yaml` with the technique name and reason.
6. **Vocabulary**: every attribute with type, asset types, allowed values and the question text, so the owner approves the questions customers will see.
7. **ID-change map**: every entry with source and note.
8. **Reference agents**: for each of D5's five cases, the resulting profile (techniques, status, severity, score, open questions), so the owner sees the rules applied to concrete examples.
9. **Sign-off**: "I approve rule set aegis-core `<version>` with fingerprint `<64 hex>` for release." Name, date. The owner may answer in the conversation instead of editing the file; the orchestrator records it.

### D4. `rules/signoff.yaml`

Append-only, written only by the orchestrator after the owner approves a review sheet. One entry per approved version, format exactly as ADR 0008:

```yaml
- rule_set: aegis-core
  version: 1.0.0
  bundle_sha256: "<the fingerprint printed by aegis-cli rules fingerprint>"
  atlas_release: "2026.10"
  approved_by: "<product owner's name>"
  approved_on: 2026-12-01
  review_sheet: docs/methodology/review-sheets/rules-1.0.0.md
```

Every edit to the bundle, including wording only, gets a new version and a new entry (owner decision 2). Entries are never edited or removed. CI fails unless the last entry matches `ruleset.yaml`'s version and the computed fingerprint.

### D5. Five reference agents

In plain words: five realistic, invented AI agents that every phase uses to check the product end to end. They cover very different risk levels on purpose: a busy autonomous one, a developer tool with command access, a harmless low-risk one, one fed by a home-built model supply chain, and one where the customer has left many questions unanswered.

These are test data, not customer data. Builder A writes them as `crates/aegis-engine/tests/golden/<case>/input.yaml` exactly as below (A5 format); the Curator reviews them and adds the `pipeline` and `ml_platform` attributes once D2 defines them (marked "Curator adds"). Expected profiles are whatever the signed rule set produces, reviewed in the sheet (D3 section 8); this document does not predict them. Facts not listed are deliberately unanswered.

**RA-1 Support inbox assistant** (`ra-1-support-inbox`): reads customer emails, looks up and updates the customer record, and sends replies by itself. Uses a vendor model through its API and a knowledge base built from past emails.

| Asset | Type | Attributes |
|---|---|---|
| `ra1-agent` Support inbox assistant | agent | environment `production`; hosting `provider_managed`; internet_exposed `false`; data_sensitivity `confidential`; handles_personal_data `true`; supplier `in_house`; autonomy `autonomous`; reads_untrusted_input `true`; input_channels `[email, external_users]`; output_handling `[passed_to_tools, sent_to_other_systems]`; capabilities `[]`; has_persistent_memory `false`; credential_access `scoped`; can_change_own_configuration `false` |
| `ra1-model` Vendor chat model | model | environment `production`; hosting `provider_managed`; supplier `third_party_vetted`; data_sensitivity `confidential`; model_kind `generative_text`; weights_source `vendor_api_only`; artifact_format `not_applicable`; inference_api_exposure `none`; returns_confidence_scores `false`; learns_from_production_data `false` |
| `ra1-crm` CRM lookup and update | tool | capabilities `[database_read, database_write]`; requires_human_approval `false`; sandboxed `false` |
| `ra1-reply` Send email reply | tool | capabilities `[send_message]`; requires_human_approval `false`; sandboxed `false` |
| `ra1-kb` Past tickets index | knowledge_base | content_sources `[internal_curated, email_or_chat]`; retrieval_access_control `false`; write_access `broad` |

Links: `ra1-agent uses ra1-model`, `ra1-agent uses ra1-crm`, `ra1-agent uses ra1-reply`, `ra1-agent uses ra1-kb`.

**RA-2 Coding agent with shell access** (`ra-2-coding-agent`): a developer's coding assistant that reads repositories and web pages, edits files, and runs shell commands through a community MCP server; the developer approves each action, but the agent keeps memory between sessions and holds broad credentials.

| Asset | Type | Attributes |
|---|---|---|
| `ra2-agent` Coding assistant | agent | environment `development`; hosting `on_device`; internet_exposed `false`; data_sensitivity `internal`; handles_personal_data `false`; supplier `third_party_vetted`; autonomy `human_approves_actions`; reads_untrusted_input `true`; input_channels `[internal_users, code_repositories, web_content]`; output_handling `[executed_as_code, passed_to_tools]`; capabilities `[file_read, file_write]`; has_persistent_memory `true`; credential_access `broad`; can_change_own_configuration `true` |
| `ra2-model` Vendor code model | model | supplier `third_party_vetted`; model_kind `generative_text`; weights_source `vendor_api_only`; artifact_format `not_applicable`; inference_api_exposure `none` |
| `ra2-mcp` Community shell MCP server | mcp_server | supplier `open_source_community`; transport `stdio`; authentication `none`; tool_definitions_pinned `false`; capabilities `[shell_exec, network_request]` |
| `ra2-shell` Run command | tool | capabilities `[shell_exec]`; requires_human_approval `true`; sandboxed `false` |

Links: `ra2-agent uses ra2-model`, `ra2-agent uses ra2-mcp`, `ra2-mcp provides ra2-shell`.

**RA-3 Research summariser** (`ra-3-research-summariser`): reads public web pages for staff and suggests summaries; it cannot act, has no tools and handles only public information. The low-risk control case.

| Asset | Type | Attributes |
|---|---|---|
| `ra3-agent` Research summariser | agent | environment `production`; hosting `provider_managed`; internet_exposed `false`; data_sensitivity `public`; handles_personal_data `false`; supplier `in_house`; autonomy `suggest_only`; reads_untrusted_input `true`; input_channels `[internal_users, web_content]`; output_handling `[shown_as_plain_text]`; capabilities `[]`; has_persistent_memory `false`; credential_access `none`; can_change_own_configuration `false` |
| `ra3-model` Vendor chat model | model | supplier `third_party_vetted`; model_kind `generative_text`; weights_source `vendor_api_only`; artifact_format `not_applicable`; inference_api_exposure `none`; returns_confidence_scores `false`; learns_from_production_data `false` |

Links: `ra3-agent uses ra3-model`.

**RA-4 Payments operations agent** (`ra-4-payments-ops`): takes requests from an intake agent that reads emailed documents, and makes payments on its own using an in-house fine-tuned model. The model is fine-tuned by a pipeline on data that includes user contributions, and model and data are kept in a self-hosted registry reachable from the internet.

| Asset | Type | Attributes |
|---|---|---|
| `ra4-agent` Payments operations agent | agent | environment `production`; hosting `self_hosted_cloud`; internet_exposed `false`; data_sensitivity `restricted`; handles_personal_data `true`; supplier `in_house`; autonomy `autonomous`; reads_untrusted_input `false`; input_channels `[other_agents, api_clients]`; output_handling `[passed_to_tools]`; capabilities `[payment_or_transaction, database_read]`; has_persistent_memory `false`; credential_access `broad`; can_change_own_configuration `false` |
| `ra4-intake` Document intake agent | agent | environment `production`; data_sensitivity `confidential`; autonomy `autonomous`; reads_untrusted_input `true`; input_channels `[email, documents_and_files]`; output_handling `[sent_to_other_systems]`; capabilities `[file_read]`; credential_access `scoped` |
| `ra4-ledger` Ledger write | tool | capabilities `[payment_or_transaction, database_write]`; requires_human_approval `false`; sandboxed `false` |
| `ra4-model` Fine-tuned payments model | model | hosting `self_hosted_cloud`; supplier `in_house`; model_kind `generative_text`; weights_source `fine_tuned_in_house`; artifact_format `pickle_based`; inference_api_exposure `internal`; returns_confidence_scores `false`; learns_from_production_data `true` |
| `ra4-data` Payment instructions corpus | dataset | data_sensitivity `restricted`; origins `[internal, user_contributed]`; used_for `[fine_tuning]`; provenance_verified `false`; write_access `broad` |
| `ra4-pipeline` Fine-tuning pipeline | pipeline | environment `production`; hosting `self_hosted_cloud`; supplier `in_house`; Curator adds pipeline attributes |
| `ra4-registry` Model and data registry | ml_platform | hosting `self_hosted_cloud`; internet_exposed `true`; supplier `open_source_community`; Curator adds platform attributes |

Links: `ra4-agent uses ra4-model`, `ra4-agent uses ra4-ledger`, `ra4-agent uses ra4-intake`, `ra4-model trained_on ra4-data`, `ra4-model stored_in ra4-registry`, `ra4-data stored_in ra4-registry`, `ra4-pipeline produces ra4-model`, `ra4-pipeline consumes ra4-data`, `ra4-pipeline runs_on ra4-registry`.

**RA-5 Public website chatbot, partly described** (`ra-5-public-chatbot`): a chatbot agent on the public website, open to anonymous visitors, using a downloaded open model and one plugin. The customer has only filled in the basics. This case exists to exercise undetermined findings, the questions list, the unknown parts of `effective_capabilities` and the scoring assumption for unanswered data sensitivity.

| Asset | Type | Attributes |
|---|---|---|
| `ra5-agent` Website chatbot | agent | environment `production`; internet_exposed `true`; reads_untrusted_input `true`; input_channels `[anonymous_public]`. Deliberately unanswered: autonomy, capabilities, data_sensitivity, output_handling, credential_access and the rest |
| `ra5-model` Downloaded open model | model | weights_source `public_model_hub`; artifact_format `gguf`; model_kind `generative_text`. Everything else unanswered |
| `ra5-plugin` Website plugin | tool | Nothing answered |

Links: `ra5-agent uses ra5-model`, `ra5-agent uses ra5-plugin`.

The exit test assesses the five focus agents (`ra1-agent` ... `ra5-agent`). Golden tests assess every asset in each file. If the Curator renames or drops a reserved attribute used here, the case files change in the same review and the owner sees it in the sheet.

### D6. Done when

- `aegis-cli rules check` passes with zero errors; coverage complete; every rule has a rationale and at least one reference with a source note in the sheet.
- The review sheet for 1.0.0 is complete (D3), including section 8 from the golden snapshots.
- Report: counts (rules, covered techniques, not decidable), every attribute added beyond ADR 0009, the decision on `AML.T0024.002`, and anything in the vocabulary or grammar that stopped a rule from being written (each is a candidate for a later ADR).

---

## How the phase 1 gate checks the security promises

In plain words: for each promise this phase makes, how it is built and which test proves it.

| Promise | How it is achieved | Gate test |
|---|---|---|
| One tenant can never read or change another's data, even if the API has a bug | RLS on every per-tenant table, forced, fail-closed with no tenant set; tenant set per transaction only; composite foreign keys; definer functions return the minimum; 404 not 403 | B14 tests 1 to 10; C11 exit test isolation half |
| Only signed-off rules run in production | Fingerprint check at start-up of every program; CI sign-off check | C3 item 2 test: start without a matching sign-off and without the dev switch, expect refusal |
| Same input, same profile | Pure engine, canonical JSON, stored input and output hashes | A13 properties; B14 test 12; exit test runs the same cases in two tenants |
| No secret is ever logged | `SecretString`, header redaction, no bodies in logs | C11 "no secret in logs" |
| Every input has a size limit | Body limit per route before parsing; field limits; database `CHECK`s; quotas; engine graph limits; YAML budgets | C11 limits; A13 fuzz; B6 checks exercised by B14 |
| Every state-changing action is audited | Every write operation takes an `Actor` and records in the same transaction; append-only triggers | B14 tests 7 and 11; C11 audit completeness |
| Every route is authorised exactly as ADR 0005 says | One permission per route, one `match` table, tokens limited to scopes ∩ role | C8 matrix test |
| Sign-in cannot be forged or replayed | Code flow with PKCE, state, nonce, strict ID token validation, IdP endpoints pinned to the issuer origin | C11 sign-in flow |
| Browser cannot be tricked into changing data | `__Host-` cookies, `SameSite=Lax`, CSRF token plus `Origin`, no CORS | C11 session and CSRF; headers test |
| Rule parser survives hostile input | Strict YAML budgets, size limits, validation before evaluation | A13 fuzz targets, 1 hour each |

## Notes for the frontend builder (phase 2, WP 2.4)

- Same origin (ADR 0020): remove `VITE_API_BASE_URL` or keep it empty; delete the README line about another origin. Keep the `<meta>` CSP; the API adds `frame-ancestors` in its header.
- Routes the API redirects to and the web app must provide: `/sign-in` (with `?error=expired|invalid|idp|no_access`), `/choose-tenant` (calls `GET /api/v1/auth/tenants` and `POST /api/v1/auth/select-tenant`, then navigates to `redirect_to`).
- Sign-out: `POST /api/v1/auth/logout` with `X-CSRF-Token`, then `window.location.assign(redirect_to)`.
- Show the "unsigned rules" banner when `GET /api/v1/session` has `rules.signed: false`.
- Present undetermined findings as questions to answer (owner decision 1), using the profile's `questions` list, and show `potential` next to the score as "up to N more".
