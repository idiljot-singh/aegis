//! Reports and exports (handoff Part P, ADR 0029).

use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::tenant::AuditQ;
use super::{Id, Key, Q};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};

/// `GET /exports/navigator-layer.json`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NavigatorQ {
    /// One asset instead of the organisation.
    pub asset_id: Option<Uuid>,
}

#[utoipa::path(get, path = "/api/v1/reports/organisation.pdf", tag = "reports",
    responses((status = 200, description = "PDF report", content_type = "application/pdf")))]
pub async fn organisation_pdf(State(_st): State<AppState>, _ctx: Ctx) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/reports/assets/{id}.pdf", tag = "reports",
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "PDF report", content_type = "application/pdf"),
        (status = 404)))]
pub async fn asset_pdf(State(_st): State<AppState>, _ctx: Ctx, Id(_id): Id) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/exports/{kind}.csv", tag = "reports",
    params(("kind" = String, Path,
        description = "`assets`, `findings`, `controls`, `risk_acceptances` or `framework_coverage`")),
    responses((status = 200, description = "CSV, UTF-8 with BOM", content_type = "text/csv"),
        (status = 404)))]
pub async fn export_csv(State(_st): State<AppState>, _ctx: Ctx, Key(_kind): Key) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/exports/navigator-layer.json", tag = "reports",
    params(NavigatorQ),
    responses((status = 200, description = "ATLAS Navigator layer", content_type = "application/json"),
        (status = 404)))]
pub async fn navigator(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Q(_q): Q<NavigatorQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/audit-log/export.csv", tag = "audit", params(AuditQ),
    responses((status = 200, description = "CSV, UTF-8 with BOM", content_type = "text/csv"),
        (status = 422, description = "`too_many_rows`")))]
pub async fn audit_csv(State(_st): State<AppState>, _ctx: Ctx, Q(_q): Q<AuditQ>) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}
