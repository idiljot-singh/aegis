//! Controls and evidence (handoff Part K, E, A2).

use axum::extract::{Request, State};
use axum::response::Response;
use chrono::NaiveDate;
use serde::{Deserialize, Deserializer};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{Body, Id, Q};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

fn double<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// `GET /controls` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ControlsQ {
    /// Asset; the list is then in that asset's fix-first order.
    pub asset_id: Option<Uuid>,
    /// `open`, `in_progress`, `implemented`, `verified` or `not_applicable`.
    pub status: Option<String>,
    /// Owner.
    pub owner_user_id: Option<Uuid>,
    /// ATLAS mitigation ID.
    pub mitigation_id: Option<String>,
    /// Due date passed and status `open` or `in_progress`.
    pub overdue: Option<bool>,
    /// Default `true`; `false` lists controls no longer needed.
    pub relevant: Option<bool>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `GET /controls/{id}/evidence`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct EvidenceQ {
    /// Include withdrawn items (default `false`).
    pub include_withdrawn: Option<bool>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `POST /controls/{id}/progress`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProgressReq {
    /// `open`, `in_progress` or `implemented`.
    pub status: String,
}

/// `PATCH /controls/{id}`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ControlPatchReq {
    /// New status (K2).
    pub status: Option<String>,
    /// Up to 2,000 characters; 20 or more when the transition needs a reason.
    pub note: Option<String>,
    /// `null` clears the owner.
    #[serde(default, deserialize_with = "double")]
    #[schema(value_type = Option<Uuid>)]
    pub owner_user_id: Option<Option<Uuid>>,
    /// `null` clears the due date.
    #[serde(default, deserialize_with = "double")]
    #[schema(value_type = Option<NaiveDate>)]
    pub due_on: Option<Option<NaiveDate>>,
}

/// `POST /controls/{id}/evidence/link`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkReq {
    /// 1 to 200 characters.
    pub title: String,
    /// `https://` only, at most 2,048 characters, no user-info part.
    pub url: String,
}

/// `POST /evidence/{id}/withdraw`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct WithdrawReq {
    /// 10 to 500 characters.
    pub reason: String,
}

#[utoipa::path(get, path = "/api/v1/controls", tag = "controls", params(ControlsQ),
    responses((status = 200, body = s::Page<s::Control>)))]
pub async fn list_controls(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Q(_q): Q<ControlsQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/controls/{id}", tag = "controls", params(("id" = Uuid, Path)),
    responses((status = 200, body = s::Control), (status = 404)))]
pub async fn get_control(State(_st): State<AppState>, _ctx: Ctx, Id(_id): Id) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/controls/{id}/progress", tag = "controls",
    params(("id" = Uuid, Path)), request_body = ProgressReq,
    responses((status = 200, body = s::Control), (status = 404),
        (status = 409, description = "`invalid_transition` or `evidence_required`")))]
pub async fn progress(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<ProgressReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(patch, path = "/api/v1/controls/{id}", tag = "controls", params(("id" = Uuid, Path)),
    request_body = ControlPatchReq,
    responses((status = 200, body = s::Control), (status = 404),
        (status = 403, description = "`person_required` (tokens cannot verify)"),
        (status = 409, description = "`invalid_transition`, `evidence_required` or `same_person`")))]
pub async fn patch_control(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<ControlPatchReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/controls/{id}/evidence", tag = "controls",
    params(("id" = Uuid, Path), EvidenceQ),
    responses((status = 200, body = s::Page<s::Evidence>), (status = 404)))]
pub async fn list_evidence(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Q(_q): Q<EvidenceQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/controls/{id}/evidence/link", tag = "controls",
    params(("id" = Uuid, Path)), request_body = LinkReq,
    responses((status = 201, body = s::Evidence), (status = 404),
        (status = 409, description = "`quota_exceeded`")))]
pub async fn add_link(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<LinkReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/controls/{id}/evidence/file", tag = "controls",
    params(("id" = Uuid, Path)),
    request_body(content = s::EvidenceUpload, content_type = "multipart/form-data"),
    responses((status = 201, body = s::Evidence), (status = 404),
        (status = 409, description = "`quota_exceeded`")))]
pub async fn upload_file(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    _req: Request,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/evidence/{id}/content", tag = "controls",
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "The file, as an attachment",
        content_type = "application/octet-stream"), (status = 404)))]
pub async fn download(State(_st): State<AppState>, _ctx: Ctx, Id(_id): Id) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(post, path = "/api/v1/evidence/{id}/withdraw", tag = "controls",
    params(("id" = Uuid, Path)), request_body = WithdrawReq,
    responses((status = 200, body = s::Evidence), (status = 404),
        (status = 409, description = "`already_withdrawn` or `evidence_required`")))]
pub async fn withdraw(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<WithdrawReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(delete, path = "/api/v1/evidence/{id}/content", tag = "controls",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404), (status = 409, description = "`not_withdrawn`")))]
pub async fn purge(State(_st): State<AppState>, _ctx: Ctx, Id(_id): Id) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}
