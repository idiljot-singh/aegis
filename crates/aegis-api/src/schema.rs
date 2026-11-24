//! OpenAPI document (ADR 0010). Response types below describe the JSON the handlers send (the
//! handlers serialise `aegis-db` types, which do not derive `ToSchema`). Engine output types (A8)
//! and the vocabulary are free-form objects here: they belong to `aegis-engine` and are passed
//! through as stored.
#![allow(dead_code, missing_docs)]

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use utoipa::{OpenApi, ToSchema};
use uuid::Uuid;

use crate::routes::{
    assets as a, auth_routes as au, catalog as c, controls as co, imports as im, reports as rp,
    review as rv, risk as rk, tenant as t,
};

#[derive(ToSchema)]
pub struct Page<T: ToSchema> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
}

#[derive(ToSchema)]
pub struct Items<T: ToSchema> {
    pub items: Vec<T>,
}

#[derive(ToSchema)]
pub struct Status {
    pub status: String,
}

#[derive(ToSchema)]
pub struct RedirectTo {
    pub redirect_to: String,
}

#[derive(ToSchema)]
pub struct TenantChoice {
    pub tenant_id: Uuid,
    pub tenant_name: String,
    pub role: String,
}

#[derive(ToSchema)]
pub struct SessionUser {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
}

#[derive(ToSchema)]
pub struct TenantRef {
    pub id: Uuid,
    pub name: String,
}

#[derive(ToSchema)]
pub struct RuleSetRef {
    pub id: String,
    pub version: String,
    pub bundle_sha256: String,
    pub signed: bool,
}

#[derive(ToSchema)]
pub struct Session {
    /// `session` or `api_token`.
    pub auth: String,
    pub user: SessionUser,
    pub tenant: TenantRef,
    pub role: String,
    pub permissions: Vec<String>,
    pub scopes: Option<Vec<String>>,
    pub csrf_token: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub edition: crate::config::Edition,
    pub rules: RuleSetRef,
}

#[derive(ToSchema)]
pub struct Tenant {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    /// Facts older than this many days are listed to re-check (30 to 730, ADR 0027).
    pub fact_review_days: i32,
    /// A verification counts for this many days (30 to 730, ADR 0023).
    pub verification_valid_days: i32,
}

#[derive(ToSchema)]
pub struct Member {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}

#[derive(ToSchema)]
pub struct Invitation {
    pub id: Uuid,
    pub email: String,
    pub role: String,
    pub invited_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    /// `open`, `accepted`, `revoked` or `expired`.
    pub status: String,
}

#[derive(ToSchema)]
pub struct TokenOwner {
    pub id: Uuid,
    pub display_name: String,
}

#[derive(ToSchema)]
pub struct Token {
    pub id: Uuid,
    pub name: String,
    pub display_prefix: String,
    pub scopes: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub owner: TokenOwner,
}

#[derive(ToSchema)]
pub struct TokenCreated {
    pub token: Token,
    /// `aegis_pat_...`, shown once.
    pub secret: String,
}

#[derive(ToSchema)]
pub struct AuditEntry {
    pub id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub actor_type: String,
    pub actor_id: Option<Uuid>,
    pub token_id: Option<Uuid>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub outcome: String,
    pub request_id: Option<Uuid>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub details: Value,
}

#[derive(ToSchema)]
pub struct AssetRef {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
}

#[derive(ToSchema)]
pub struct Attribute {
    pub name: String,
    pub value: Value,
    pub source: String,
    pub source_ref: Option<String>,
    pub set_by_user_id: Option<Uuid>,
    pub set_by_token_id: Option<Uuid>,
    pub set_at: DateTime<Utc>,
    /// Last re-confirmation (ADR 0027); cleared when the value changes.
    pub confirmed_at: Option<DateTime<Utc>>,
    pub confirmed_by_user_id: Option<Uuid>,
}

#[derive(ToSchema)]
pub struct AssetSummary {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub description: String,
    pub owner_user_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub origin: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(ToSchema)]
pub struct Asset {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub description: String,
    pub owner_user_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub origin: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub attributes: Vec<Attribute>,
}

#[derive(ToSchema)]
pub struct AssetLink {
    pub id: Uuid,
    pub from: AssetRef,
    pub rel: String,
    pub to: AssetRef,
    pub created_at: DateTime<Utc>,
}

#[derive(ToSchema)]
pub struct AssessmentSummary {
    pub id: Uuid,
    pub asset: AssetRef,
    pub created_at: DateTime<Utc>,
    pub trigger: String,
    pub rule_set: RuleSetRef,
    pub atlas_release: String,
    pub engine_version: String,
    pub scoring_version: i32,
    pub applies_count: i32,
    pub undetermined_count: i32,
    pub score: i32,
    pub potential_score: i32,
    pub rating: String,
    pub potential_rating: String,
}

#[derive(ToSchema)]
pub struct Resolution {
    /// `current`, `replaced`, `removed`, `unknown` or `malformed`.
    pub status: String,
    pub by: Vec<String>,
    pub since_release: Option<String>,
}

#[derive(ToSchema)]
pub struct Profile {
    pub asset: AssetRef,
    pub assessment: AssessmentSummary,
    pub is_current: bool,
    pub stale_reasons: Vec<String>,
    /// `AssetScore` (engine, A8).
    pub score: AssetScore,
    /// `TechniqueResult[]` (engine, A8).
    pub techniques: Vec<TechniqueResult>,
    /// `Question[]` (engine, A8).
    pub questions: Vec<Question>,
    /// Only for technique IDs not current in the pinned release.
    pub current_ids: std::collections::BTreeMap<String, Resolution>,
}

#[derive(ToSchema)]
pub struct AssessmentRun {
    pub summary: AssessmentSummary,
    pub profile: Profile,
}

#[derive(ToSchema)]
pub struct AssessmentDetail {
    pub summary: AssessmentSummary,
    pub input_graph: Value,
    pub output: Value,
    pub input_sha256: String,
    pub output_sha256: String,
}

#[derive(ToSchema)]
pub struct Finding {
    pub assessment_id: Uuid,
    pub asset: AssetRef,
    pub technique_id: String,
    pub technique_name: String,
    pub rule_id: String,
    pub rule_title: String,
    pub status: String,
    pub severity: String,
    pub rationale: String,
    pub references: Vec<RuleReference>,
    pub missing_attributes: Vec<String>,
    /// `Evidence[]` (engine, A8).
    pub evidence: Vec<RuleEvidence>,
}

#[derive(ToSchema)]
pub struct Snapshot {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub assessment_id: Uuid,
    pub reason: String,
    pub rule_set: RuleSetRef,
    pub atlas_release: String,
    pub scoring_version: i32,
    pub assets_total: i32,
    pub assets_assessed: i32,
    pub assets_on_old_rules: i32,
    pub score_total: i32,
    pub potential_score_total: i32,
    pub rating_counts: Value,
    pub technique_counts: Value,
}

#[derive(ToSchema)]
pub struct Signoff {
    pub approved_by: String,
    pub approved_on: NaiveDate,
    pub review_sheet: String,
}

#[derive(ToSchema)]
pub struct RuleSet {
    pub id: String,
    pub version: String,
    pub title: String,
    pub bundle_sha256: String,
    pub atlas_release: String,
    pub vocabulary_version: u32,
    pub signed: bool,
    pub signoff: Option<Signoff>,
}

#[derive(ToSchema)]
pub struct Rule {
    pub id: String,
    pub title: String,
    pub status: String,
    pub applies_to: Vec<String>,
    pub when: Value,
    pub techniques: Vec<String>,
    pub severity: String,
    pub rationale: String,
    pub references: Vec<RuleReference>,
}

#[derive(ToSchema)]
pub struct Release {
    pub release: String,
    pub format_version: String,
    pub modified: NaiveDate,
    pub sha256: String,
    pub current: bool,
}

#[derive(ToSchema)]
pub struct Tactic {
    pub id: String,
    pub name: String,
    pub description: String,
    pub position: i32,
}

#[derive(ToSchema)]
pub struct TechniqueRow {
    pub id: String,
    pub name: String,
    pub maturity: String,
    pub platforms: Vec<String>,
    pub tactic_ids: Vec<String>,
    pub parent_id: Option<String>,
}

#[derive(ToSchema)]
pub struct Related {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(ToSchema)]
pub struct TechniqueDetail {
    pub id: String,
    pub name: String,
    pub description: String,
    pub refs: Value,
    pub maturity: String,
    pub platforms: Vec<String>,
    pub tactic_ids: Vec<String>,
    pub parent_id: Option<String>,
    pub subtechnique_ids: Vec<String>,
    pub mitigations: Vec<Related>,
    pub case_study_ids: Vec<String>,
}

#[derive(ToSchema)]
pub struct MitigationRow {
    pub id: String,
    pub name: String,
    pub categories: Vec<String>,
    pub lifecycle_phases: Vec<String>,
}

#[derive(ToSchema)]
pub struct MitigationDetail {
    pub id: String,
    pub name: String,
    pub description: String,
    pub refs: Value,
    pub categories: Vec<String>,
    pub lifecycle_phases: Vec<String>,
    pub techniques: Vec<Related>,
}

#[derive(ToSchema)]
pub struct CaseStudyRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub start_date: NaiveDate,
}

#[derive(ToSchema)]
pub struct CaseStudyDetail {
    pub id: String,
    pub name: String,
    pub description: String,
    pub refs: Value,
    pub kind: String,
    pub target: String,
    pub actor: Option<String>,
    pub reporter: Option<String>,
    pub start_date: NaiveDate,
    pub start_granularity: String,
    pub end_date: Option<NaiveDate>,
    pub end_granularity: Option<String>,
    pub procedure: Value,
    pub technique_ids: Vec<String>,
    pub created: NaiveDate,
    pub modified: NaiveDate,
}

// ---- Engine output (A8), mirrored for the client; the handlers pass the stored JSON through ----

#[derive(ToSchema)]
pub struct EngineMitigation {
    pub id: String,
    pub name: String,
    pub description: String,
    /// `not_recorded`, `implemented` or `verified`.
    pub control_state: String,
}

#[derive(ToSchema)]
pub struct TechniqueScore {
    pub severity: String,
    pub s: i32,
    pub maturity: String,
    pub l: i32,
    pub data_sensitivity: String,
    pub d: i32,
    pub d_assumed: bool,
    pub inherent: i32,
    /// `not_recorded`, `implemented` or `verified`.
    pub defence: String,
    pub f: i32,
    pub residual: i32,
    pub family: String,
    pub counted: bool,
}

#[derive(ToSchema)]
pub struct TechniqueResult {
    pub technique_id: String,
    pub name: String,
    pub tactic_ids: Vec<String>,
    pub maturity: String,
    /// `applies` or `undetermined`.
    pub status: String,
    pub severity: String,
    pub rule_ids: Vec<String>,
    pub score: TechniqueScore,
    pub mitigations: Vec<EngineMitigation>,
}

#[derive(ToSchema)]
pub struct Assumption {
    pub attribute: String,
    pub assumed: String,
    pub reason: String,
}

#[derive(ToSchema)]
pub struct AssetScore {
    pub total: i32,
    pub potential: i32,
    pub rating: String,
    pub potential_rating: String,
    pub assumptions: Vec<Assumption>,
}

#[derive(ToSchema)]
pub struct QuestionSubject {
    pub asset_id: String,
    #[schema(rename = "type")]
    pub asset_type: String,
    pub name: String,
}

#[derive(ToSchema)]
pub struct Question {
    pub subject: QuestionSubject,
    pub attribute: String,
    pub label: String,
    pub question: String,
    pub techniques: Vec<String>,
    pub rules: Vec<String>,
    pub used_by_score: bool,
}

#[derive(ToSchema)]
pub struct RuleReference {
    pub atlas: Option<String>,
    pub url: Option<String>,
    pub title: Option<String>,
}

/// One tested fact of a rule (engine `Evidence`). `expected`, `actual` and `provenance` keep
/// the engine's shapes.
#[derive(ToSchema)]
pub struct RuleEvidence {
    pub path: String,
    pub subject: String,
    pub node: String,
    pub attribute: Option<String>,
    pub operator: Option<String>,
    pub expected: Option<Value>,
    pub actual: Option<Value>,
    pub provenance: Option<Value>,
    /// `true`, `false` or `unknown`.
    pub result: String,
}

// ---- Phase 2 (handoff Part A1, S, T, X) ----

#[derive(ToSchema)]
pub struct MitigationRef {
    pub id: String,
    pub name: String,
}

#[derive(ToSchema)]
pub struct PersonRef {
    pub id: Uuid,
    /// `null` when the person has left the tenant.
    pub display_name: Option<String>,
}

#[derive(ToSchema)]
pub struct ControlTechnique {
    pub technique_id: String,
    pub name: String,
    pub status: String,
    pub residual: i32,
}

#[derive(ToSchema)]
pub struct Control {
    pub id: Uuid,
    pub asset: AssetRef,
    pub mitigation: MitigationRef,
    /// `open`, `in_progress`, `implemented`, `verified` or `not_applicable`.
    pub status: String,
    /// `not_recorded`, `implemented` or `verified` (K4).
    pub engine_state: String,
    pub relevant: bool,
    pub owner: Option<PersonRef>,
    pub due_on: Option<NaiveDate>,
    pub overdue: bool,
    pub note: String,
    pub implemented_at: Option<DateTime<Utc>>,
    pub implemented_by_user_id: Option<Uuid>,
    pub verified_at: Option<DateTime<Utc>>,
    pub verified_by_user_id: Option<Uuid>,
    pub reverify_due: bool,
    pub status_changed_at: DateTime<Utc>,
    pub evidence_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Only on `GET /controls/{id}`.
    pub techniques: Option<Vec<ControlTechnique>>,
}

#[derive(ToSchema)]
pub struct Evidence {
    pub id: Uuid,
    pub control_id: Uuid,
    /// `file` or `link`.
    pub kind: String,
    pub title: String,
    pub url: Option<String>,
    pub file_name: Option<String>,
    pub content_type: Option<String>,
    pub size_bytes: Option<i32>,
    /// Hex SHA-256 of the file.
    pub sha256: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_token_id: Option<Uuid>,
    pub withdrawn_at: Option<DateTime<Utc>>,
    pub withdrawn_by_user_id: Option<Uuid>,
    pub withdraw_reason: Option<String>,
    pub purged: bool,
}

/// `multipart/form-data` with exactly these two parts.
#[derive(ToSchema)]
pub struct EvidenceUpload {
    /// 1 to 200 characters.
    pub title: String,
    /// `.pdf`, `.png`, `.jpg`, `.jpeg`, `.txt`, `.csv`, `.json` or `.md`, 1 byte to 10 MiB.
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(ToSchema)]
pub struct RiskAcceptance {
    pub id: Uuid,
    pub asset: AssetRef,
    pub technique_id: String,
    pub technique_name: String,
    pub reason: String,
    pub expires_on: NaiveDate,
    /// `requested`, `active`, `expired`, `rejected` or `revoked`.
    pub status: String,
    pub expiring_soon: bool,
    pub requested_by: PersonRef,
    pub requested_at: DateTime<Utc>,
    pub decided_by: Option<PersonRef>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decision_note: Option<String>,
    pub revoked_by: Option<PersonRef>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoke_note: Option<String>,
}

#[derive(ToSchema)]
pub struct Reason {
    /// `blocker`, `accepted_blocker`, `possible_blocker`, `assumed_sensitivity`,
    /// `stale_profile`, `rules_unsigned` or `stale_facts`; other fields by code (handoff S1).
    pub code: String,
    pub technique_id: Option<String>,
    pub residual: Option<i32>,
    pub acceptance_id: Option<String>,
    pub expires_on: Option<NaiveDate>,
    pub reasons: Option<Vec<String>>,
    pub count: Option<i32>,
    pub oldest_days: Option<i32>,
}

#[derive(ToSchema)]
pub struct Decision {
    pub review_version: i32,
    /// `go`, `conditional`, `no_go` or `not_assessed`.
    pub verdict: String,
    pub reasons: Vec<Reason>,
}

#[derive(ToSchema)]
pub struct FixEffect {
    pub technique_id: String,
    pub residual_before: i32,
    pub residual_after: i32,
}

#[derive(ToSchema)]
pub struct Fix {
    pub mitigation_id: String,
    pub name: String,
    pub blockers_cleared: i32,
    pub gain: i32,
    pub covers: i32,
    pub effects: Vec<FixEffect>,
}

#[derive(ToSchema)]
pub struct OrgFix {
    pub mitigation_id: String,
    pub name: String,
    pub blockers_cleared: i32,
    pub gain: i32,
    pub covers: i32,
    pub assets: i32,
}

#[derive(ToSchema)]
pub struct ClearingFact {
    pub asset_id: String,
    pub asset_type: String,
    pub asset_name: Option<String>,
    pub attribute: String,
    pub value: Value,
    /// Engine `Provenance` (A8), when recorded.
    pub provenance: Option<Value>,
    pub rules: Vec<String>,
    pub techniques: Vec<String>,
    pub age_days: Option<i32>,
    pub stale: bool,
}

#[derive(ToSchema)]
pub struct FactAge {
    pub asset_id: Uuid,
    pub asset_name: String,
    pub attribute: String,
    pub source: String,
    pub set_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub confirmed_by_user_id: Option<Uuid>,
    pub age_days: i32,
    pub stale: bool,
}

#[derive(ToSchema)]
pub struct AssetReview {
    pub asset: AssetRef,
    pub assessment_id: Option<Uuid>,
    pub decision: Decision,
    pub fixes: Vec<Fix>,
    pub clearing_facts: Vec<ClearingFact>,
    pub facts: Vec<FactAge>,
}

#[derive(ToSchema)]
pub struct VerdictCounts {
    pub go: i32,
    pub conditional: i32,
    pub no_go: i32,
    pub not_assessed: i32,
}

#[derive(ToSchema)]
pub struct ReviewItem {
    pub asset: AssetRef,
    pub verdict: String,
    pub reasons_count: i32,
    pub blockers: i32,
    pub score: Option<i32>,
    pub rating: Option<String>,
    pub potential: Option<i32>,
    pub potential_rating: Option<String>,
    pub stale_facts: i32,
    pub assessed_at: Option<DateTime<Utc>>,
}

#[derive(ToSchema)]
pub struct OrgReview {
    pub counts: VerdictCounts,
    pub fixes: Vec<OrgFix>,
    pub items: Page<ReviewItem>,
}

#[derive(ToSchema)]
pub struct Confirmed {
    pub confirmed: i32,
}

#[derive(ToSchema)]
pub struct HeatmapTactic {
    pub id: String,
    pub name: String,
    pub position: i32,
}

/// Organisation scope fills `applies`, `undetermined`, `defended`, `max_residual`; asset scope
/// fills `status`, `residual`, `f`, `counted`. The other scope's fields are omitted.
#[derive(ToSchema)]
pub struct HeatmapCell {
    pub technique_id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub tactic_ids: Vec<String>,
    pub applies: Option<i32>,
    pub undetermined: Option<i32>,
    pub defended: Option<i32>,
    pub max_residual: Option<i32>,
    pub status: Option<String>,
    pub residual: Option<i32>,
    pub f: Option<i32>,
    pub counted: Option<bool>,
}

#[derive(ToSchema)]
pub struct Heatmap {
    /// `organisation` or `asset`.
    pub scope: String,
    pub asset: Option<AssetRef>,
    pub atlas_release: String,
    pub tactics: Vec<HeatmapTactic>,
    pub cells: Vec<HeatmapCell>,
}

#[derive(ToSchema)]
pub struct TrendPoint {
    pub bucket_start: NaiveDate,
    pub snapshot_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub assets_total: i32,
    pub assets_assessed: i32,
    pub score_total: i32,
    pub potential_score_total: i32,
    pub rating_counts: Value,
    pub blockers: Option<i32>,
    pub controls_relevant: Option<i32>,
    pub controls_implemented: Option<i32>,
    pub controls_verified: Option<i32>,
    pub controls_not_applicable: Option<i32>,
    pub acceptances_active: Option<i32>,
    pub scoring_version: i32,
    pub rule_set: RuleSetRef,
    pub scoring_changed: bool,
    pub rules_changed: bool,
}

#[derive(ToSchema)]
pub struct CompareEnd {
    pub date: NaiveDate,
    pub snapshot: Option<Snapshot>,
}

#[derive(ToSchema)]
pub struct StatusResidual {
    pub status: String,
    pub residual: i32,
}

#[derive(ToSchema)]
pub struct TechniqueChange {
    pub technique_id: String,
    pub name: String,
    /// `added`, `removed` or `changed`.
    pub change: String,
    pub from: Option<StatusResidual>,
    pub to: Option<StatusResidual>,
}

#[derive(ToSchema)]
pub struct FactChange {
    pub asset_id: String,
    pub attribute: String,
    pub from: Option<Value>,
    pub to: Option<Value>,
}

#[derive(ToSchema)]
pub struct LinkChange {
    pub from_asset_id: String,
    pub rel: String,
    pub to_asset_id: String,
    /// `added` or `removed`.
    pub change: String,
}

#[derive(ToSchema)]
pub struct ControlChange {
    pub mitigation_id: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(ToSchema)]
pub struct AssetChange {
    pub asset: AssetRef,
    pub deleted: bool,
    pub from: Option<AssessmentSummary>,
    pub to: Option<AssessmentSummary>,
    pub techniques: Vec<TechniqueChange>,
    pub facts: Vec<FactChange>,
    pub links: Vec<LinkChange>,
    pub controls: Vec<ControlChange>,
}

#[derive(ToSchema)]
pub struct Comparison {
    pub from: CompareEnd,
    pub to: CompareEnd,
    pub scoring_changed: bool,
    pub rules_changed: bool,
    pub assets: Page<AssetChange>,
}

#[derive(ToSchema)]
pub struct Framework {
    pub name: String,
    pub version: String,
    pub url: String,
}

#[derive(ToSchema)]
pub struct CoverageSummary {
    pub covered: i32,
    pub partial: i32,
    pub gap: i32,
    pub not_relevant: i32,
}

#[derive(ToSchema)]
pub struct CrosswalkSummary {
    pub id: String,
    pub version: String,
    pub title: String,
    pub framework: Framework,
    pub licence: String,
    pub signed: bool,
    pub fingerprint: String,
    pub items_count: i32,
    pub entries_count: i32,
    pub summary: CoverageSummary,
}

#[derive(ToSchema)]
pub struct CrosswalkSource {
    pub id: String,
    pub title: String,
    pub url: String,
}

#[derive(ToSchema)]
pub struct CrosswalkItem {
    pub id: String,
    pub title: String,
    pub group: Option<String>,
}

#[derive(ToSchema)]
pub struct EntrySource {
    /// `published` or `curator`.
    pub kind: String,
    #[schema(rename = "ref")]
    pub source_ref: String,
    pub locator: String,
}

#[derive(ToSchema)]
pub struct CrosswalkEntry {
    pub atlas: String,
    pub atlas_name: String,
    pub item: String,
    /// `equivalent`, `related` or `supports`.
    pub relation: String,
    /// `high`, `medium` or `low`.
    pub confidence: String,
    pub source: EntrySource,
    pub note: String,
}

#[derive(ToSchema)]
pub struct Unmapped {
    pub item: String,
    pub reason: String,
}

#[derive(ToSchema)]
pub struct Crosswalk {
    pub id: String,
    pub version: String,
    pub title: String,
    pub atlas_release: String,
    pub framework: Framework,
    pub licence: String,
    pub signed: bool,
    pub fingerprint: String,
    pub sources: Vec<CrosswalkSource>,
    pub items: Vec<CrosswalkItem>,
    pub entries: Vec<CrosswalkEntry>,
    pub unmapped: Vec<Unmapped>,
}

#[derive(ToSchema)]
pub struct CoverageItem {
    pub item_id: String,
    pub title: String,
    pub group: Option<String>,
    /// `covered`, `partial`, `gap` or `not_relevant`.
    pub status: String,
    pub exposures: i32,
    pub defended: i32,
    pub controls_relevant: i32,
    pub controls_in_place: i32,
    pub technique_ids: Vec<String>,
    pub mitigation_ids: Vec<String>,
}

/// `POST /imports` (phase 2b Part A).
#[derive(ToSchema)]
pub struct ImportUpload {
    /// Strict JSON, 1 byte to 1 MiB.
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
    /// `auto` (default), `mcp_config`, `tools_list` or `oauth_scopes`.
    pub kind: Option<String>,
    /// Agent (MCP config), mcp_server (tools list) or agent, tool or mcp_server (OAuth scopes).
    pub target_asset_id: Option<Uuid>,
    /// For a tools list without an mcp_server target.
    pub server_name: Option<String>,
    /// For an OAuth scope list: one of the catalogue's providers.
    pub provider: Option<String>,
}

/// An import run. The file itself is never stored.
#[derive(ToSchema)]
pub struct ImportRun {
    pub id: Uuid,
    /// `mcp_config`, `tools_list` or `oauth_scopes`.
    pub kind: String,
    /// Untrusted text, show as plain text.
    pub file_name: String,
    pub file_sha256: String,
    pub file_size: i32,
    pub target_asset_id: Option<Uuid>,
    /// `[{ code }]`, for example `catalogue_unsigned`, or `not_mapped` with `item`.
    pub notes: Vec<Value>,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_token_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub proposal_count: i64,
    pub open_count: i64,
}

/// One proposal. Payload asset references are `"target"` or `{ "seq": n }`.
#[derive(ToSchema)]
pub struct ImportProposal {
    pub id: Uuid,
    pub seq: i32,
    /// `create_asset`, `set_attribute` or `add_link`.
    pub op: String,
    /// `create_asset`: `{ type, name, description, annotations }`; `set_attribute`:
    /// `{ asset, name, value }`; `add_link`: `{ from, rel, to }`. Text is untrusted.
    pub payload: Value,
    pub parent_id: Option<Uuid>,
    /// The existing asset it matched, or the asset created on confirm.
    pub matched_asset_id: Option<Uuid>,
    /// `[{ code }]`: `not_mapped`, `secret_found` with `key`, `user_values_kept` with `values`,
    /// `several_matches`.
    pub notes: Vec<Value>,
    /// `new`, `confirmed` or `ignored`.
    pub status: String,
    pub decided_by_user_id: Option<Uuid>,
    pub decided_at: Option<DateTime<Utc>>,
    /// `set_attribute`: the asset's current value of the fact.
    pub current_value: Option<Value>,
}

/// A run (the fields of `ImportRun`) with its proposals in `seq` order.
#[derive(ToSchema)]
pub struct ImportDetail {
    pub id: Uuid,
    pub kind: String,
    pub file_name: String,
    pub file_sha256: String,
    pub file_size: i32,
    pub target_asset_id: Option<Uuid>,
    pub notes: Vec<Value>,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_token_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub proposal_count: i64,
    pub open_count: i64,
    pub proposals: Vec<ImportProposal>,
}

/// `POST /imports/{id}/decide` result.
#[derive(ToSchema)]
pub struct ImportDecided {
    pub proposals: Vec<ImportProposal>,
    /// Assets re-assessed because of the change.
    pub reassessed: Vec<Uuid>,
}

/// The document.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "AEGIS API",
        version = "1.0.0",
        description = "AEGIS API (phase 1 handoff C7, phase 2 handoff Part A)."
    ),
    paths(
        au::healthz,
        au::readyz,
        au::login,
        au::callback,
        au::tenants,
        au::select_tenant,
        au::logout,
        au::session,
        t::get_tenant,
        t::patch_tenant,
        t::list_members,
        t::patch_member,
        t::delete_member,
        t::list_invitations,
        t::create_invitation,
        t::revoke_invitation,
        t::list_tokens,
        t::create_token,
        t::revoke_token,
        t::list_all_tokens,
        t::admin_revoke_token,
        t::audit_log,
        c::vocabulary,
        c::rule_set,
        c::rules,
        c::releases,
        c::tactics,
        c::techniques,
        c::technique,
        c::mitigations,
        c::mitigation,
        c::case_studies,
        c::case_study,
        c::resolve,
        a::list_assets,
        a::create_asset,
        a::get_asset,
        a::patch_asset,
        a::delete_asset,
        a::patch_attributes,
        a::list_links,
        a::create_link,
        a::delete_link,
        a::run_assessment,
        a::list_assessments,
        a::profile,
        a::get_assessment,
        a::findings,
        a::snapshots,
        co::list_controls,
        co::get_control,
        co::progress,
        co::patch_control,
        co::list_evidence,
        co::add_link,
        co::upload_file,
        co::download,
        co::withdraw,
        co::purge,
        rk::list,
        rk::request,
        rk::approve,
        rk::reject,
        rk::revoke,
        rv::confirm,
        rv::asset_review,
        rv::org_review,
        rv::heatmap,
        rv::trends,
        rv::compare,
        rv::crosswalks,
        rv::crosswalk,
        rv::coverage,
        rp::organisation_pdf,
        rp::asset_pdf,
        rp::export_csv,
        rp::navigator,
        rp::audit_csv,
        im::create_import,
        im::list_imports,
        im::get_import,
        im::decide,
    ),
    components(schemas(crate::error::Problem, crate::error::FieldError))
)]
pub struct ApiDoc;
