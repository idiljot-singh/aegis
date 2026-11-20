//! Tenant, members, invitations, API tokens and the audit log (handoff C7).

use aegis_db::audit::{self, AuditFilter};
use aegis_db::authz::{Role, Scope};
use aegis_db::tenancy::{self, InvitationStatus};
use aegis_db::tokens::{self, NewToken};
use aegis_db::{TokenId, UserId};
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{Body, Check, Id, Q, page, page_out, tx};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

/// `200` JSON.
pub fn ok(v: impl serde::Serialize) -> ApiResult<Response> {
    Ok(Json(v).into_response())
}
/// `201` JSON.
pub fn created(v: impl serde::Serialize) -> ApiResult<Response> {
    Ok((StatusCode::CREATED, Json(v)).into_response())
}
/// `204`.
pub fn no_content() -> ApiResult<Response> {
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// `cursor` and `limit`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQ {
    /// Opaque cursor from `next_cursor`.
    pub cursor: Option<String>,
    /// 1 to 200, default 50.
    pub limit: Option<u32>,
}

/// `PATCH /tenant`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TenantPatch {
    /// 1 to 200 characters.
    pub name: Option<String>,
    /// 30 to 730 days.
    pub fact_review_days: Option<i32>,
    /// 30 to 730 days.
    pub verification_valid_days: Option<i32>,
}

/// `PATCH /members/{user_id}`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RoleChange {
    /// `admin`, `security_analyst`, `developer` or `auditor`.
    pub role: String,
}

/// `POST /invitations`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewInvitation {
    /// 3 to 320 characters, one `@`.
    pub email: String,
    /// Role on acceptance.
    pub role: String,
}

/// `GET /invitations` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct InvitationQ {
    /// `open`, `accepted`, `revoked` or `expired`.
    pub status: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `POST /tokens`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenRequest {
    /// 1 to 100 characters.
    pub name: String,
    /// 1 to 11 known scopes, no duplicates.
    pub scopes: Vec<String>,
    /// 1 to 365, default 90.
    pub expires_in_days: Option<u32>,
}

/// `GET /admin/tokens` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminTokenQ {
    /// Owner.
    pub user_id: Option<Uuid>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `GET /audit-log` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AuditQ {
    /// Action, for example `asset.create`.
    pub action: Option<String>,
    /// Acting user.
    pub actor_id: Option<Uuid>,
    /// Target type.
    pub target_type: Option<String>,
    /// Target ID.
    pub target_id: Option<String>,
    /// `success`, `denied` or `failed`.
    pub outcome: Option<String>,
    /// From (inclusive).
    pub from: Option<DateTime<Utc>>,
    /// To (exclusive).
    pub to: Option<DateTime<Utc>>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

fn parse_role(r: &str) -> ApiResult<Role> {
    Role::parse(r).ok_or_else(|| ApiError::field("role", "unknown", "unknown role"))
}

fn tenant_json(t: &tenancy::Tenant) -> serde_json::Value {
    json!({ "id": t.id, "name": t.name, "created_at": t.created_at,
            "fact_review_days": t.fact_review_days, "verification_valid_days": t.verification_valid_days })
}

#[utoipa::path(get, path = "/api/v1/tenant", tag = "tenant",
    responses((status = 200, body = s::Tenant)))]
pub async fn get_tenant(State(st): State<AppState>, ctx: Ctx) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    ok(tenant_json(&tenancy::get_tenant(&mut tx).await?))
}

#[utoipa::path(patch, path = "/api/v1/tenant", tag = "tenant", request_body = TenantPatch,
    responses((status = 200, body = s::Tenant)))]
pub async fn patch_tenant(
    State(st): State<AppState>,
    ctx: Ctx,
    Body(b): Body<TenantPatch>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    if let Some(n) = &b.name {
        c.text("name", n, 1, 200, false);
    }
    c.done()?;
    for (f, v) in [
        ("fact_review_days", b.fact_review_days),
        ("verification_valid_days", b.verification_valid_days),
    ] {
        if v.is_some_and(|d| !(30..=730).contains(&d)) {
            return Err(ApiError::field(
                f,
                "out_of_range",
                format!("{f} must be 30 to 730"),
            ));
        }
    }
    let mut tx = tx(&st, &ctx).await?;
    let t = tenancy::update_tenant_settings(
        &mut tx,
        &ctx.actor(),
        b.name.as_deref(),
        b.fact_review_days,
        b.verification_valid_days,
    )
    .await?;
    tx.commit().await?;
    ok(tenant_json(&t))
}

#[utoipa::path(get, path = "/api/v1/members", tag = "tenant", params(PageQ),
    responses((status = 200, body = s::Page<s::Member>)))]
pub async fn list_members(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<PageQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(tenancy::list_members(&mut tx, p).await?))
}

#[utoipa::path(patch, path = "/api/v1/members/{user_id}", tag = "tenant", request_body = RoleChange,
    params(("user_id" = Uuid, Path)),
    responses((status = 200, body = s::Member), (status = 404), (status = 409, description = "`last_admin`")))]
pub async fn patch_member(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<RoleChange>,
) -> ApiResult<Response> {
    let role = parse_role(&b.role)?;
    let mut tx = tx(&st, &ctx).await?;
    let m = tenancy::change_role(&mut tx, &ctx.actor(), UserId(id), role).await?;
    tx.commit().await?;
    ok(m)
}

#[utoipa::path(delete, path = "/api/v1/members/{user_id}", tag = "tenant",
    params(("user_id" = Uuid, Path)),
    responses((status = 204), (status = 404), (status = 409, description = "`last_admin`")))]
pub async fn delete_member(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    tenancy::remove_member(&mut tx, &ctx.actor(), UserId(id)).await?;
    tx.commit().await?;
    no_content()
}

#[utoipa::path(get, path = "/api/v1/invitations", tag = "tenant", params(InvitationQ),
    responses((status = 200, body = s::Page<s::Invitation>)))]
pub async fn list_invitations(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<InvitationQ>,
) -> ApiResult<Response> {
    let status = match q.status.as_deref() {
        None => None,
        Some("open") => Some(InvitationStatus::Open),
        Some("accepted") => Some(InvitationStatus::Accepted),
        Some("revoked") => Some(InvitationStatus::Revoked),
        Some("expired") => Some(InvitationStatus::Expired),
        Some(_) => return Err(ApiError::field("status", "unknown", "unknown status")),
    };
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(
        tenancy::list_invitations(&mut tx, status, p).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/invitations", tag = "tenant", request_body = NewInvitation,
    responses((status = 201, body = s::Invitation),
        (status = 409, description = "`already_member`, `invitation_exists` or `quota_exceeded`")))]
pub async fn create_invitation(
    State(st): State<AppState>,
    ctx: Ctx,
    Body(b): Body<NewInvitation>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.email("email", &b.email);
    c.done()?;
    let role = parse_role(&b.role)?;
    let mut tx = tx(&st, &ctx).await?;
    let i = tenancy::create_invitation(&mut tx, &ctx.actor(), &b.email, role).await?;
    tx.commit().await?;
    created(i)
}

#[utoipa::path(delete, path = "/api/v1/invitations/{id}", tag = "tenant",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404), (status = 409, description = "`not_open`")))]
pub async fn revoke_invitation(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    tenancy::revoke_invitation(&mut tx, &ctx.actor(), id).await?;
    tx.commit().await?;
    no_content()
}

#[utoipa::path(get, path = "/api/v1/tokens", tag = "tokens", params(PageQ),
    responses((status = 200, body = s::Page<s::Token>)))]
pub async fn list_tokens(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<PageQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(
        tokens::list_own_tokens(&mut tx, ctx.caller.user, p).await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/tokens", tag = "tokens", request_body = TokenRequest,
    responses((status = 201, body = s::TokenCreated),
        (status = 409, description = "`quota_exceeded`")))]
pub async fn create_token(
    State(st): State<AppState>,
    ctx: Ctx,
    Body(b): Body<TokenRequest>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.text("name", &b.name, 1, 100, false);
    c.done()?;
    let mut scopes = Vec::new();
    for sc in &b.scopes {
        scopes.push(
            Scope::parse(sc)
                .ok_or_else(|| ApiError::field("scopes", "unknown", "unknown scope"))?,
        );
    }
    let mut uniq = scopes.clone();
    uniq.sort();
    uniq.dedup();
    if scopes.is_empty() || scopes.len() > Scope::ALL.len() || uniq.len() != scopes.len() {
        return Err(ApiError::field(
            "scopes",
            "invalid",
            "scopes must be 1 to 11 distinct values",
        ));
    }
    let days = b.expires_in_days.unwrap_or(90);
    if !(1..=365).contains(&days) {
        return Err(ApiError::field(
            "expires_in_days",
            "out_of_range",
            "expires_in_days must be 1 to 365",
        ));
    }
    let mut tx = tx(&st, &ctx).await?;
    let (token, secret) = tokens::create_token(
        &mut tx,
        &ctx.actor(),
        &NewToken {
            owner: ctx.caller.user,
            owner_role: ctx.caller.role,
            name: b.name,
            scopes,
            expires_in_days: days,
        },
    )
    .await?;
    tx.commit().await?;
    use secrecy::ExposeSecret;
    created(json!({ "token": token, "secret": secret.expose_secret() }))
}

#[utoipa::path(delete, path = "/api/v1/tokens/{id}", tag = "tokens", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404)))]
pub async fn revoke_token(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    tokens::revoke_token(&mut tx, &ctx.actor(), TokenId(id), Some(ctx.caller.user)).await?;
    tx.commit().await?;
    no_content()
}

#[utoipa::path(get, path = "/api/v1/admin/tokens", tag = "tokens", params(AdminTokenQ),
    responses((status = 200, body = s::Page<s::Token>)))]
pub async fn list_all_tokens(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<AdminTokenQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(
        tokens::list_all_tokens(&mut tx, q.user_id.map(UserId), p).await?,
    ))
}

#[utoipa::path(delete, path = "/api/v1/admin/tokens/{id}", tag = "tokens",
    params(("id" = Uuid, Path)), responses((status = 204), (status = 404)))]
pub async fn admin_revoke_token(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    tokens::revoke_token(&mut tx, &ctx.actor(), TokenId(id), None).await?;
    tx.commit().await?;
    no_content()
}

#[utoipa::path(get, path = "/api/v1/audit-log", tag = "audit", params(AuditQ),
    responses((status = 200, body = s::Page<s::AuditEntry>)))]
pub async fn audit_log(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<AuditQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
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
    ok(page_out(audit::list(&mut tx, &f, p).await?))
}
