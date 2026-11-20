//! Reports and exports (handoff Part P, ADR 0029). Every export is built fresh in one
//! transaction and audited in that same transaction before the response is sent.

use aegis_db::audit::{self, AuditAction, AuditFilter, Outcome, Target};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};
use utoipa::IntoParams;
use uuid::Uuid;

use super::tenant::AuditQ;
use super::{Check, Key, Q, attachment, sha256_hex, tx};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::report::{self, build, pdf};

/// `GET /exports/navigator-layer.json`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NavigatorQ {
    /// One asset instead of the organisation.
    pub asset_id: Option<Uuid>,
}

/// CSV exports and their columns (P2), in order.
pub const CSV_KINDS: &[(&str, &[&str])] = &[
    (
        "assets",
        &[
            "asset_id",
            "name",
            "type",
            "verdict",
            "score",
            "rating",
            "potential",
            "potential_rating",
            "blockers",
            "stale_facts",
            "assessed_at",
        ],
    ),
    (
        "findings",
        &[
            "asset_id",
            "asset_name",
            "technique_id",
            "technique_name",
            "status",
            "severity",
            "residual",
            "rule_id",
            "rule_title",
            "rationale",
        ],
    ),
    (
        "controls",
        &[
            "control_id",
            "asset_id",
            "asset_name",
            "mitigation_id",
            "mitigation_name",
            "status",
            "engine_state",
            "relevant",
            "owner_email",
            "due_on",
            "implemented_at",
            "verified_at",
            "verified_by_email",
            "evidence_count",
        ],
    ),
    (
        "risk_acceptances",
        &[
            "id",
            "asset_id",
            "asset_name",
            "technique_id",
            "status",
            "reason",
            "expires_on",
            "requested_by_email",
            "requested_at",
            "decided_by_email",
            "decided_at",
        ],
    ),
    (
        "framework_coverage",
        &[
            "crosswalk_id",
            "crosswalk_version",
            "item_id",
            "item_title",
            "status",
            "exposures",
            "defended",
            "controls_relevant",
            "controls_in_place",
        ],
    ),
];

/// The audit log CSV columns: the `AuditEntry` fields in order.
const AUDIT_COLUMNS: &[&str] = &[
    "id",
    "occurred_at",
    "actor_type",
    "actor_id",
    "token_id",
    "action",
    "target_type",
    "target_id",
    "outcome",
    "request_id",
    "ip",
    "user_agent",
    "details",
];

/// Most rows in one audit log export.
const MAX_AUDIT_ROWS: usize = 100_000;

/// Audit the export in `tx`, commit, and answer with the file.
#[allow(clippy::too_many_arguments)]
async fn finish(
    mut tx: aegis_db::TenantTx<'_>,
    ctx: &Ctx,
    action: AuditAction,
    kind: &str,
    format: &str,
    content_type: &str,
    file_name: &str,
    bytes: Vec<u8>,
) -> ApiResult<Response> {
    audit::record(
        &mut tx,
        &ctx.actor(),
        action,
        Some(Target::new("report", kind)),
        Outcome::Success,
        json!({ "kind": kind, "format": format, "bytes": bytes.len(), "sha256": sha256_hex(&bytes) }),
    )
    .await?;
    tx.commit().await?;
    attachment(content_type, file_name, bytes)
}

async fn pdf_report(st: &AppState, ctx: &Ctx, asset: Option<Uuid>) -> ApiResult<Response> {
    let mut tx = tx(st, ctx).await?;
    let r = build::report(st, &mut tx, asset, ctx.caller.user.0).await?;
    let bytes = pdf::render(&r);
    let (kind, name) = match asset {
        None => (
            "organisation".to_owned(),
            "aegis-organisation-report.pdf".to_owned(),
        ),
        Some(id) => ("asset".to_owned(), format!("aegis-asset-{id}.pdf")),
    };
    finish(
        tx,
        ctx,
        AuditAction::ReportExport,
        &kind,
        "pdf",
        "application/pdf",
        &name,
        bytes,
    )
    .await
}

#[utoipa::path(get, path = "/api/v1/reports/organisation.pdf", tag = "reports",
    responses((status = 200, description = "PDF report", content_type = "application/pdf")))]
pub async fn organisation_pdf(State(st): State<AppState>, ctx: Ctx) -> ApiResult<Response> {
    pdf_report(&st, &ctx, None).await
}

#[utoipa::path(get, path = "/api/v1/reports/assets/{id}.pdf", tag = "reports",
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "PDF report", content_type = "application/pdf"),
        (status = 404)))]
pub async fn asset_pdf(
    State(st): State<AppState>,
    ctx: Ctx,
    Key(file): Key,
) -> ApiResult<Response> {
    let id = file
        .strip_suffix(".pdf")
        .and_then(|s| s.parse::<Uuid>().ok())
        .ok_or_else(ApiError::not_found)?;
    pdf_report(&st, &ctx, Some(id)).await
}

#[utoipa::path(get, path = "/api/v1/exports/{kind}.csv", tag = "reports",
    params(("kind" = String, Path,
        description = "`assets`, `findings`, `controls`, `risk_acceptances` or `framework_coverage`")),
    responses((status = 200, description = "CSV, UTF-8 with BOM", content_type = "text/csv"),
        (status = 404)))]
pub async fn export_csv(
    State(st): State<AppState>,
    ctx: Ctx,
    Key(file): Key,
) -> ApiResult<Response> {
    let kind = file.strip_suffix(".csv").ok_or_else(ApiError::not_found)?;
    let Some((kind, cols)) = CSV_KINDS.iter().find(|(k, _)| *k == kind) else {
        return Err(ApiError::not_found());
    };
    let mut tx = tx(&st, &ctx).await?;
    let rows = build::export_rows(&st, &mut tx, kind).await?;
    let bytes = report::csv(cols, &rows);
    let name = format!("aegis-{kind}.csv");
    finish(
        tx,
        &ctx,
        AuditAction::ReportExport,
        kind,
        "csv",
        "text/csv; charset=utf-8",
        &name,
        bytes,
    )
    .await
}

#[utoipa::path(get, path = "/api/v1/exports/navigator-layer.json", tag = "reports",
    params(NavigatorQ),
    responses((status = 200, description = "ATLAS Navigator layer", content_type = "application/json"),
        (status = 404)))]
pub async fn navigator(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<NavigatorQ>,
) -> ApiResult<Response> {
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(e))?;
    let rs = st.eng.engine.rule_set();
    let mut tx = tx(&st, &ctx).await?;
    let entries = build::navigator_entries(&st, &mut tx, q.asset_id).await?;
    let layer = report::navigator_layer(
        &match q.asset_id {
            None => "AEGIS organisation exposure".to_owned(),
            Some(id) => format!("AEGIS asset {id}"),
        },
        &entries,
        &[
            ("aegis_atlas_release", atlas.release().to_owned()),
            ("rule_set", format!("{} {}", rs.id, rs.version)),
            ("rule_set_fingerprint", aegis_db::hex(&rs.bundle_sha256)),
            ("generated_at", Utc::now().to_rfc3339()),
        ],
    );
    let bytes = serde_json::to_vec_pretty(&layer).map_err(|e| ApiError::internal(&e))?;
    let kind = if q.asset_id.is_some() {
        "navigator_asset"
    } else {
        "navigator"
    };
    finish(
        tx,
        &ctx,
        AuditAction::ReportExport,
        kind,
        "json",
        "application/json",
        "aegis-navigator-layer.json",
        bytes,
    )
    .await
}

fn audit_cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[utoipa::path(get, path = "/api/v1/audit-log/export.csv", tag = "audit", params(AuditQ),
    responses((status = 200, description = "CSV, UTF-8 with BOM", content_type = "text/csv"),
        (status = 422, description = "`too_many_rows`")))]
pub async fn audit_csv(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<AuditQ>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    for (f, v) in [
        ("action", &q.action),
        ("target_type", &q.target_type),
        ("target_id", &q.target_id),
        ("outcome", &q.outcome),
    ] {
        if let Some(v) = v {
            c.text(f, v, 1, 200, false);
        }
    }
    c.done()?;
    let f = AuditFilter {
        action: q.action,
        actor_id: q.actor_id,
        target_type: q.target_type,
        target_id: q.target_id,
        outcome: q.outcome,
        from: q.from,
        to: q.to,
    };
    let mut tx = tx(&st, &ctx).await?;
    let mut rows = Vec::new();
    let mut after = None;
    // ponytail: pages of 200 through the phase 1 list; a single streaming query in aegis-db if
    // exports near the 100,000-row cap get slow.
    loop {
        let p = audit::list(&mut tx, &f, aegis_db::PageReq { limit: 200, after }).await?;
        for e in &p.items {
            let v = serde_json::to_value(e).map_err(|e| ApiError::internal(&e))?;
            rows.push(AUDIT_COLUMNS.iter().map(|k| audit_cell(&v[*k])).collect());
        }
        if rows.len() > MAX_AUDIT_ROWS {
            return Err(
                ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "too_many_rows").detail(format!(
                    "more than {MAX_AUDIT_ROWS} rows match; narrow the filters"
                )),
            );
        }
        match p.next {
            Some(n) => after = Some(n),
            None => break,
        }
    }
    let bytes = report::csv(AUDIT_COLUMNS, &rows);
    finish(
        tx,
        &ctx,
        AuditAction::AuditExport,
        "audit_log",
        "csv",
        "text/csv; charset=utf-8",
        "aegis-audit-log.csv",
        bytes,
    )
    .await
}
