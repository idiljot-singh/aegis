//! Stand-ins for the operations builder B (`aegis-db`, handoff Part K, E, R, S2, T, M5) and
//! builder A (`aegis-engine` review and crosswalk modules, S1, X7) add in parallel branches.
//!
//! Every handler does its own validation, crypto and rendering, then calls exactly one function
//! here for the database or engine part. Each returns `501 not_implemented` until the other
//! branch merges. ponytail: on merge, replace each body with the real call and map its row type
//! to the JSON named in the doc comment (handoff A1); the handlers do not change.
//!
//! The audit writes are here too: `AuditAction` gains the phase 2 actions with builder B, and an
//! export or download must never succeed unaudited, so these stay 501 rather than no-ops.
// dead_code: the stand-ins ignore their inputs until the real calls replace them.
#![allow(clippy::too_many_arguments, missing_docs, dead_code)]

use aegis_db::audit::Target;
use aegis_db::{Actor, Page, PageReq, TenantTx};
use chrono::NaiveDate;
use serde_json::Value;
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};
use crate::evidence::Sealed;
use crate::report::{LayerEntry, Report};

fn waiting<T>() -> ApiResult<T> {
    Err(ApiError::not_implemented())
}

// ---- Audit (M5: new `AuditAction` values) ----

/// Write one audit entry in `tx` with a phase 2 action (`report.export`, `audit.export`,
/// `evidence.download`).
pub async fn audit(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _action: &'static str,
    _target: Option<Target>,
    _details: Value,
) -> ApiResult<()> {
    waiting()
}

// ---- Controls (K2 to K6) ----

/// `GET /controls` filters, validated.
#[derive(Debug, Default)]
pub struct ControlFilter {
    pub asset_id: Option<Uuid>,
    pub status: Option<String>,
    pub owner_user_id: Option<Uuid>,
    pub mitigation_id: Option<String>,
    pub overdue: bool,
    pub relevant: bool,
}

/// `Page<Control>` (A1), ordered as A2 says.
pub async fn list_controls(
    _tx: &mut TenantTx<'_>,
    _f: &ControlFilter,
    _p: PageReq,
) -> ApiResult<Page<Value>> {
    waiting()
}

/// `Control` with `techniques`; `404` unknown.
pub async fn get_control(_tx: &mut TenantTx<'_>, _id: Uuid) -> ApiResult<Value> {
    waiting()
}

/// Which route a transition came through (K2: "implement" or "write").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    Progress,
    Patch,
}

/// A validated change.
#[derive(Debug, Default)]
pub struct ControlChange {
    pub status: Option<String>,
    pub note: Option<String>,
    pub owner_user_id: Option<Option<Uuid>>,
    pub due_on: Option<Option<NaiveDate>>,
}

/// `set_control_status` and field updates (K3 rules 1 to 7, audit `control.update`, the
/// `control_change` assessment). `person` is false for tokens (rule 3). Returns `Control`.
pub async fn update_control(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _person: bool,
    _id: Uuid,
    _via: Via,
    _c: &ControlChange,
) -> ApiResult<Value> {
    waiting()
}

// ---- Evidence (E1 to E5) ----

/// `Page<Evidence>` oldest first; `404` unknown control.
pub async fn list_evidence(
    _tx: &mut TenantTx<'_>,
    _control: Uuid,
    _include_withdrawn: bool,
    _p: PageReq,
) -> ApiResult<Page<Value>> {
    waiting()
}

/// Insert link evidence (quota 20 per control, audit `evidence.upload`). Returns `Evidence`.
pub async fn add_link(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _control: Uuid,
    _title: &str,
    _url: &str,
) -> ApiResult<Value> {
    waiting()
}

/// Metadata of a file upload.
#[derive(Debug)]
pub struct NewFile<'a> {
    pub id: Uuid,
    pub title: &'a str,
    pub file_name: &'a str,
    pub content_type: &'a str,
    pub size_bytes: i32,
    pub sha256: [u8; 32],
}

/// Insert file evidence and its blob (both quotas under `FOR UPDATE` on the tenant row, audit
/// `evidence.upload` with the file name truncated to 200). Returns `Evidence`.
pub async fn add_file(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _control: Uuid,
    _f: &NewFile<'_>,
    _blob: &Sealed,
) -> ApiResult<Value> {
    waiting()
}

/// A stored file for download.
#[derive(Debug)]
pub struct Blob {
    pub control_id: Uuid,
    pub file_name: String,
    pub content_type: String,
    pub sealed: Sealed,
}

/// The file of evidence `id`; `404` for a link, a purged file or an unknown ID.
pub async fn evidence_blob(_tx: &mut TenantTx<'_>, _id: Uuid) -> ApiResult<Blob> {
    waiting()
}

/// Withdraw (`409 already_withdrawn`, K3 rule 7). Returns `Evidence`.
pub async fn withdraw(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _id: Uuid,
    _reason: &str,
) -> ApiResult<Value> {
    waiting()
}

/// Purge a withdrawn file's blob (`409 not_withdrawn`), audit `evidence.purge`.
pub async fn purge(_tx: &mut TenantTx<'_>, _actor: &Actor, _id: Uuid) -> ApiResult<()> {
    waiting()
}

// ---- Risk acceptance (R) ----

#[derive(Debug, Default)]
pub struct RiskFilter {
    pub status: Option<String>,
    pub asset_id: Option<Uuid>,
    pub technique_id: Option<String>,
    pub expiring_within_days: Option<u32>,
}

/// `Page<RiskAcceptance>`.
pub async fn list_acceptances(
    _tx: &mut TenantTx<'_>,
    _f: &RiskFilter,
    _p: PageReq,
) -> ApiResult<Page<Value>> {
    waiting()
}

/// R2 rules 1 to 3, audit `risk.request`. Returns `RiskAcceptance`.
pub async fn request_acceptance(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _asset: Uuid,
    _technique: &str,
    _reason: &str,
    _expires_on: NaiveDate,
) -> ApiResult<Value> {
    waiting()
}

#[derive(Debug)]
pub enum Decide<'a> {
    Approve(Option<&'a str>),
    Reject(&'a str),
    Revoke(&'a str),
}

/// R2 rules 4 to 6; `may_approve` is the caller's `risk:approve` (revoke of an approved
/// acceptance, and of another person's request). Returns `RiskAcceptance`.
pub async fn decide_acceptance(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _id: Uuid,
    _d: Decide<'_>,
    _may_approve: bool,
) -> ApiResult<Value> {
    waiting()
}

// ---- Review (S2 loaders, S1 engine functions) ----

/// `confirm_facts`; `None` means all. Returns the number confirmed.
pub async fn confirm_facts(
    _tx: &mut TenantTx<'_>,
    _actor: &Actor,
    _asset: Uuid,
    _names: Option<&[String]>,
) -> ApiResult<u32> {
    waiting()
}

/// One asset's review inputs (S2 `review_inputs`), already in `aegis_engine::review` types.
#[derive(Debug, Default)]
pub struct ReviewInputs {
    /// `AssetRef` JSON.
    pub asset: Value,
    /// Latest assessment, when there is one.
    pub assessment_id: Option<Uuid>,
    pub assessed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// `score`, `rating`, `potential`, `potential_rating` of the latest assessment.
    pub score: Option<(u32, String, u32, String)>,
    /// The stored `Assessment` output (for `clearing_facts`).
    pub output: Option<Value>,
    pub rows: Vec<aegis_engine::review::TechniqueRow>,
    pub ctx: aegis_engine::review::DecisionContext,
    pub controls: std::collections::BTreeMap<String, aegis_engine::review::ControlStatus>,
    /// `FactAge[]` (S2 `fact_ages`).
    pub facts: Vec<Value>,
}

/// `review_inputs` for one asset (`Some`, `404` unknown or deleted) or every live asset
/// (`None`), keyed by asset ID.
pub async fn review_inputs(
    _tx: &mut TenantTx<'_>,
    _asset: Option<Uuid>,
) -> ApiResult<std::collections::BTreeMap<Uuid, ReviewInputs>> {
    waiting()
}

// ---- Heatmap, trends, comparison (T) ----

/// Per technique ID, the scope's fields of `HeatmapCell` (T1) from `assessment_techniques`;
/// `404` unknown asset. Returns `(asset_ref, cells)`.
pub async fn heatmap_cells(
    _tx: &mut TenantTx<'_>,
    _asset: Option<Uuid>,
) -> ApiResult<(Option<Value>, std::collections::BTreeMap<String, Value>)> {
    waiting()
}

/// Every snapshot created in `[from, to]` (UTC dates), oldest first, as `Snapshot` plus the M3
/// columns.
pub async fn snapshots_between(
    _tx: &mut TenantTx<'_>,
    _from: NaiveDate,
    _to: NaiveDate,
) -> ApiResult<Vec<Value>> {
    waiting()
}

/// `Comparison` (T3).
pub async fn compare(
    _tx: &mut TenantTx<'_>,
    _from: NaiveDate,
    _to: NaiveDate,
    _asset: Option<Uuid>,
    _changed_only: bool,
    _p: PageReq,
) -> ApiResult<Value> {
    waiting()
}

// ---- Crosswalks (X6, X7) ----

/// What X6 counts over, from live assets' latest assessments and their controls.
#[derive(Debug, Default)]
pub struct CoverageInputs {
    /// `(technique_id, f)` for every (live asset, technique) with status `applies`.
    pub exposures: Vec<(String, u32)>,
    /// `(mitigation_id, in_place)` for every relevant control; `in_place` when its K4 engine
    /// state is `implemented` or `verified`.
    pub controls: Vec<(String, bool)>,
}

/// X6 inputs.
pub async fn coverage_inputs(_tx: &mut TenantTx<'_>) -> ApiResult<CoverageInputs> {
    waiting()
}

// ---- Reports (P1) ----

/// The report (P1 sections 1 to 9 and appendix) for the organisation or one asset (`404`).
pub async fn report(_tx: &mut TenantTx<'_>, _asset: Option<Uuid>, _by: &str) -> ApiResult<Report> {
    waiting()
}

/// Rows of a CSV export (P2 column order); `kind` is already checked.
pub async fn export_rows(_tx: &mut TenantTx<'_>, _kind: &str) -> ApiResult<Vec<Vec<String>>> {
    waiting()
}

/// Navigator entries (P4); `404` unknown asset.
pub async fn navigator_entries(
    _tx: &mut TenantTx<'_>,
    _asset: Option<Uuid>,
) -> ApiResult<Vec<LayerEntry>> {
    waiting()
}
