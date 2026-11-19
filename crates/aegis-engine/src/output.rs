//! Output types (handoff A8). Every `Vec` is sorted as documented; maps are `BTreeMap`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::rules::{RuleReference, Severity};

/// One assessment of one asset.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Assessment {
    /// 1.
    pub output_format: u32,
    /// [`crate::ENGINE_VERSION`].
    pub engine_version: &'static str,
    /// [`crate::SCORING_VERSION`].
    pub scoring_version: u32,
    /// The rule set used.
    pub rule_set: RuleSetRef,
    /// ATLAS release.
    pub atlas_release: String,
    /// Vocabulary version.
    pub vocabulary_version: u32,
    /// The assessed asset.
    pub asset: AssetRef,
    /// Agents only.
    pub effective_capabilities: Option<DerivedSet>,
    /// One per active rule for this asset type, by rule ID.
    pub evaluations: Vec<RuleEvaluation>,
    /// By technique ID, then rule ID.
    pub findings: Vec<Finding>,
    /// By technique ID.
    pub techniques: Vec<TechniqueResult>,
    /// Focus asset first, then by asset ID, then attribute.
    pub questions: Vec<Question>,
    /// Asset score.
    pub score: AssetScore,
}

/// The rule set an assessment used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleSetRef {
    /// ID.
    pub id: String,
    /// Version.
    pub version: String,
    /// Bundle fingerprint, hex.
    pub bundle_sha256: String,
    /// True when a sign-off matches the fingerprint.
    pub signed: bool,
}

/// The assessed asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssetRef {
    /// ID.
    pub id: String,
    /// Type.
    #[serde(rename = "type")]
    pub asset_type: String,
    /// Name.
    pub name: String,
}

/// Three-valued result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Tri {
    True,
    False,
    Unknown,
}

/// State of one capability value in `effective_capabilities`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Presence {
    Present,
    Absent,
    Unknown,
}

/// One source of `effective_capabilities`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DerivedSource {
    /// Asset ID.
    pub asset_id: String,
    /// Asset type.
    #[serde(rename = "type")]
    pub asset_type: String,
    /// Whether it had `capabilities`.
    pub has_capabilities: bool,
}

/// The derived attribute (ADR 0009, ADR 0019).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DerivedSet {
    /// The agent's own `capabilities` is missing and it uses no tool or MCP server.
    pub wholly_missing: bool,
    /// Every value of the `capability` value set.
    pub values: BTreeMap<String, Presence>,
    /// Sources, by asset ID.
    pub sources: Vec<DerivedSource>,
}

/// The evaluation trace of one rule (ADR 0006, ADR 0019).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RuleEvaluation {
    /// Rule ID.
    pub rule_id: String,
    /// Rule title.
    pub title: String,
    /// Result of `when`.
    pub result: Tri,
    /// Every evaluated node, in pre-order.
    pub evidence: Vec<Evidence>,
}

/// Kind of condition node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum NodeKind {
    All,
    Any,
    Not,
    Attr,
    Linked,
}

/// The tested values of `effective_capabilities` as seen by one test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedActual {
    /// See [`DerivedSet::wholly_missing`].
    pub wholly_missing: bool,
    /// The values named by the operator.
    pub values: BTreeMap<String, Presence>,
}

/// What a node found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Actual {
    Value(Value),
    Missing,
    Derived(DerivedActual),
    LinkedCount(u32),
}

/// Where a value came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// `manual`, `scan`, `discovery`, `import`, `mcp`, `api`, or `derived`.
    pub source: String,
    /// Reference.
    pub source_ref: Option<String>,
    /// User or token ID.
    pub set_by: Option<String>,
    /// RFC 3339 time.
    pub set_at: Option<String>,
    /// For `derived`: the sources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<DerivedSource>>,
}

/// One evaluated condition node.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Evidence {
    /// Like `when.all[2].linked.where.any[0]`.
    pub path: String,
    /// `self` or `<type>:<asset id>`.
    pub subject: String,
    /// Node kind.
    pub node: NodeKind,
    /// Attribute tested.
    pub attribute: Option<String>,
    /// Operator.
    pub operator: Option<String>,
    /// Value given in the rule.
    pub expected: Option<Value>,
    /// What was found; `null` for `all`, `any` and `not`.
    pub actual: Option<Actual>,
    /// Provenance of the value.
    pub provenance: Option<Provenance>,
    /// Result.
    pub result: Tri,
}

/// Finding status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum FindingStatus {
    Applies,
    Undetermined,
}

/// One (technique, rule) finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// Technique.
    pub technique_id: String,
    /// Rule.
    pub rule_id: String,
    /// Status.
    pub status: FindingStatus,
    /// Rule severity.
    pub severity: Severity,
    /// Rule rationale.
    pub rationale: String,
    /// Rule references.
    pub references: Vec<RuleReference>,
    /// Missing facts, sorted (undetermined only).
    pub missing_attributes: Vec<String>,
}

/// Control state of a mitigation (ADR 0017).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ControlState {
    NotRecorded,
    Implemented,
    Verified,
}

/// Control states by mitigation ID (phase 1 callers pass an empty map).
pub type ControlStates = BTreeMap<String, ControlState>;

/// A mitigation linked to a technique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MitigationRef {
    /// ID.
    pub id: String,
    /// Name.
    pub name: String,
    /// How it applies to the technique (untrusted ATLAS text).
    pub description: String,
    /// State for this asset.
    pub control_state: ControlState,
}

/// The ADR 0017 calculation for one technique, with the ADR 0022 family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TechniqueScore {
    /// Severity used.
    pub severity: Severity,
    /// Weight of severity.
    pub s: u32,
    /// ATLAS maturity.
    pub maturity: String,
    /// Weight of maturity.
    pub l: u32,
    /// Data sensitivity used.
    pub data_sensitivity: String,
    /// Weight of data sensitivity.
    pub d: u32,
    /// True when data sensitivity was not answered.
    pub d_assumed: bool,
    /// `S x L x D`.
    pub inherent: u32,
    /// Best control state among linked mitigations.
    pub defence: ControlState,
    /// Defence factor in quarters.
    pub f: u32,
    /// `(I x F + 3) / 4`.
    pub residual: u32,
    /// Technique family (the parent technique ID, ADR 0022).
    pub family: String,
    /// True when this residual is the one its family adds to `total` (applies) or to `potential`
    /// (undetermined). Ties go to the lowest technique ID.
    pub counted: bool,
}

/// One technique in the profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TechniqueResult {
    /// ID.
    pub technique_id: String,
    /// Name in the release used.
    pub name: String,
    /// Tactics, matrix order.
    pub tactic_ids: Vec<String>,
    /// `Feasible`, `Demonstrated` or `Realized`.
    pub maturity: String,
    /// Combined status.
    pub status: FindingStatus,
    /// Highest severity among findings with that status.
    pub severity: Severity,
    /// Those findings' rules, sorted.
    pub rule_ids: Vec<String>,
    /// Calculation.
    pub score: TechniqueScore,
    /// Linked mitigations, by ID.
    pub mitigations: Vec<MitigationRef>,
}

/// Rating band.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Rating {
    Critical,
    High,
    Medium,
    Low,
    None,
}

impl Rating {
    /// Band for a residual score (ADR 0017).
    pub fn of(r: u32) -> Rating {
        match r {
            0 => Rating::None,
            1..=9 => Rating::Low,
            10..=19 => Rating::Medium,
            20..=39 => Rating::High,
            _ => Rating::Critical,
        }
    }

    /// Lowercase name.
    pub fn as_str(self) -> &'static str {
        match self {
            Rating::Critical => "critical",
            Rating::High => "high",
            Rating::Medium => "medium",
            Rating::Low => "low",
            Rating::None => "none",
        }
    }
}

/// A default the score used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Assumption {
    /// Attribute.
    pub attribute: String,
    /// Value assumed.
    pub assumed: String,
    /// Why.
    pub reason: String,
}

/// The asset's score (ADR 0017 as amended by ADR 0022).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssetScore {
    /// Sum over families of the highest applying residual.
    pub total: u32,
    /// Sum over families of how much undetermined techniques could add.
    pub potential: u32,
    /// From the worst applying technique.
    pub rating: Rating,
    /// From the worst undetermined technique.
    pub potential_rating: Rating,
    /// Defaults used.
    pub assumptions: Vec<Assumption>,
}

/// The asset a question is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuestionSubject {
    /// ID.
    pub asset_id: String,
    /// Type.
    #[serde(rename = "type")]
    pub asset_type: String,
    /// Name.
    pub name: String,
}

/// One open question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Question {
    /// Whose fact.
    pub subject: QuestionSubject,
    /// Attribute.
    pub attribute: String,
    /// Vocabulary label.
    pub label: String,
    /// Vocabulary question.
    pub question: String,
    /// Techniques it would help settle, sorted.
    pub techniques: Vec<String>,
    /// Rules it would help settle, sorted.
    pub rules: Vec<String>,
    /// True when the score assumed a value for it.
    pub used_by_score: bool,
}
