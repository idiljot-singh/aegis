//! Problem Details errors (RFC 9457, ADR 0010).

use aegis_db::DbError;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use uuid::Uuid;

tokio::task_local! {
    /// The current request's ID, set by the outermost middleware.
    pub static REQUEST_ID: Uuid;
}

/// The current request ID, if inside a request.
pub fn request_id() -> Option<Uuid> {
    REQUEST_ID.try_with(|id| *id).ok()
}

/// One field error.
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct FieldError {
    /// Dotted path, for example `attributes.autonomy`.
    pub field: String,
    /// Stable code.
    pub code: String,
    /// Human-readable message (no submitted values).
    pub message: String,
}

/// An error answered as `application/problem+json`.
#[derive(Debug, Clone)]
pub struct ApiError {
    /// HTTP status.
    pub status: StatusCode,
    /// Stable code.
    pub code: &'static str,
    /// Detail, never containing secrets or internal errors.
    pub detail: Option<String>,
    /// Per-field errors.
    pub errors: Vec<FieldError>,
    /// `Retry-After` seconds for 429.
    pub retry_after: Option<u64>,
}

/// Problem Details body.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Problem {
    /// `https://aegis.invalid/problems/<code>`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Short title.
    pub title: String,
    /// HTTP status.
    pub status: u16,
    /// Stable code; clients switch on this.
    pub code: String,
    /// Detail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The request ID.
    pub request_id: Option<Uuid>,
    /// Per-field errors.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldError>,
}

impl ApiError {
    /// Build an error.
    pub fn new(status: StatusCode, code: &'static str) -> Self {
        Self {
            status,
            code,
            detail: None,
            errors: Vec::new(),
            retry_after: None,
        }
    }
    /// With a detail.
    pub fn detail(mut self, d: impl Into<String>) -> Self {
        self.detail = Some(d.into());
        self
    }
    /// 401.
    pub fn unauthenticated() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "unauthenticated")
    }
    /// 403.
    pub fn forbidden() -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden")
    }
    /// 403 CSRF.
    pub fn csrf() -> Self {
        Self::new(StatusCode::FORBIDDEN, "csrf_failed")
    }
    /// 404.
    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found")
    }
    /// 422 with one field error.
    pub fn field(field: &str, code: &str, message: impl Into<String>) -> Self {
        let mut e = Self::new(StatusCode::UNPROCESSABLE_ENTITY, "validation_failed");
        e.errors.push(FieldError {
            field: field.into(),
            code: code.into(),
            message: message.into(),
        });
        e
    }
    /// 422 with several field errors (`Ok` when empty).
    pub fn fields(errors: Vec<FieldError>) -> Result<(), Self> {
        if errors.is_empty() {
            return Ok(());
        }
        let mut e = Self::new(StatusCode::UNPROCESSABLE_ENTITY, "validation_failed");
        e.errors = errors;
        Err(e)
    }
    /// 413.
    pub fn too_large() -> Self {
        Self::new(StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large")
    }
    /// 429.
    pub fn rate_limited(secs: u64) -> Self {
        let mut e = Self::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
        e.retry_after = Some(secs.max(1));
        e
    }
    /// 501, for operations whose `aegis-db` or `aegis-engine` part has not merged yet.
    pub fn not_implemented() -> Self {
        Self::new(StatusCode::NOT_IMPLEMENTED, "not_implemented")
    }
    /// 500; the cause is logged, never sent.
    pub fn internal(cause: &dyn std::fmt::Display) -> Self {
        tracing::error!(error = %crate::log_safe(&cause.to_string()), "internal error");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal")
    }
}

fn title(code: &str) -> &'static str {
    match code {
        "unauthenticated" => "Authentication required",
        "forbidden" => "Not allowed",
        "csrf_failed" => "CSRF check failed",
        "not_found" => "Not found",
        "not_assessed" => "Not assessed yet",
        "validation_failed" | "scope_not_allowed" | "link_not_allowed" => {
            "Request validation failed"
        }
        "payload_too_large" => "Payload too large",
        "unsupported_media_type" => "Unsupported media type",
        "rate_limited" => "Too many requests",
        "request_timeout" => "Request timeout",
        "uri_too_long" => "URI too long",
        "method_not_allowed" => "Method not allowed",
        "internal" => "Internal error",
        "not_implemented" => "Not implemented yet",
        "person_required" => "A signed-in person is required",
        _ => "Conflict",
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Problem {
            kind: format!("https://aegis.invalid/problems/{}", self.code),
            title: title(self.code).into(),
            status: self.status.as_u16(),
            code: self.code.into(),
            detail: self.detail,
            request_id: request_id(),
            errors: self.errors,
        };
        let mut resp = (self.status, axum::Json(body)).into_response();
        resp.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        if let Some(s) = self.retry_after {
            resp.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(s));
        }
        resp
    }
}

impl From<DbError> for ApiError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound => Self::not_found(),
            DbError::NotAssessed => Self::new(StatusCode::NOT_FOUND, "not_assessed"),
            DbError::Conflict(c) => Self::new(StatusCode::CONFLICT, c),
            DbError::Forbidden(c) => Self::new(StatusCode::FORBIDDEN, c),
            DbError::Invalid { code, message } => {
                let field = message.split(':').next().unwrap_or("").trim().to_owned();
                let mut err = Self::new(StatusCode::UNPROCESSABLE_ENTITY, code);
                err.errors.push(FieldError {
                    field,
                    code: code.into(),
                    message,
                });
                err
            }
            other => Self::internal(&other),
        }
    }
}

/// Result alias.
pub type ApiResult<T> = Result<T, ApiError>;
