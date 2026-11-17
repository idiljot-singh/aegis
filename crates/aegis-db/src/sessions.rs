//! Browser sessions (ADR 0005, handoff C5). Only the SHA-256 of the cookie value is stored.

use std::time::Duration;

use chrono::{DateTime, Utc};
use secrecy::{ExposeSecret, SecretString};
use serde_json::json;
use uuid::Uuid;

use crate::audit::{self, AuditAction, Outcome, Target};
use crate::{Actor, DbError, TenantTx, UserId, random_token, sha256, trunc};

/// What `create_session` needs.
#[derive(Debug, Clone)]
pub struct NewSession {
    /// The user in this tenant.
    pub user_id: UserId,
    /// From the ID token; copied onto the user row.
    pub email: String,
    /// From the ID token; copied onto the user row (truncated to 200).
    pub display_name: String,
    /// Idle timeout (default 30 minutes).
    pub idle: Duration,
    /// Absolute lifetime (default 12 hours).
    pub max: Duration,
}

/// A created session. `cookie_value` and `csrf_token` are secrets: never log them.
#[derive(Debug)]
pub struct CreatedSession {
    /// Session ID.
    pub id: Uuid,
    /// Value for `__Host-aegis_session`.
    pub cookie_value: SecretString,
    /// CSRF token for `X-CSRF-Token`.
    pub csrf_token: SecretString,
    /// Absolute expiry.
    pub expires_at: DateTime<Utc>,
    /// Idle expiry.
    pub idle_expires_at: DateTime<Utc>,
}

/// Create a session, copy email and name to the user row, set `last_login_at`, audit `auth.login`.
pub async fn create_session(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    s: &NewSession,
) -> Result<CreatedSession, DbError> {
    let updated = sqlx::query(
        "UPDATE users SET email = $2, display_name = $3, last_login_at = now(), updated_at = now()
         WHERE id = $1",
    )
    .bind(s.user_id)
    .bind(trunc(&s.email, 320))
    .bind(trunc(&s.display_name, 200))
    .execute(tx.conn())
    .await?;
    if updated.rows_affected() != 1 {
        return Err(DbError::NotFound);
    }
    let cookie = random_token()?;
    let csrf = random_token()?;
    let id = Uuid::now_v7();
    let (expires_at, idle_expires_at): (DateTime<Utc>, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO sessions (id, user_id, token_hash, csrf_token, idle_expires_at, expires_at, ip, user_agent)
         VALUES ($1, $2, $3, $4, now() + make_interval(secs => $5), now() + make_interval(secs => $6), $7, $8)
         RETURNING expires_at, idle_expires_at",
    )
    .bind(id)
    .bind(s.user_id)
    .bind(&sha256(cookie.as_bytes())[..])
    .bind(&csrf)
    .bind(s.idle.as_secs_f64())
    .bind(s.max.as_secs_f64())
    .bind(actor.ip)
    .bind(actor.user_agent.as_deref().map(|u| trunc(u, 200)))
    .fetch_one(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::AuthLogin,
        Some(Target::new("session", id)),
        Outcome::Success,
        json!({}),
    )
    .await?;
    Ok(CreatedSession {
        id,
        cookie_value: cookie.into(),
        csrf_token: csrf.into(),
        expires_at,
        idle_expires_at,
    })
}

/// Extend the idle expiry, at most once per 60 seconds. Not audited (C9).
pub async fn touch_session(
    tx: &mut TenantTx<'_>,
    session_id: Uuid,
    idle: Duration,
) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE sessions SET last_seen_at = now(), idle_expires_at = now() + make_interval(secs => $2)
         WHERE id = $1 AND last_seen_at < now() - interval '60 seconds'",
    )
    .bind(session_id)
    .bind(idle.as_secs_f64())
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Delete a session (logout) and audit `auth.logout`.
pub async fn delete_session(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    session_id: Uuid,
) -> Result<(), DbError> {
    let r = sqlx::query("DELETE FROM sessions WHERE id = $1")
        .bind(session_id)
        .execute(tx.conn())
        .await?;
    if r.rows_affected() != 1 {
        return Err(DbError::NotFound);
    }
    audit::record(
        tx,
        actor,
        AuditAction::AuthLogout,
        Some(Target::new("session", session_id)),
        Outcome::Success,
        json!({}),
    )
    .await?;
    Ok(())
}

/// The SHA-256 the database stores for a cookie or token value.
pub fn secret_hash(value: &SecretString) -> [u8; 32] {
    sha256(value.expose_secret().as_bytes())
}
