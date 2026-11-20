//! The one error type of this crate (ADR 0013). sqlx errors are wrapped, never exposed.

/// What went wrong. `code()` gives the stable string the API puts in Problem Details.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    /// The row does not exist, belongs to another tenant, or is soft-deleted.
    #[error("not found")]
    NotFound,
    /// The asset has no assessment yet.
    #[error("not assessed")]
    NotAssessed,
    /// A business rule refused the change: `last_admin`, `already_member`, `invitation_exists`,
    /// `quota_exceeded`, `link_exists`, `not_open`.
    #[error("conflict: {0}")]
    Conflict(&'static str),
    /// The caller may not do this (`person_required`, `forbidden`).
    #[error("forbidden: {0}")]
    Forbidden(&'static str),
    /// Input failed validation. `code` is `validation_failed`, `link_not_allowed` or
    /// `scope_not_allowed`; `message` never contains secrets.
    #[error("{code}: {message}")]
    Invalid {
        /// Stable code.
        code: &'static str,
        /// Human-readable detail (field names and limits, not values).
        message: String,
    },
    /// The connecting role is not safe to run a server with.
    #[error("unsafe database role: {0}")]
    UnsafeRole(&'static str),
    /// `migrate` refused to continue.
    #[error("migration: {0}")]
    Migration(String),
    /// The engine rejected stored data, or another invariant broke. Logged, sent as `internal`.
    #[error("internal: {0}")]
    Internal(String),
    /// PostgreSQL or the driver failed. `sqlstate` is the five-character SQLSTATE when known.
    #[error("database error {sqlstate:?}: {message}")]
    Database {
        /// SQLSTATE, for example `42501` (insufficient privilege).
        sqlstate: Option<String>,
        /// Constraint name, when the error names one.
        constraint: Option<String>,
        /// The server's message (no DETAIL, which can quote row values).
        message: String,
    },
}

impl DbError {
    /// The stable API code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::NotAssessed => "not_assessed",
            Self::Conflict(c) | Self::Forbidden(c) => c,
            Self::Invalid { code, .. } => code,
            _ => "internal",
        }
    }

    pub(crate) fn invalid(code: &'static str, message: impl Into<String>) -> Self {
        Self::Invalid {
            code,
            message: message.into(),
        }
    }
}

impl From<sqlx::Error> for DbError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => Self::NotFound,
            sqlx::Error::Database(d) => Self::Database {
                sqlstate: d.code().map(|c| c.into_owned()),
                constraint: d.constraint().map(str::to_owned),
                message: d.message().chars().take(300).collect(),
            },
            other => Self::Database {
                sqlstate: None,
                constraint: None,
                message: other.to_string().chars().take(300).collect(),
            },
        }
    }
}

impl From<sqlx::migrate::MigrateError> for DbError {
    fn from(e: sqlx::migrate::MigrateError) -> Self {
        Self::Migration(e.to_string())
    }
}

/// Map a unique violation on `constraint` to a conflict code; pass everything else through.
pub(crate) fn unique_to(e: sqlx::Error, constraint: &str, code: &'static str) -> DbError {
    let e = DbError::from(e);
    match &e {
        DbError::Database {
            sqlstate: Some(s),
            constraint: Some(c),
            ..
        } if s == "23505" && c == constraint => DbError::Conflict(code),
        _ => e,
    }
}
