//! Review, fact confirmation, heatmap, trends, comparison and crosswalks (handoff Part S, T, X).

use axum::extract::State;
use axum::response::Response;
use chrono::NaiveDate;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{Body, Id, Key, Q};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

/// `POST /assets/{id}/attributes/confirm`: either `names` or `all: true`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmReq {
    /// 1 to 100 attribute names, no duplicates.
    pub names: Option<Vec<String>>,
    /// Confirm every attribute of the asset.
    pub all: Option<bool>,
}

/// `GET /assets/{id}/review`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AssetReviewQ {
    /// 1 to 50, default 10.
    pub fixes_limit: Option<u32>,
}

/// `GET /review`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReviewQ {
    /// `go`, `conditional`, `no_go` or `not_assessed`.
    pub verdict: Option<String>,
    /// 1 to 50, default 10.
    pub fixes_limit: Option<u32>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `GET /heatmap`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct HeatmapQ {
    /// One asset instead of the organisation.
    pub asset_id: Option<Uuid>,
}

/// `GET /trends`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TrendsQ {
    /// Default 90 days ago.
    pub from: Option<NaiveDate>,
    /// Default today; at most 3 years after `from`.
    pub to: Option<NaiveDate>,
    /// `day`, `week` (default) or `month`.
    pub bucket: Option<String>,
}

/// `GET /compare`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CompareQ {
    /// Earlier date.
    pub from: NaiveDate,
    /// Later date.
    pub to: NaiveDate,
    /// One asset.
    pub asset_id: Option<Uuid>,
    /// Default `true`.
    pub changed_only: Option<bool>,
    /// Cursor.
    pub cursor: Option<String>,
    /// 1 to 50, default 20.
    pub limit: Option<u32>,
}

#[utoipa::path(post, path = "/api/v1/assets/{id}/attributes/confirm", tag = "assets",
    params(("id" = Uuid, Path)), request_body = ConfirmReq,
    responses((status = 200, body = s::Confirmed), (status = 404)))]
pub async fn confirm(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Body(_b): Body<ConfirmReq>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/assets/{id}/review", tag = "review",
    params(("id" = Uuid, Path), AssetReviewQ),
    responses((status = 200, body = s::AssetReview), (status = 404)))]
pub async fn asset_review(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Id(_id): Id,
    Q(_q): Q<AssetReviewQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/review", tag = "review", params(ReviewQ),
    responses((status = 200, body = s::OrgReview)))]
pub async fn org_review(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Q(_q): Q<ReviewQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/heatmap", tag = "review", params(HeatmapQ),
    responses((status = 200, body = s::Heatmap), (status = 404)))]
pub async fn heatmap(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Q(_q): Q<HeatmapQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/trends", tag = "review", params(TrendsQ),
    responses((status = 200, body = s::Items<s::TrendPoint>)))]
pub async fn trends(State(_st): State<AppState>, _ctx: Ctx, Q(_q): Q<TrendsQ>) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/compare", tag = "review", params(CompareQ),
    responses((status = 200, body = s::Comparison), (status = 404)))]
pub async fn compare(
    State(_st): State<AppState>,
    _ctx: Ctx,
    Q(_q): Q<CompareQ>,
) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/crosswalks", tag = "crosswalks",
    responses((status = 200, body = s::Items<s::CrosswalkSummary>)))]
pub async fn crosswalks(State(_st): State<AppState>, _ctx: Ctx) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/crosswalks/{id}", tag = "crosswalks",
    params(("id" = String, Path)), responses((status = 200, body = s::Crosswalk), (status = 404)))]
pub async fn crosswalk(State(_st): State<AppState>, _ctx: Ctx, Key(_id): Key) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}

#[utoipa::path(get, path = "/api/v1/crosswalks/{id}/coverage", tag = "crosswalks",
    params(("id" = String, Path)),
    responses((status = 200, body = s::Items<s::CoverageItem>), (status = 404)))]
pub async fn coverage(State(_st): State<AppState>, _ctx: Ctx, Key(_id): Key) -> ApiResult<Response> {
    Err(ApiError::not_implemented())
}
