//! The narrow seam between this crate and `aegis-engine` (builder A, WP 1.3).
//!
//! `aegis-engine` did not exist when this crate was written, so the operations that need it take
//! `&dyn Engine` and store engine values as `jsonb`. The program wiring (API, MCP, CLI) implements
//! this trait over `aegis_engine::bundled()` with a few lines; nothing here depends on the engine's
//! Rust types. Once the engine exists the trait can stay, or be replaced by direct calls.

use chrono::NaiveDate;
use serde_json::Value;

/// The compiled rule bundle, as stored in `rule_sets` and `signoffs`.
#[derive(Debug, Clone)]
pub struct RuleSetInfo {
    /// Bundle fingerprint (ADR 0008).
    pub bundle_sha256: [u8; 32],
    /// Rule set ID, `^[a-z0-9-]{3,40}$`.
    pub id: String,
    /// Version, 5 to 64 characters.
    pub version: String,
    /// Title.
    pub title: String,
    /// ATLAS release the rules were written for.
    pub atlas_release: String,
    /// Vocabulary version, at least 1.
    pub vocabulary_version: u32,
    /// True when a sign-off matches the fingerprint.
    pub signed: bool,
    /// `aegis_engine::ENGINE_VERSION`.
    pub engine_version: String,
    /// `aegis_engine::SCORING_VERSION`.
    pub scoring_version: u32,
    /// The matching `rules/signoff.yaml` entry, if any.
    pub signoff: Option<SignoffInfo>,
}

/// A sign-off entry.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct SignoffInfo {
    pub approved_by: String,
    pub approved_on: NaiveDate,
    pub review_sheet: String,
}

/// One row for `assessment_findings`, taken from `Assessment.findings` (A8).
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct FindingRow {
    pub technique_id: String,
    pub rule_id: String,
    /// `applies` or `undetermined`.
    pub status: String,
    /// `info`, `low`, `medium`, `high` or `critical`.
    pub severity: String,
    pub missing_attributes: Vec<String>,
}

/// The result of one assessment.
#[derive(Debug, Clone)]
pub struct EngineRun {
    /// SHA-256 of `canonical_json` of the validated `AssetGraphInput`.
    pub input_sha256: [u8; 32],
    /// The `Assessment` (A8) as JSON.
    pub output: Value,
    /// SHA-256 of `canonical_json(&assessment)`.
    pub output_sha256: [u8; 32],
    /// Findings with status `applies` (per finding row).
    pub applies_count: u32,
    /// Findings with status `undetermined`.
    pub undetermined_count: u32,
    /// `score.total`.
    pub score: u32,
    /// `score.potential`.
    pub potential_score: u32,
    /// `score.rating`.
    pub rating: String,
    /// `score.potential_rating`.
    pub potential_rating: String,
    /// `Assessment.findings`.
    pub findings: Vec<FindingRow>,
}

/// What `aegis-db` needs from the engine. Errors are plain messages (no untrusted values).
pub trait Engine: Send + Sync {
    /// `Vocabulary::validate_attribute`: the normalised value, or why it is refused.
    fn validate_attribute(
        &self,
        asset_type: &str,
        name: &str,
        value: &Value,
    ) -> Result<Value, String>;
    /// `Vocabulary::link_allowed`.
    fn link_allowed(&self, from_type: &str, rel: &str, to_type: &str) -> bool;
    /// The compiled bundle.
    fn rule_set(&self) -> RuleSetInfo;
    /// Parse `input_graph` as `AssetGraphInput`, `validate_graph`, and hash its canonical JSON.
    fn input_sha256(&self, input_graph: &Value) -> Result<[u8; 32], String>;
    /// Validate and `assess` with the pinned ATLAS release and empty `ControlStates`.
    fn assess(&self, input_graph: &Value) -> Result<EngineRun, String>;
}
