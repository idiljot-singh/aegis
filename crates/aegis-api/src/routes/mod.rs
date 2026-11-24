//! Handlers (handoff C7) and the extractors they share: JSON body, query, path IDs, pages and
//! field limits (C6). Every extractor failure is a Problem Details response.

pub mod assets;
pub mod auth_routes;
pub mod catalog;
pub mod controls;
pub mod imports;
pub mod reports;
pub mod review;
pub mod risk;
pub mod tenant;

use aegis_db::{Page, PageReq, TenantTx};
use axum::extract::{FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::header;
use axum::http::request::Parts;
use base64::Engine as _;
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult, FieldError};

/// Request body limit for every phase 1 route.
pub const MAX_BODY: usize = 64 * 1024;

/// A JSON request body: `application/json`, at most 64 KiB (checked before parsing), unknown
/// fields refused by the request types.
pub struct Body<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Body<T> {
    type Rejection = ApiError;
    async fn from_request(req: Request, _: &S) -> Result<Self, ApiError> {
        let json = req
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(';').next())
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"));
        if !json {
            return Err(ApiError::new(
                axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported_media_type",
            ));
        }
        let bytes = axum::body::to_bytes(req.into_body(), MAX_BODY)
            .await
            .map_err(|_| ApiError::too_large())?;
        serde_json::from_slice(&bytes)
            .map(Body)
            .map_err(|e| ApiError::field("body", "invalid_json", crate::log_safe(&e.to_string())))
    }
}

/// Query parameters; a malformed query is `422`.
pub struct Q<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequestParts<S> for Q<T> {
    type Rejection = ApiError;
    async fn from_request_parts(p: &mut Parts, _: &S) -> Result<Self, ApiError> {
        Query::<T>::try_from_uri(&p.uri)
            .map(|q| Q(q.0))
            .map_err(|_| ApiError::field("query", "invalid", "malformed query parameters"))
    }
}

/// A UUID path parameter; anything else is `404`.
pub struct Id(pub Uuid);

impl<S: Send + Sync> FromRequestParts<S> for Id {
    type Rejection = ApiError;
    async fn from_request_parts(p: &mut Parts, s: &S) -> Result<Self, ApiError> {
        let Path(raw) = Path::<String>::from_request_parts(p, s)
            .await
            .map_err(|_| ApiError::not_found())?;
        raw.parse().map(Id).map_err(|_| ApiError::not_found())
    }
}

/// A string path parameter (ATLAS IDs).
pub struct Key(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Key {
    type Rejection = ApiError;
    async fn from_request_parts(p: &mut Parts, s: &S) -> Result<Self, ApiError> {
        Path::<String>::from_request_parts(p, s)
            .await
            .map(|Path(k)| Key(k))
            .map_err(|_| ApiError::not_found())
    }
}

/// `Page<T>` on the wire.
#[derive(Debug, Serialize)]
pub struct PageOut<T> {
    /// Rows.
    pub items: Vec<T>,
    /// Opaque cursor for the next page.
    pub next_cursor: Option<String>,
}

/// Encode a cursor.
pub fn cursor_enc(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Decode a cursor; `422` when it does not decode.
pub fn cursor_dec(c: &str) -> ApiResult<Vec<u8>> {
    if c.len() > 512 {
        return Err(ApiError::field("cursor", "invalid", "cursor is malformed"));
    }
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(c)
        .map_err(|_| ApiError::field("cursor", "invalid", "cursor is malformed"))
}

/// `limit` 1 to 200, default 50.
pub fn limit(l: Option<u32>) -> ApiResult<u32> {
    match l {
        None => Ok(50),
        Some(n) if (1..=200).contains(&n) => Ok(n),
        Some(_) => Err(ApiError::field(
            "limit",
            "out_of_range",
            "limit must be 1 to 200",
        )),
    }
}

/// A keyset page request from `cursor` and `limit`.
pub fn page(cursor: Option<&str>, l: Option<u32>) -> ApiResult<PageReq> {
    let after = match cursor {
        None => None,
        Some(c) => Some(
            Uuid::from_slice(&cursor_dec(c)?)
                .map_err(|_| ApiError::field("cursor", "invalid", "cursor is malformed"))?,
        ),
    };
    Ok(PageReq {
        limit: limit(l)?,
        after,
    })
}

/// Wrap a database page.
pub fn page_out<T>(p: Page<T>) -> PageOut<T> {
    PageOut {
        items: p.items,
        next_cursor: p.next.map(|u| cursor_enc(u.as_bytes())),
    }
}

/// A download (E4, ADR 0029): `attachment`, `nosniff`, `no-store`, and the `sandbox` policy.
/// The outer middleware adds the remaining ADR 0020 headers and keeps this policy.
pub fn attachment(
    content_type: &str,
    file_name: &str,
    bytes: Vec<u8>,
) -> ApiResult<axum::response::Response> {
    use axum::http::HeaderValue;
    let hv = |v: &str| HeaderValue::from_str(v).map_err(|e| crate::error::ApiError::internal(&e));
    let len = bytes.len();
    let mut r = axum::response::Response::new(axum::body::Body::from(bytes));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, hv(content_type)?);
    h.insert(
        header::CONTENT_DISPOSITION,
        hv(&crate::evidence::content_disposition(file_name))?,
    );
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(len));
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        "content-security-policy",
        HeaderValue::from_static("sandbox; default-src 'none'"),
    );
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(r)
}

/// Hex SHA-256.
pub fn sha256_hex(b: &[u8]) -> String {
    use sha2::Digest;
    aegis_db::hex(&sha2::Sha256::digest(b))
}

/// One transaction for the caller's tenant.
pub async fn tx<'a>(st: &'a AppState, ctx: &Ctx) -> ApiResult<TenantTx<'a>> {
    Ok(st.db.begin_tenant(ctx.caller.tenant).await?)
}

/// Field checks (C6). Collects errors instead of stopping at the first.
#[derive(Default)]
pub struct Check(pub Vec<FieldError>);

impl Check {
    fn push(&mut self, field: &str, code: &str, message: String) {
        self.0.push(FieldError {
            field: field.into(),
            code: code.into(),
            message,
        });
    }

    /// Valid text: no NUL, no control characters (except `\n`, `\r`, `\t` when `multiline`),
    /// `min` to `max` characters.
    pub fn text(&mut self, field: &str, s: &str, min: usize, max: usize, multiline: bool) {
        let n = s.chars().count();
        if n < min || n > max {
            self.push(
                field,
                "length",
                format!("{field} must be {min} to {max} characters"),
            );
        }
        if s.chars()
            .any(|c| c.is_control() && !(multiline && matches!(c, '\n' | '\r' | '\t')))
        {
            self.push(
                field,
                "control_character",
                format!("{field} contains control characters"),
            );
        }
    }

    /// A list of unique short strings.
    pub fn tags(&mut self, field: &str, tags: &[String], max: usize, each_max: usize) {
        if tags.len() > max {
            self.push(
                field,
                "too_many",
                format!("{field} allows at most {max} entries"),
            );
        }
        let mut seen = std::collections::BTreeSet::new();
        for (i, t) in tags.iter().enumerate() {
            self.text(&format!("{field}[{i}]"), t, 1, each_max, false);
            if !seen.insert(t) {
                self.push(field, "duplicate", format!("{field} has duplicates"));
            }
        }
    }

    /// An e-mail address (C6).
    pub fn email(&mut self, field: &str, s: &str) {
        self.text(field, s, 3, 320, false);
        if s.matches('@').count() != 1 || s.chars().any(char::is_whitespace) {
            self.push(
                field,
                "format",
                format!("{field} must contain exactly one @ and no spaces"),
            );
        }
    }

    /// A search term (C6).
    pub fn q(&mut self, q: Option<&str>) {
        if let Some(q) = q {
            self.text("q", q, 1, 100, false);
        }
    }

    /// `Err(422)` when any check failed.
    pub fn done(self) -> ApiResult<()> {
        ApiError::fields(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_and_cursors() {
        let mut c = Check::default();
        c.text("name", "ok", 1, 200, false);
        c.text("description", "a\nb", 0, 10, true);
        assert!(c.0.is_empty());
        c.text("name", "a\u{0}b", 1, 200, false);
        c.text("name", "", 1, 200, false);
        c.tags("tags", &["a".into(), "a".into()], 20, 50);
        c.email("email", "a b@c");
        assert_eq!(c.0.len(), 4);
        let u = Uuid::now_v7();
        let p = page(Some(&cursor_enc(u.as_bytes())), Some(10)).unwrap();
        assert_eq!(p.after, Some(u));
        assert!(page(Some("!!"), None).is_err());
        assert!(page(None, Some(201)).is_err());
    }
}
