//! Credentials (handoff C5): session cookies, API tokens, the caller and its effective permissions.

use std::collections::BTreeSet;
use std::net::IpAddr;

use aegis_db::authz::{Permission, Role, Scope, effective};
use aegis_db::pre_auth::RequestInfo;
use aegis_db::tokens::TOKEN_PREFIX;
use aegis_db::{Actor, ActorKind, TenantId, TokenId, UserId};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, header};
use chrono::{DateTime, Utc};
use secrecy::{ExposeSecret, SecretString};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult};

/// Session cookie name.
pub const SESSION_COOKIE: &str = "__Host-aegis_session";
/// Login cookie name.
pub const LOGIN_COOKIE: &str = "__Host-aegis_login";

/// How the caller authenticated.
#[derive(Debug, Clone)]
pub enum Cred {
    /// Browser session.
    Session {
        /// Session row.
        id: Uuid,
        /// CSRF token.
        csrf: SecretString,
    },
    /// API token.
    Token {
        /// Token row.
        id: TokenId,
        /// Scopes it holds.
        scopes: Vec<Scope>,
    },
}

/// An authenticated caller.
#[derive(Debug, Clone)]
pub struct Caller {
    /// Credential.
    pub cred: Cred,
    /// Tenant.
    pub tenant: TenantId,
    /// User (the token's owner for tokens).
    pub user: UserId,
    /// Current role.
    pub role: Role,
    /// Effective permissions (C8).
    pub perms: BTreeSet<Permission>,
    /// Session or token expiry.
    pub expires_at: DateTime<Utc>,
}

/// Request facts every handler needs for audit rows.
#[derive(Debug, Clone)]
pub struct Info {
    /// Request ID.
    pub request_id: Uuid,
    /// Client IP (C6).
    pub ip: IpAddr,
    /// User agent, truncated to 200 characters.
    pub user_agent: Option<String>,
}

impl Info {
    /// For the pre-sign-in functions.
    pub fn pre_auth(&self) -> RequestInfo {
        RequestInfo {
            request_id: Some(self.request_id),
            ip: Some(self.ip),
            user_agent: self.user_agent.clone(),
        }
    }
    /// A user actor (sign-in, before a caller exists).
    pub fn user_actor(&self, user: UserId) -> Actor {
        Actor {
            kind: ActorKind::User,
            user_id: Some(user),
            token_id: None,
            request_id: Some(self.request_id),
            ip: Some(self.ip),
            user_agent: self.user_agent.clone(),
        }
    }
}

impl Caller {
    /// The audit actor.
    pub fn actor(&self, info: &Info) -> Actor {
        let mut a = info.user_actor(self.user);
        if let Cred::Token { id, .. } = &self.cred {
            a.kind = ActorKind::ApiToken;
            a.token_id = Some(*id);
        }
        a
    }
    /// True for API tokens.
    pub fn is_token(&self) -> bool {
        matches!(self.cred, Cred::Token { .. })
    }
}

/// Handler context: the caller and request facts (set by the guard middleware).
#[derive(Debug, Clone)]
pub struct Ctx {
    /// Caller.
    pub caller: Caller,
    /// Request facts.
    pub info: Info,
}

impl Ctx {
    /// The audit actor.
    pub fn actor(&self) -> Actor {
        self.caller.actor(&self.info)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Ctx {
    type Rejection = ApiError;
    async fn from_request_parts(p: &mut Parts, _: &S) -> Result<Self, ApiError> {
        let caller = p
            .extensions
            .get::<Caller>()
            .cloned()
            .ok_or_else(ApiError::unauthenticated)?;
        let info = Info::from_request_parts(p, &()).await?;
        Ok(Ctx { caller, info })
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Info {
    type Rejection = ApiError;
    async fn from_request_parts(p: &mut Parts, _: &S) -> Result<Self, ApiError> {
        p.extensions
            .get::<Info>()
            .cloned()
            .ok_or_else(|| ApiError::internal(&"request info missing"))
    }
}

/// SHA-256 of a secret string.
pub fn hash(s: &str) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(s.as_bytes()).into()
}

/// 32 bytes from the operating system generator, base64url without padding (43 characters).
pub fn random43() -> ApiResult<String> {
    use base64::Engine as _;
    use rand::TryRng as _;
    let mut buf = [0u8; 32];
    rand::rngs::SysRng
        .try_fill_bytes(&mut buf)
        .map_err(|_| ApiError::internal(&"operating system random generator failed"))?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf))
}

/// Constant-time string equality.
pub fn ct_eq(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

/// `aegis_pat_` plus 43 base64url characters.
pub fn token_well_formed(t: &str) -> bool {
    t.len() == 53
        && t.strip_prefix(TOKEN_PREFIX).is_some_and(|b| {
            b.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        })
}

/// A cookie's value from the `Cookie` headers.
pub fn cookie(h: &HeaderMap, name: &str) -> Option<String> {
    h.get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.to_owned())
}

/// `Set-Cookie` for a host-only secure cookie.
pub fn set_cookie(name: &str, value: &str, max_age: Option<u32>) -> HeaderValue {
    let age = max_age
        .map(|a| format!("; Max-Age={a}"))
        .unwrap_or_default();
    HeaderValue::from_str(&format!(
        "{name}={value}; Secure; HttpOnly; SameSite=Lax; Path=/{age}"
    ))
    .unwrap_or_else(|_| HeaderValue::from_static(""))
}

/// `Set-Cookie` that clears a cookie.
pub fn clear_cookie(name: &str) -> HeaderValue {
    set_cookie(name, "", Some(0))
}

/// What the `Authorization` header and cookies carried.
pub(crate) enum Presented {
    None,
    Token(String),
    Session(String),
    BadToken,
}

pub(crate) fn presented(h: &HeaderMap) -> Presented {
    if let Some(v) = h.get(header::AUTHORIZATION) {
        return match v.to_str().ok().and_then(|v| v.strip_prefix("Bearer ")) {
            Some(t) if token_well_formed(t) => Presented::Token(t.to_owned()),
            _ => Presented::BadToken,
        };
    }
    match cookie(h, SESSION_COOKIE) {
        Some(c) if !c.is_empty() => Presented::Session(c),
        _ => Presented::None,
    }
}

/// Look the credential up. `Ok(None)` means it is not valid (401).
pub(crate) async fn lookup(st: &AppState, p: &Presented) -> ApiResult<Option<Caller>> {
    let pre = st.db.pre_auth();
    let c = match p {
        Presented::None | Presented::BadToken => return Ok(None),
        Presented::Token(t) => pre.auth_api_token(&hash(t)).await?.map(|a| Caller {
            perms: effective(a.role, Some(&a.scopes)),
            cred: Cred::Token {
                id: a.token_id,
                scopes: a.scopes,
            },
            tenant: a.tenant_id,
            user: a.user_id,
            role: a.role,
            expires_at: a.expires_at,
        }),
        Presented::Session(c) => pre.auth_session(&hash(c)).await?.map(|a| Caller {
            perms: effective(a.role, None),
            cred: Cred::Session {
                id: a.session_id,
                csrf: a.csrf_token,
            },
            tenant: a.tenant_id,
            user: a.user_id,
            role: a.role,
            expires_at: a.expires_at,
        }),
    };
    let Some(c) = c else { return Ok(None) };
    let mut tx = st.db.begin_tenant(c.tenant).await?;
    match &c.cred {
        Cred::Session { id, .. } => {
            aegis_db::sessions::touch_session(&mut tx, *id, st.cfg.session_idle).await?
        }
        Cred::Token { id, .. } => aegis_db::tokens::touch_token(&mut tx, *id).await?,
    }
    tx.commit().await?;
    Ok(Some(c))
}

/// CSRF check for cookie-authenticated state-changing requests.
pub(crate) fn csrf_ok(st: &AppState, c: &Caller, h: &HeaderMap) -> bool {
    let Cred::Session { csrf, .. } = &c.cred else {
        return true;
    };
    let sent = h
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    origin_ok(st, h) && !sent.is_empty() && ct_eq(sent, csrf.expose_secret())
}

/// `Origin` equals `AEGIS_PUBLIC_URL`.
pub(crate) fn origin_ok(st: &AppState, h: &HeaderMap) -> bool {
    h.get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|o| ct_eq(o, &st.cfg.public_url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_shape_and_cookies() {
        let t = format!("aegis_pat_{}", "A".repeat(43));
        assert!(token_well_formed(&t));
        assert!(!token_well_formed(&t[..52]));
        assert!(!token_well_formed(&format!("aegis_pat_{}", "+".repeat(43))));
        let mut h = HeaderMap::new();
        h.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; __Host-aegis_session=xyz"),
        );
        assert_eq!(cookie(&h, SESSION_COOKIE).as_deref(), Some("xyz"));
        assert_eq!(random43().unwrap().len(), 43);
    }
}
