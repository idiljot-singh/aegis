//! OpenAPI document (ADR 0010). Response types below describe the JSON the handlers send (the
//! handlers serialise `aegis-db` types, which do not derive `ToSchema`). Engine output types (A8)
//! and the vocabulary are free-form objects here: they belong to `aegis-engine` and are passed
//! through as stored.
#![allow(dead_code, missing_docs)]

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use utoipa::{OpenApi, ToSchema};
use uuid::Uuid;

use crate::routes::{assets as a, auth_routes as au, catalog as c, tenant as t};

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
    pub score: Value,
    /// `TechniqueResult[]` (engine, A8).
    pub techniques: Vec<Value>,
    /// `Question[]` (engine, A8).
    pub questions: Vec<Value>,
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
    pub references: Vec<Value>,
    pub missing_attributes: Vec<String>,
    /// `Evidence[]` (engine, A8).
    pub evidence: Vec<Value>,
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
    pub references: Vec<Value>,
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

/// The document.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "AEGIS API",
        version = "1.0.0",
        description = "AEGIS phase 1 API (handoff C7)."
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
    ),
    components(schemas(crate::error::Problem, crate::error::FieldError))
)]
pub struct ApiDoc;
