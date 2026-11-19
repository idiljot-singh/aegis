//! Risk acceptance (handoff Part R, A2).

use axum::extract::State;
use axum::response::Response;
use chrono::NaiveDate;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{Body, Id, Q};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

/// `GET /risk-acceptances` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct RiskQ {
    /// Effective status: `requested`, `active`, `expired`, `rejected` or `revoked`.
    pub status: Option<String>,
    /// Asset.
    pub asset_id: Option<Uuid>,
    /// Technique.
    pub technique_id: Option<String>,
    /// 1 to 90: active acceptances ending within this many days, ordered by `expires_on`.
    pub expiring_within_days: Option<u32>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `POST /risk-acceptances`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewAcceptanceReq {
    /// A live asset.
    pub asset_id: Uuid,
    /// A technique in the asset's latest profile.
    pub technique_id: String,
    /// 20 to 2,000 characters.
    pub reason: String,
    /// Tomorrow to today + 365 (UTC).
    pub expires_on: NaiveDate,
}

/// `POST /risk-acceptances/{id}/approve`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ApproveReq {
    /// Optional, 10 to 2,000 characters.
    pub note: Option<String>,
}

/// `POST /risk-acceptances/{id}/reject` and `/revoke`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteReq {
    /// 10 to 2,000 characters.
    pub note: String,
}

#[utoipa::path(get, path = "/api/v1/risk-acceptances", tag = "risk", params(RiskQ),
    responses((status = 200, body = s::Page<s::RiskAcceptance>)))]
pub async fn list(State(_st): State<AppState>, _ctx: Ctx, Q(_q): Q<RiskQ>) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances", tag = "risk",
    request_body = NewAcceptanceReq,
    responses((status = 201, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`already_active`"),
        (status = 422, description = "`not_in_profile` or `validation_failed`")))]
pub async fn request(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Body(_b): Body<NewAcceptanceReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances/{id}/approve", tag = "risk",
    params(("id" = Uuid, Path)), request_body = ApproveReq,
    responses((status = 200, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`not_open` or `self_approval`")))]
pub async fn approve(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<ApproveReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances/{id}/reject", tag = "risk",
    params(("id" = Uuid, Path)), request_body = NoteReq,
    responses((status = 200, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`not_open`")))]
pub async fn reject(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<NoteReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances/{id}/revoke", tag = "risk",
    params(("id" = Uuid, Path)), request_body = NoteReq,
    responses((status = 200, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`not_open`")))]
pub async fn revoke(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<NoteReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}
