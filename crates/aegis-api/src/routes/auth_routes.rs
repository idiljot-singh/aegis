//! Health, sign-in, tenant picker, sign-out and `GET /session` (handoff C5, C7).

use std::time::Duration;

use aegis_db::pre_auth::{DeniedReason, Identity, LoginAttempt, Membership, NewLoginAttempt};
use aegis_db::sessions::{self, NewSession};
use aegis_db::{TenantId, tenancy};
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::json;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::tenant::ok;
use super::{Body, Q};
use crate::AppState;
use crate::auth::{self, Cred, Ctx, Info, LOGIN_COOKIE, SESSION_COOKIE};
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

const LOGIN_TTL: Duration = Duration::from_secs(600);
const PICKER_TTL: Duration = Duration::from_secs(300);

fn redirect(to: &str) -> Response {
    let mut r = StatusCode::FOUND.into_response();
    if let Ok(v) = HeaderValue::from_str(to) {
        r.headers_mut().insert(header::LOCATION, v);
    }
    r
}

/// C5 step 1: a local path or `/`.
pub fn safe_return_to(r: Option<&str>) -> String {
    match r {
        Some(p)
            if p.starts_with('/')
                && !p.starts_with("//")
                && !p.starts_with("/\\")
                && p.chars().count() <= 512
                && !p.chars().any(char::is_control) =>
        {
            p.to_owned()
        }
        _ => "/".into(),
    }
}

#[utoipa::path(get, path = "/healthz", tag = "health", responses((status = 200, body = s::Status)))]
pub async fn healthz() -> ApiResult<Response> {
    ok(json!({ "status": "ok" }))
}

#[utoipa::path(get, path = "/readyz", tag = "health",
    responses((status = 200, body = s::Status), (status = 503, body = s::Status)))]
pub async fn readyz(State(st): State<AppState>) -> ApiResult<Response> {
    if st.db.ping().await.is_ok() && st.oidc.ready() {
        ok(json!({ "status": "ready" }))
    } else {
        Ok((
            StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(json!({ "status": "not_ready" })),
        )
            .into_response())
    }
}

/// `GET /auth/login` query.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LoginQ {
    /// Local path to return to.
    pub return_to: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/auth/login", tag = "auth", params(LoginQ),
    responses((status = 302, description = "To the identity provider")))]
pub async fn login(State(st): State<AppState>, Q(q): Q<LoginQ>) -> ApiResult<Response> {
    let cookie = auth::random43()?;
    let state = auth::random43()?;
    let nonce = auth::random43()?;
    let verifier = auth::random43()?;
    let url = st
        .oidc
        .auth_url(&state, &nonce, &verifier)
        .map_err(|_| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "idp_unavailable"))?;
    st.db
        .pre_auth()
        .create_login_attempt(&NewLoginAttempt {
            id_hash: auth::hash(&cookie),
            state: state.into(),
            nonce: nonce.into(),
            pkce_verifier: verifier.into(),
            return_to: safe_return_to(q.return_to.as_deref()),
            ttl: LOGIN_TTL,
        })
        .await?;
    let mut r = redirect(&url);
    r.headers_mut().insert(
        header::SET_COOKIE,
        auth::set_cookie(LOGIN_COOKIE, &cookie, Some(600)),
    );
    Ok(r)
}

/// `GET /auth/callback` query.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CallbackQ {
    /// Authorisation code.
    pub code: Option<String>,
    /// State.
    pub state: Option<String>,
    /// IdP error code.
    pub error: Option<String>,
}

async fn create_session(
    st: &AppState,
    info: &Info,
    m: &Membership,
    email: Option<&str>,
    name: Option<&str>,
) -> ApiResult<SecretString> {
    let mut tx = st.db.begin_tenant(m.tenant_id).await?;
    let email = email.unwrap_or_default();
    let s = sessions::create_session(
        &mut tx,
        &info.user_actor(m.user_id),
        &NewSession {
            user_id: m.user_id,
            email: email.to_owned(),
            display_name: name.unwrap_or(email).to_owned(),
            idle: st.cfg.session_idle,
            max: st.cfg.session_max,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(s.cookie_value)
}

fn with_session(mut r: Response, cookie: &SecretString) -> Response {
    let h = r.headers_mut();
    h.append(
        header::SET_COOKIE,
        auth::set_cookie(SESSION_COOKIE, cookie.expose_secret(), None),
    );
    h.append(header::SET_COOKIE, auth::clear_cookie(LOGIN_COOKIE));
    r
}

#[utoipa::path(get, path = "/api/v1/auth/callback", tag = "auth", params(CallbackQ),
    responses((status = 302, description = "To `return_to`, `/choose-tenant` or `/sign-in?error=...`")))]
pub async fn callback(
    State(st): State<AppState>,
    info: Info,
    headers: HeaderMap,
    Q(q): Q<CallbackQ>,
) -> ApiResult<Response> {
    let pre = st.db.pre_auth();
    let Some(c) = auth::cookie(&headers, LOGIN_COOKIE) else {
        return Ok(redirect("/sign-in?error=expired"));
    };
    let id = auth::hash(&c);
    let Some(attempt) = pre.get_login_attempt(&id).await? else {
        return Ok(redirect("/sign-in?error=expired"));
    };
    let sent = q.state.as_deref().unwrap_or("");
    if attempt.oidc_subject.is_some()
        || sent.is_empty()
        || !auth::ct_eq(sent, attempt.state.expose_secret())
    {
        pre.delete_login_attempt(&id).await?;
        return Ok(redirect("/sign-in?error=invalid"));
    }
    let req = info.pre_auth();
    if q.error.is_some() {
        pre.delete_login_attempt(&id).await?;
        pre.record_login_denied(&st.cfg.oidc_issuer, "", None, DeniedReason::IdpError, &req)
            .await?;
        return Ok(redirect("/sign-in?error=idp"));
    }
    let code = q.code.unwrap_or_default();
    let who: Identity = match st
        .oidc
        .sign_in(&code, &attempt.pkce_verifier, &attempt.nonce)
        .await
    {
        Ok(w) => w,
        Err(e) => {
            tracing::warn!(error = %e, "sign-in refused");
            pre.delete_login_attempt(&id).await?;
            pre.record_login_denied(
                &st.cfg.oidc_issuer,
                "",
                None,
                DeniedReason::InvalidResponse,
                &req,
            )
            .await?;
            return Ok(redirect("/sign-in?error=invalid"));
        }
    };
    pre.accept_invitations(&who, &req).await?;
    let ms = pre
        .memberships_for_subject(&who.issuer, &who.subject)
        .await?;
    match ms.as_slice() {
        [] => {
            let reason = if who.email_verified {
                DeniedReason::NoMembership
            } else {
                DeniedReason::EmailNotVerified
            };
            pre.record_login_denied(
                &who.issuer,
                &who.subject,
                who.email.as_deref(),
                reason,
                &req,
            )
            .await?;
            pre.delete_login_attempt(&id).await?;
            let mut r = redirect("/sign-in?error=no_access");
            r.headers_mut()
                .insert(header::SET_COOKIE, auth::clear_cookie(LOGIN_COOKIE));
            Ok(r)
        }
        [m] => {
            let cookie = create_session(
                &st,
                &info,
                m,
                who.email.as_deref(),
                who.display_name.as_deref(),
            )
            .await?;
            pre.delete_login_attempt(&id).await?;
            Ok(with_session(redirect(&attempt.return_to), &cookie))
        }
        _ => {
            pre.set_login_identity(&id, &who, PICKER_TTL).await?;
            Ok(redirect("/choose-tenant"))
        }
    }
}

async fn picker(st: &AppState, headers: &HeaderMap) -> ApiResult<([u8; 32], LoginAttempt)> {
    let c = auth::cookie(headers, LOGIN_COOKIE).ok_or_else(ApiError::unauthenticated)?;
    let id = auth::hash(&c);
    match st.db.pre_auth().get_login_attempt(&id).await? {
        Some(a) if a.oidc_issuer.is_some() && a.oidc_subject.is_some() => Ok((id, a)),
        _ => Err(ApiError::unauthenticated()),
    }
}

async fn memberships(st: &AppState, a: &LoginAttempt) -> ApiResult<Vec<Membership>> {
    Ok(st
        .db
        .pre_auth()
        .memberships_for_subject(
            a.oidc_issuer.as_deref().unwrap_or_default(),
            a.oidc_subject.as_deref().unwrap_or_default(),
        )
        .await?)
}

#[utoipa::path(get, path = "/api/v1/auth/tenants", tag = "auth",
    responses((status = 200, body = s::Items<s::TenantChoice>),
        (status = 401, description = "No picker-stage login cookie")))]
pub async fn tenants(State(st): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    let (_, a) = picker(&st, &headers).await?;
    let items: Vec<_> = memberships(&st, &a)
        .await?
        .into_iter()
        .map(|m| json!({ "tenant_id": m.tenant_id, "tenant_name": m.tenant_name, "role": m.role }))
        .collect();
    ok(json!({ "items": items }))
}

/// `POST /auth/select-tenant`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SelectTenant {
    /// One of the tenants from `GET /auth/tenants`.
    pub tenant_id: Uuid,
}

#[utoipa::path(post, path = "/api/v1/auth/select-tenant", tag = "auth", request_body = SelectTenant,
    responses((status = 200, body = s::RedirectTo), (status = 401), (status = 403, description = "`csrf_failed`"),
        (status = 404)))]
pub async fn select_tenant(
    State(st): State<AppState>,
    info: Info,
    headers: HeaderMap,
    Body(b): Body<SelectTenant>,
) -> ApiResult<Response> {
    if !auth::origin_ok(&st, &headers) {
        return Err(ApiError::csrf());
    }
    let (id, a) = picker(&st, &headers).await?;
    let ms = memberships(&st, &a).await?;
    let m = ms
        .iter()
        .find(|m| m.tenant_id == TenantId(b.tenant_id))
        .ok_or_else(ApiError::not_found)?;
    let cookie =
        create_session(&st, &info, m, a.email.as_deref(), a.display_name.as_deref()).await?;
    st.db.pre_auth().delete_login_attempt(&id).await?;
    Ok(with_session(
        axum::Json(json!({ "redirect_to": a.return_to })).into_response(),
        &cookie,
    ))
}

#[utoipa::path(post, path = "/api/v1/auth/logout", tag = "auth",
    responses((status = 200, body = s::RedirectTo), (status = 403, description = "`csrf_failed`")))]
pub async fn logout(State(st): State<AppState>, ctx: Ctx) -> ApiResult<Response> {
    let Cred::Session { id, .. } = &ctx.caller.cred else {
        return Err(ApiError::unauthenticated());
    };
    let mut tx = st.db.begin_tenant(ctx.caller.tenant).await?;
    sessions::delete_session(&mut tx, &ctx.actor(), *id).await?;
    tx.commit().await?;
    let mut r = axum::Json(json!({ "redirect_to": st.oidc.logout_url() })).into_response();
    r.headers_mut()
        .insert(header::SET_COOKIE, auth::clear_cookie(SESSION_COOKIE));
    Ok(r)
}

#[utoipa::path(get, path = "/api/v1/session", tag = "auth", responses((status = 200, body = s::Session)))]
pub async fn session(State(st): State<AppState>, ctx: Ctx) -> ApiResult<Response> {
    let c = &ctx.caller;
    let mut tx = st.db.begin_tenant(c.tenant).await?;
    let tenant = tenancy::get_tenant(&mut tx).await?;
    // ponytail: no single-member lookup in aegis-db; page through members (tenants are small).
    let mut after = None;
    let me = loop {
        let p = tenancy::list_members(&mut tx, aegis_db::PageReq { limit: 200, after }).await?;
        if let Some(m) = p.items.iter().find(|m| m.id == c.user) {
            break m.clone();
        }
        match p.next {
            Some(n) => after = Some(n),
            None => return Err(ApiError::unauthenticated()),
        }
    };
    let rs = st.eng.engine.rule_set();
    let (auth_kind, scopes, csrf) = match &c.cred {
        Cred::Session { csrf, .. } => ("session", None, Some(csrf.expose_secret().to_owned())),
        Cred::Token { scopes, .. } => (
            "api_token",
            Some(scopes.iter().map(|s| s.as_str()).collect::<Vec<_>>()),
            None,
        ),
    };
    ok(json!({
        "auth": auth_kind,
        "user": { "id": me.id, "email": me.email, "display_name": me.display_name },
        "tenant": { "id": tenant.id, "name": tenant.name },
        "role": c.role,
        "permissions": c.perms.iter().map(|p| p.as_str()).collect::<Vec<_>>(),
        "scopes": scopes,
        "csrf_token": csrf,
        "expires_at": c.expires_at,
        "edition": st.cfg.edition,
        "rules": { "id": rs.id, "version": rs.version,
                   "bundle_sha256": aegis_db::hex(&rs.bundle_sha256), "signed": rs.signed },
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn return_to() {
        use super::safe_return_to as f;
        assert_eq!(f(Some("/assets?x=1")), "/assets?x=1");
        for bad in [
            "//evil.example",
            "/\\evil.example",
            "https://evil.example",
            "/a\nb",
            "",
        ] {
            assert_eq!(f(Some(bad)), "/", "{bad}");
        }
        assert_eq!(f(Some(&format!("/{}", "a".repeat(512)))), "/");
        assert_eq!(f(None), "/");
    }
}
