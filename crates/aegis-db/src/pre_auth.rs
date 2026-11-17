//! Work done before the tenant is known: the `login_attempts` table and the `SECURITY DEFINER`
//! lookups (handoff B8). Each call is its own short transaction.

use std::net::IpAddr;
use std::time::Duration;

use chrono::{DateTime, Utc};
use secrecy::{ExposeSecret, SecretString};
use sqlx::PgPool;
use uuid::Uuid;

use crate::authz::{Role, Scope};
use crate::{DbError, TenantId, TokenId, UserId, trunc};

/// Handle for pre-sign-in work. Get it from [`crate::Db::pre_auth`].
#[derive(Debug, Clone, Copy)]
pub struct PreAuth<'a> {
    pub(crate) pool: &'a PgPool,
}

/// A new sign-in attempt. The caller generates the random values.
#[derive(Debug)]
pub struct NewLoginAttempt {
    /// SHA-256 of the login cookie value.
    pub id_hash: [u8; 32],
    /// 43 characters.
    pub state: SecretString,
    /// 43 characters.
    pub nonce: SecretString,
    /// 43 to 128 characters.
    pub pkce_verifier: SecretString,
    /// Already checked by the caller (C5); at most 512 characters.
    pub return_to: String,
    /// At most 15 minutes.
    pub ttl: Duration,
}

/// A stored, unexpired sign-in attempt.
#[derive(Debug)]
#[allow(missing_docs)]
pub struct LoginAttempt {
    pub state: SecretString,
    pub nonce: SecretString,
    pub pkce_verifier: SecretString,
    pub return_to: String,
    pub oidc_issuer: Option<String>,
    pub oidc_subject: Option<String>,
    pub email: Option<String>,
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// Result of [`PreAuth::auth_session`].
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct SessionAuth {
    pub session_id: Uuid,
    pub tenant_id: TenantId,
    pub user_id: UserId,
    pub role: Role,
    pub csrf_token: SecretString,
    pub expires_at: DateTime<Utc>,
    pub idle_expires_at: DateTime<Utc>,
}

/// Result of [`PreAuth::auth_api_token`].
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct TokenAuth {
    pub token_id: TokenId,
    pub tenant_id: TenantId,
    pub user_id: UserId,
    pub role: Role,
    pub scopes: Vec<Scope>,
    pub expires_at: DateTime<Utc>,
}

/// One tenant a person belongs to.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Membership {
    pub tenant_id: TenantId,
    pub tenant_name: String,
    pub user_id: UserId,
    pub role: Role,
}

/// Identity from a validated ID token.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct Identity {
    pub issuer: String,
    pub subject: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub display_name: Option<String>,
}

/// Request context for the functions that write audit rows.
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct RequestInfo {
    pub request_id: Option<Uuid>,
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
}

/// Why a sign-in was refused (anything else is stored as `other`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DeniedReason {
    NoMembership,
    EmailNotVerified,
    IdpError,
    InvalidResponse,
}

impl DeniedReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::NoMembership => "no_membership",
            Self::EmailNotVerified => "email_not_verified",
            Self::IdpError => "idp_error",
            Self::InvalidResponse => "invalid_response",
        }
    }
}

fn len_ok(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.chars().count())
}

fn identity_ok(issuer: &str, subject: &str) -> bool {
    len_ok(issuer, 1, 2048) && len_ok(subject, 1, 255)
}

fn parse_role(s: &str) -> Result<Role, DbError> {
    Role::parse(s).ok_or_else(|| DbError::Internal("unknown role in database".into()))
}

impl PreAuth<'_> {
    /// Insert an attempt; also deletes expired attempts in the same transaction (B13).
    pub async fn create_login_attempt(&self, a: &NewLoginAttempt) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM login_attempts WHERE expires_at <= now()")
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO login_attempts (id_hash, state, nonce, pkce_verifier, return_to, expires_at)
             VALUES ($1, $2, $3, $4, $5, now() + make_interval(secs => $6))",
        )
        .bind(&a.id_hash[..])
        .bind(a.state.expose_secret())
        .bind(a.nonce.expose_secret())
        .bind(a.pkce_verifier.expose_secret())
        .bind(&a.return_to)
        .bind(a.ttl.as_secs_f64())
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// An unexpired attempt by cookie hash.
    pub async fn get_login_attempt(
        &self,
        id_hash: &[u8; 32],
    ) -> Result<Option<LoginAttempt>, DbError> {
        let row: Option<(
            String,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            DateTime<Utc>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT state, nonce, pkce_verifier, return_to, oidc_issuer, oidc_subject, email,
                    display_name, created_at, expires_at
             FROM login_attempts WHERE id_hash = $1 AND expires_at > now()",
        )
        .bind(&id_hash[..])
        .fetch_optional(self.pool)
        .await?;
        Ok(row.map(|r| LoginAttempt {
            state: r.0.into(),
            nonce: r.1.into(),
            pkce_verifier: r.2.into(),
            return_to: r.3,
            oidc_issuer: r.4,
            oidc_subject: r.5,
            email: r.6,
            display_name: r.7,
            created_at: r.8,
            expires_at: r.9,
        }))
    }

    /// Store the identity for the tenant picker and shorten the expiry to `ttl` (never past the
    /// 15-minute limit). Returns false when the attempt is gone or expired.
    pub async fn set_login_identity(
        &self,
        id_hash: &[u8; 32],
        who: &Identity,
        ttl: Duration,
    ) -> Result<bool, DbError> {
        if !identity_ok(&who.issuer, &who.subject) {
            return Ok(false);
        }
        let r = sqlx::query(
            "UPDATE login_attempts
             SET oidc_issuer = $2, oidc_subject = $3, email = $4, display_name = $5,
                 expires_at = least(now() + make_interval(secs => $6), created_at + interval '15 minutes')
             WHERE id_hash = $1 AND expires_at > now()",
        )
        .bind(&id_hash[..])
        .bind(&who.issuer)
        .bind(&who.subject)
        .bind(who.email.as_deref().map(|e| trunc(e, 320)))
        .bind(who.display_name.as_deref().map(|n| trunc(n, 200)))
        .bind(ttl.as_secs_f64())
        .execute(self.pool)
        .await?;
        Ok(r.rows_affected() == 1)
    }

    /// Delete one attempt.
    pub async fn delete_login_attempt(&self, id_hash: &[u8; 32]) -> Result<(), DbError> {
        sqlx::query("DELETE FROM login_attempts WHERE id_hash = $1")
            .bind(&id_hash[..])
            .execute(self.pool)
            .await?;
        Ok(())
    }

    /// Delete expired attempts; returns how many.
    pub async fn delete_expired_login_attempts(&self) -> Result<u64, DbError> {
        let r = sqlx::query("DELETE FROM login_attempts WHERE expires_at <= now()")
            .execute(self.pool)
            .await?;
        Ok(r.rows_affected())
    }

    /// `aegis_auth_session`: a live session by cookie hash.
    pub async fn auth_session(
        &self,
        token_hash: &[u8; 32],
    ) -> Result<Option<SessionAuth>, DbError> {
        let row: Option<(
            Uuid,
            Uuid,
            Uuid,
            String,
            String,
            DateTime<Utc>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT session_id, tenant_id, user_id, role, csrf_token, expires_at, idle_expires_at
                 FROM aegis_auth_session($1)",
        )
        .bind(&token_hash[..])
        .fetch_optional(self.pool)
        .await?;
        row.map(|r| {
            Ok(SessionAuth {
                session_id: r.0,
                tenant_id: TenantId(r.1),
                user_id: UserId(r.2),
                role: parse_role(&r.3)?,
                csrf_token: r.4.into(),
                expires_at: r.5,
                idle_expires_at: r.6,
            })
        })
        .transpose()
    }

    /// `aegis_auth_api_token`: a live token by hash of the full token string.
    pub async fn auth_api_token(
        &self,
        token_hash: &[u8; 32],
    ) -> Result<Option<TokenAuth>, DbError> {
        let row: Option<(Uuid, Uuid, Uuid, String, Vec<String>, DateTime<Utc>)> = sqlx::query_as(
            "SELECT token_id, tenant_id, user_id, role, scopes, expires_at FROM aegis_auth_api_token($1)",
        )
        .bind(&token_hash[..])
        .fetch_optional(self.pool)
        .await?;
        row.map(|r| {
            Ok(TokenAuth {
                token_id: TokenId(r.0),
                tenant_id: TenantId(r.1),
                user_id: UserId(r.2),
                role: parse_role(&r.3)?,
                scopes: r.4.iter().filter_map(|s| Scope::parse(s)).collect(),
                expires_at: r.5,
            })
        })
        .transpose()
    }

    /// `aegis_memberships_for_subject`, ordered by tenant name.
    pub async fn memberships_for_subject(
        &self,
        issuer: &str,
        subject: &str,
    ) -> Result<Vec<Membership>, DbError> {
        if !identity_ok(issuer, subject) {
            return Ok(Vec::new());
        }
        let rows: Vec<(Uuid, String, Uuid, String)> = sqlx::query_as(
            "SELECT tenant_id, tenant_name, user_id, role FROM aegis_memberships_for_subject($1, $2)",
        )
        .bind(issuer)
        .bind(subject)
        .fetch_all(self.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                Ok(Membership {
                    tenant_id: TenantId(r.0),
                    tenant_name: r.1,
                    user_id: UserId(r.2),
                    role: parse_role(&r.3)?,
                })
            })
            .collect()
    }

    /// `aegis_accept_invitations` (ADR 0018). Returns how many invitations were accepted.
    pub async fn accept_invitations(
        &self,
        who: &Identity,
        req: &RequestInfo,
    ) -> Result<i32, DbError> {
        let email_ok = who.email.as_deref().is_some_and(|e| len_ok(e, 3, 320));
        if !who.email_verified || !email_ok || !identity_ok(&who.issuer, &who.subject) {
            return Ok(0);
        }
        let n: i32 =
            sqlx::query_scalar("SELECT aegis_accept_invitations($1, $2, $3, $4, $5, $6, $7, $8)")
                .bind(&who.issuer)
                .bind(&who.subject)
                .bind(&who.email)
                .bind(who.email_verified)
                .bind(who.display_name.as_deref().map(|n| trunc(n, 200)))
                .bind(req.request_id)
                .bind(req.ip)
                .bind(req.user_agent.as_deref().map(|u| trunc(u, 200)))
                .fetch_one(self.pool)
                .await?;
        Ok(n)
    }

    /// `aegis_record_login_denied`: an `auth.login_denied` row that belongs to no tenant.
    pub async fn record_login_denied(
        &self,
        issuer: &str,
        subject: &str,
        email: Option<&str>,
        reason: DeniedReason,
        req: &RequestInfo,
    ) -> Result<(), DbError> {
        sqlx::query("SELECT aegis_record_login_denied($1, $2, $3, $4, $5, $6, $7)")
            .bind(trunc(issuer, 300))
            .bind(trunc(subject, 255))
            .bind(email.map(|e| trunc(e, 320)))
            .bind(reason.as_str())
            .bind(req.request_id)
            .bind(req.ip)
            .bind(req.user_agent.as_deref().map(|u| trunc(u, 200)))
            .execute(self.pool)
            .await?;
        Ok(())
    }
}
