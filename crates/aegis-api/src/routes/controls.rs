//! Controls and evidence (handoff Part K, E, A2).

use aegis_db::controls::{self, ControlFilter, ControlPatch, ControlStatus};
use aegis_db::evidence::SealedFile;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use chrono::NaiveDate;
use serde::{Deserialize, Deserializer};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::tenant::{created, no_content, ok};
use super::{Body, Check, Id, Q, attachment, page, page_out, tx};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;
use crate::{data, evidence};

fn double<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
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

const STATUSES: [&str; 5] = [
    "open",
    "in_progress",
    "implemented",
    "verified",
    "not_applicable",
];

/// `422` unless `s` is one of `allowed`.
pub(crate) fn one_of(field: &str, s: &str, allowed: &[&str]) -> ApiResult<()> {
    if allowed.contains(&s) {
        return Ok(());
    }
    Err(ApiError::field(
        field,
        "unknown",
        format!("{field} must be one of {}", allowed.join(", ")),
    ))
}

fn mitigation_id_ok(s: &str) -> bool {
    s.len() == 9 && s.starts_with("AML.M") && s[5..].bytes().all(|b| b.is_ascii_digit())
}

#[utoipa::path(get, path = "/api/v1/controls", tag = "controls", params(ControlsQ),
    responses((status = 200, body = s::Page<s::Control>)))]
pub async fn list_controls(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<ControlsQ>,
) -> ApiResult<Response> {
    if let Some(s) = &q.status {
        one_of("status", s, &STATUSES)?;
    }
    if q.mitigation_id
        .as_deref()
        .is_some_and(|m| !mitigation_id_ok(m))
    {
        return Err(ApiError::field(
            "mitigation_id",
            "format",
            "mitigation_id must look like AML.M0000",
        ));
    }
    let p = page(q.cursor.as_deref(), q.limit)?;
    let status = q.status.as_deref().map(data::status).transpose()?;
    let mut tx = tx(&st, &ctx).await?;
    let fix_order = match q.asset_id {
        Some(a) => data::fix_order(&mut tx, st.eng.engine.as_ref(), a)
            .await
            .or_else(|e| {
                if e.status == StatusCode::NOT_FOUND {
                    Ok(Vec::new())
                } else {
                    Err(e)
                }
            })?,
        None => Vec::new(),
    };
    let f = ControlFilter {
        asset_id: q.asset_id,
        status,
        owner_user_id: q.owner_user_id,
        mitigation_id: q.mitigation_id,
        overdue: q.overdue,
        relevant: q.relevant.unwrap_or(true),
        fix_order,
    };
    ok(page_out(controls::list_controls(&mut tx, &f, p).await?))
}

#[utoipa::path(get, path = "/api/v1/controls/{id}", tag = "controls", params(("id" = Uuid, Path)),
    responses((status = 200, body = s::Control), (status = 404)))]
pub async fn get_control(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    ok(controls::get_control(&mut tx, id).await?)
}

async fn change(
    st: &AppState,
    ctx: &Ctx,
    id: Uuid,
    progress: bool,
    c: ControlPatch,
) -> ApiResult<Response> {
    // K3 rule 3, before touching the database (aegis-db checks it again).
    if c.status == Some(ControlStatus::Verified) && ctx.caller.is_token() {
        return Err(ApiError::new(StatusCode::FORBIDDEN, "person_required"));
    }
    let mut tx = tx(st, ctx).await?;
    let out = controls::set_control_status(
        &mut tx,
        st.eng.engine.as_ref(),
        &ctx.actor(),
        id,
        data::route(progress),
        &c,
    )
    .await?;
    tx.commit().await?;
    ok(out)
}

#[utoipa::path(post, path = "/api/v1/controls/{id}/progress", tag = "controls",
    params(("id" = Uuid, Path)), request_body = ProgressReq,
    responses((status = 200, body = s::Control), (status = 404),
        (status = 409, description = "`invalid_transition` or `evidence_required`")))]
pub async fn progress(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<ProgressReq>,
) -> ApiResult<Response> {
    one_of("status", &b.status, &STATUSES[..3])?;
    let c = data::patch(Some(data::status(&b.status)?), None, None, None);
    change(&st, &ctx, id, true, c).await
}

#[utoipa::path(patch, path = "/api/v1/controls/{id}", tag = "controls", params(("id" = Uuid, Path)),
    request_body = ControlPatchReq,
    responses((status = 200, body = s::Control), (status = 404),
        (status = 403, description = "`person_required` (tokens cannot verify)"),
        (status = 409, description = "`invalid_transition`, `evidence_required` or `same_person`")))]
pub async fn patch_control(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<ControlPatchReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    if let Some(n) = &b.note {
        c.text("note", n, 0, 2000, true);
    }
    c.done()?;
    if let Some(s) = &b.status {
        one_of("status", s, &STATUSES)?;
    }
    if b.status.is_none() && b.note.is_none() && b.owner_user_id.is_none() && b.due_on.is_none() {
        return Err(ApiError::field("body", "empty", "nothing to change"));
    }
    let status = b.status.as_deref().map(data::status).transpose()?;
    let ch = data::patch(status, b.note, b.owner_user_id, b.due_on);
    change(&st, &ctx, id, false, ch).await
}

#[utoipa::path(get, path = "/api/v1/controls/{id}/evidence", tag = "controls",
    params(("id" = Uuid, Path), EvidenceQ),
    responses((status = 200, body = s::Page<s::Evidence>), (status = 404)))]
pub async fn list_evidence(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Q(q): Q<EvidenceQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    let withdrawn = q.include_withdrawn.unwrap_or(false);
    ok(page_out(
        aegis_db::evidence::list_evidence(&mut tx, id, withdrawn, p).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/controls/{id}/evidence/link", tag = "controls",
    params(("id" = Uuid, Path)), request_body = LinkReq,
    responses((status = 201, body = s::Evidence), (status = 404),
        (status = 409, description = "`quota_exceeded`")))]
pub async fn add_link(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<LinkReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.text("title", &b.title, 1, 200, false);
    c.done()?;
    if !evidence::link_ok(&b.url) {
        return Err(ApiError::field(
            "url",
            "format",
            "url must be https://, at most 2,048 characters, without user name or password",
        ));
    }
    let mut tx = tx(&st, &ctx).await?;
    let out = aegis_db::evidence::add_link(&mut tx, &ctx.actor(), id, &b.title, &b.url).await?;
    tx.commit().await?;
    created(out)
}

#[utoipa::path(post, path = "/api/v1/controls/{id}/evidence/file", tag = "controls",
    params(("id" = Uuid, Path)),
    request_body(content = s::EvidenceUpload, content_type = "multipart/form-data"),
    responses((status = 201, body = s::Evidence), (status = 404),
        (status = 409, description = "`quota_exceeded`")))]
pub async fn upload_file(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    req: Request,
) -> ApiResult<Response> {
    let up = evidence::parse_upload(req).await?;
    let sha256 = {
        use sha2::Digest;
        <[u8; 32]>::from(sha2::Sha256::digest(&up.bytes))
    };
    let size_bytes = i32::try_from(up.bytes.len()).map_err(|e| ApiError::internal(&e))?;
    // The ID is chosen first so it is bound into the associated data (E3).
    let evidence_id = aegis_db::evidence::new_evidence_id();
    let sealed = st.keys.seal(ctx.caller.tenant.0, evidence_id, &up.bytes)?;
    drop(up.bytes);
    let f = SealedFile {
        evidence_id,
        title: up.title,
        file_name: up.file_name,
        content_type: up.content_type.to_owned(),
        size_bytes,
        sha256,
        key_id: sealed.key_id,
        nonce: sealed.nonce,
        ciphertext: sealed.ciphertext,
    };
    let mut tx = tx(&st, &ctx).await?;
    let out = data::add_file(&mut tx, &ctx.actor(), id, f).await?;
    tx.commit().await?;
    created(out)
}

#[utoipa::path(get, path = "/api/v1/evidence/{id}/content", tag = "controls",
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "The file, as an attachment",
        content_type = "application/octet-stream"), (status = 404)))]
pub async fn download(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let (ev, sealed) = {
        let mut tx = tx(&st, &ctx).await?;
        data::evidence_blob(&mut tx, id).await?
    };
    let Some(bytes) = st.keys.open(ctx.caller.tenant.0, id, &sealed) else {
        tracing::error!(evidence_id = %id, "evidence decryption failed");
        return Err(ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "internal"));
    };
    let ct = ev.content_type.clone().unwrap_or_default();
    let name = ev.file_name.clone().unwrap_or_default();
    let resp = attachment(&ct, &name, bytes)?;
    // Audited in its own short transaction once the body is ready (E4).
    let mut tx = tx(&st, &ctx).await?;
    aegis_db::evidence::record_download(&mut tx, &ctx.actor(), &ev).await?;
    tx.commit().await?;
    Ok(resp)
}

#[utoipa::path(post, path = "/api/v1/evidence/{id}/withdraw", tag = "controls",
    params(("id" = Uuid, Path)), request_body = WithdrawReq,
    responses((status = 200, body = s::Evidence), (status = 404),
        (status = 409, description = "`already_withdrawn` or `evidence_required`")))]
pub async fn withdraw(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<WithdrawReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.text("reason", &b.reason, 10, 500, true);
    c.done()?;
    let mut tx = tx(&st, &ctx).await?;
    let out = aegis_db::evidence::withdraw(&mut tx, &ctx.actor(), id, &b.reason).await?;
    tx.commit().await?;
    ok(out)
}

#[utoipa::path(delete, path = "/api/v1/evidence/{id}/content", tag = "controls",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404), (status = 409, description = "`not_withdrawn`")))]
pub async fn purge(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    // E1: purge needs a session (tokens never hold `tenant:configure` anyway).
    if ctx.caller.is_token() {
        return Err(ApiError::forbidden());
    }
    let mut tx = tx(&st, &ctx).await?;
    aegis_db::evidence::purge(&mut tx, &ctx.actor(), id).await?;
    tx.commit().await?;
    no_content()
}
