//! The request pipeline (handoff C4). `outer` wraps everything (request ID, headers, limits,
//! timeout, IP rate limits); `guard` runs on matched routes only (authentication, rate limit per
//! credential, CSRF, authorisation).

use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

use aegis_db::audit::{self, Target};
use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use tracing::Instrument;
use uuid::Uuid;

use crate::auth::{self, Caller, Info, Presented};
use crate::error::{ApiError, REQUEST_ID};
use crate::ratelimit;
use crate::{AppState, Perm, find_route, log_safe};

const MAX_URI: usize = 2048;
const TIMEOUT: Duration = Duration::from_secs(30);
const CSP_HTML: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'; object-src 'none'";
const CSP_OTHER: &str = "default-src 'none'; frame-ancestors 'none'; base-uri 'none'";

/// Client IP: the socket address, or the right-most untrusted `X-Forwarded-For` entry when the
/// peer is a trusted proxy.
fn client_ip(st: &AppState, peer: IpAddr, h: &HeaderMap) -> IpAddr {
    let trusted = |ip: IpAddr| st.cfg.trusted_proxies.iter().any(|c| c.contains(ip));
    if !trusted(peer) {
        return peer;
    }
    let chain: Vec<IpAddr> = h
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    chain
        .iter()
        .rev()
        .copied()
        .find(|ip| !trusted(*ip))
        .or_else(|| chain.first().copied())
        .unwrap_or(peer)
}

fn is_api(path: &str) -> bool {
    path.starts_with("/api/") || path == "/api" || path == "/healthz" || path == "/readyz"
}

/// Outermost layer.
pub(crate) async fn outer(State(st): State<AppState>, mut req: Request, next: Next) -> Response {
    let start = Instant::now();
    let id = Uuid::now_v7();
    let peer = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |c| c.0.ip());
    let ip = client_ip(&st, peer, req.headers());
    let upstream = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|v| log_safe(&v.chars().take(64).collect::<String>()));
    let path = req.uri().path().to_owned();
    let method = req.method().clone();
    let span = tracing::info_span!("request", request_id = %id, method = %method,
        route = tracing::field::Empty, tenant_id = tracing::field::Empty,
        user_id = tracing::field::Empty, token_id = tracing::field::Empty,
        upstream_request_id = upstream.as_deref().unwrap_or(""));
    let user_agent = req
        .headers()
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|u| u.chars().take(200).collect());
    req.extensions_mut().insert(Info {
        request_id: id,
        ip,
        user_agent,
    });
    let ip_key = ip.to_string();
    let run = async {
        if req.uri().to_string().len() > MAX_URI {
            return ApiError::new(StatusCode::URI_TOO_LONG, "uri_too_long").into_response();
        }
        if let Some(s) = st.limiter.unauth_blocked(&ip_key) {
            return ApiError::rate_limited(s).into_response();
        }
        if path.starts_with("/api/v1/auth/")
            && let Err(s) = st.limiter.take(&format!("ip:{ip_key}"), ratelimit::AUTH_IP)
        {
            return ApiError::rate_limited(s).into_response();
        }
        match tokio::time::timeout(TIMEOUT, next.run(req)).await {
            Ok(r) => r,
            Err(_) => ApiError::new(StatusCode::REQUEST_TIMEOUT, "request_timeout").into_response(),
        }
    };
    let mut resp = REQUEST_ID.scope(id, run.instrument(span.clone())).await;
    if resp.status() == StatusCode::UNAUTHORIZED {
        st.limiter.note_401(&ip_key);
    }
    headers(&st, &path, &mut resp, id);
    span.in_scope(|| {
        tracing::info!(
            status = resp.status().as_u16(),
            latency_ms = start.elapsed().as_millis() as u64,
            "response"
        );
    });
    resp
}

fn headers(st: &AppState, path: &str, resp: &mut Response, id: Uuid) {
    let html = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    let h = resp.headers_mut();
    let names: Vec<_> = h
        .keys()
        .filter(|k| k.as_str().starts_with("access-control-"))
        .cloned()
        .collect();
    for n in names {
        h.remove(n);
    }
    let set = |h: &mut HeaderMap, k: &'static str, v: &'static str| {
        h.insert(k, HeaderValue::from_static(v));
    };
    // Evidence downloads set their own stricter `sandbox` policy (handoff E4).
    if !h.contains_key("content-security-policy") {
        set(
            h,
            "content-security-policy",
            if html { CSP_HTML } else { CSP_OTHER },
        );
    }
    set(h, "x-content-type-options", "nosniff");
    set(h, "referrer-policy", "no-referrer");
    set(h, "x-frame-options", "DENY");
    set(h, "cross-origin-opener-policy", "same-origin");
    set(h, "cross-origin-resource-policy", "same-origin");
    set(
        h,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=()",
    );
    if st.cfg.https() {
        set(
            h,
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        );
    }
    let cache = if is_api(path) {
        "no-store"
    } else if html {
        "no-cache"
    } else if path.starts_with("/assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    set(h, "cache-control", cache);
    if let Ok(v) = HeaderValue::from_str(&id.to_string()) {
        h.insert("x-request-id", v);
    }
}

fn has_body(h: &HeaderMap) -> bool {
    h.contains_key(header::TRANSFER_ENCODING)
        || h.get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.trim() != "0")
}

fn state_changing(m: &Method) -> bool {
    matches!(
        *m,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    )
}

async fn deny(st: &AppState, c: &Caller, info: &Info, details: serde_json::Value) {
    if let Err(e) =
        audit::record_denied(&st.db, c.tenant, &c.actor(info), None::<Target>, details).await
    {
        tracing::error!(error = %log_safe(&e.to_string()), "authz.denied audit failed");
    }
}

/// Matched routes: authentication, credential rate limit, CSRF, authorisation.
pub(crate) async fn guard(State(st): State<AppState>, mut req: Request, next: Next) -> Response {
    match guard_inner(&st, &mut req).await {
        Ok(()) => next.run(req).await,
        Err(r) => r,
    }
}

#[allow(clippy::result_large_err)] // the error is the response itself
async fn guard_inner(st: &AppState, req: &mut Request) -> Result<(), Response> {
    let template = req
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_owned())
        .unwrap_or_default();
    let method = if req.method() == Method::HEAD {
        Method::GET
    } else {
        req.method().clone()
    };
    tracing::Span::current().record("route", template.as_str());
    let route = find_route(&method, crate::table_path(&template))
        .ok_or_else(|| ApiError::internal(&"route missing from the table").into_response())?;
    if !route.body && has_body(req.headers()) {
        return Err(ApiError::too_large()
            .detail("this route takes no request body")
            .into_response());
    }
    if route.perm == Perm::Public {
        return Ok(());
    }
    let info = req
        .extensions()
        .get::<Info>()
        .cloned()
        .ok_or_else(|| ApiError::internal(&"request info missing").into_response())?;
    let p = auth::presented(req.headers());
    let key = match &p {
        Presented::Token(t) | Presented::Session(t) => aegis_db::hex(&auth::hash(t)),
        Presented::None | Presented::BadToken => {
            return Err(ApiError::unauthenticated().into_response());
        }
    };
    st.limiter
        .take(&format!("cred:{key}"), ratelimit::CREDENTIAL)
        .map_err(|s| ApiError::rate_limited(s).into_response())?;
    let caller = match auth::lookup(st, &p).await {
        Ok(Some(c)) => c,
        Ok(None) => {
            let mut r = ApiError::unauthenticated().into_response();
            if matches!(p, Presented::Session(_)) {
                r.headers_mut()
                    .insert(header::SET_COOKIE, auth::clear_cookie(auth::SESSION_COOKIE));
            }
            return Err(r);
        }
        Err(e) => return Err(e.into_response()),
    };
    let span = tracing::Span::current();
    span.record("tenant_id", caller.tenant.to_string());
    span.record("user_id", caller.user.to_string());
    if let auth::Cred::Token { id, .. } = &caller.cred {
        span.record("token_id", id.to_string());
    }
    if route.perm == Perm::SessionOnly && caller.is_token() {
        return Err(ApiError::unauthenticated().into_response());
    }
    if state_changing(&method) && !auth::csrf_ok(st, &caller, req.headers()) {
        deny(
            st,
            &caller,
            &info,
            json!({ "reason": "csrf", "method": method.as_str(), "route": template }),
        )
        .await;
        return Err(ApiError::csrf().into_response());
    }
    if let Perm::P(perm) = route.perm
        && !caller.perms.contains(&perm)
    {
        deny(
            st,
            &caller,
            &info,
            json!({ "permission": perm.as_str(), "method": method.as_str(), "route": template }),
        )
        .await;
        return Err(ApiError::forbidden().into_response());
    }
    if let Perm::Pending(perm) = route.perm
        && !pending_allows(&caller)
    {
        deny(
            st,
            &caller,
            &info,
            json!({ "permission": perm, "method": method.as_str(), "route": template }),
        )
        .await;
        return Err(ApiError::forbidden().into_response());
    }
    let tenant_limit = match template.as_str() {
        "/api/v1/assets/{id}/assessments" if method == Method::POST => {
            Some(("assess", ratelimit::ASSESS_TENANT))
        }
        "/api/v1/controls/{id}/evidence/file" => Some(("upload", ratelimit::UPLOAD_TENANT)),
        t if t.starts_with("/api/v1/reports/")
            || t.starts_with("/api/v1/exports/")
            || t == "/api/v1/audit-log/export.csv" =>
        {
            Some(("export", ratelimit::EXPORT_TENANT))
        }
        _ => None,
    };
    if let Some((kind, rate)) = tenant_limit {
        st.limiter
            .take(&format!("tenant:{kind}:{}", caller.tenant), rate)
            .map_err(|s| ApiError::rate_limited(s).into_response())?;
    }
    req.extensions_mut().insert(caller);
    Ok(())
}

/// `controls:implement` and `risk:request` until `aegis-db` has them (handoff M5): admin,
/// security analyst, developer; tokens never (no scope exists yet).
fn pending_allows(c: &Caller) -> bool {
    use aegis_db::authz::Role;
    !c.is_token()
        && matches!(
            c.role,
            Role::Admin | Role::SecurityAnalyst | Role::Developer
        )
}

/// Unmatched paths: the web app for `GET`, problem JSON otherwise.
pub(crate) async fn fallback(State(st): State<AppState>, req: Request) -> Response {
    let path = req.uri().path();
    if is_api(path) || !matches!(*req.method(), Method::GET | Method::HEAD) {
        return ApiError::not_found().into_response();
    }
    let dir = &st.cfg.web_dir;
    let mut svc = tower_http::services::ServeDir::new(dir)
        .fallback(tower_http::services::ServeFile::new(dir.join("index.html")));
    match svc.try_call(req).await {
        Ok(r) if r.status().is_success() || r.status().is_redirection() => {
            r.map(axum::body::Body::new)
        }
        Ok(r) if r.status() == StatusCode::NOT_MODIFIED => r.map(axum::body::Body::new),
        _ => ApiError::not_found().into_response(),
    }
}

/// 405 for known paths with another method.
pub(crate) async fn method_not_allowed() -> Response {
    ApiError::new(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed").into_response()
}
