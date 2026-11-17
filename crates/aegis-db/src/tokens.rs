//! API tokens (ADR 0005). Stored as the SHA-256 of the full token string; shown once.

use chrono::{DateTime, Utc};
use secrecy::SecretString;
use serde_json::json;
use uuid::Uuid;

use crate::audit::{self, AuditAction, Outcome, Target};
use crate::authz::{Role, Scope, role_allows, scope_permission};
use crate::{Actor, DbError, Page, PageReq, TenantTx, TokenId, UserId, random_token, sha256};

const MAX_LIVE_TOKENS_PER_USER: i64 = 50;
/// Every token starts with this.
pub const TOKEN_PREFIX: &str = "aegis_pat_";

/// Token owner as shown with a token.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct TokenOwner {
    pub id: UserId,
    pub display_name: String,
}

/// A token, without its secret.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Token {
    pub id: TokenId,
    pub name: String,
    pub display_prefix: String,
    pub scopes: Vec<Scope>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub owner: TokenOwner,
}

#[derive(sqlx::FromRow)]
struct TokenRow {
    id: TokenId,
    name: String,
    display_prefix: String,
    scopes: Vec<String>,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    last_used_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
    owner_id: UserId,
    owner_name: String,
}

impl From<TokenRow> for Token {
    fn from(r: TokenRow) -> Self {
        Token {
            id: r.id,
            name: r.name,
            display_prefix: r.display_prefix,
            scopes: r.scopes.iter().filter_map(|s| Scope::parse(s)).collect(),
            created_at: r.created_at,
            expires_at: r.expires_at,
            last_used_at: r.last_used_at,
            revoked_at: r.revoked_at,
            owner: TokenOwner {
                id: r.owner_id,
                display_name: r.owner_name,
            },
        }
    }
}

/// A new token request. `owner` is the signed-in caller; `owner_role` their current role.
#[derive(Debug, Clone)]
pub struct NewToken {
    /// The caller.
    pub owner: UserId,
    /// The caller's role, to refuse scopes it does not grant.
    pub owner_role: Role,
    /// 1 to 100 characters.
    pub name: String,
    /// 1 to 11 scopes, no duplicates.
    pub scopes: Vec<Scope>,
    /// 1 to 365.
    pub expires_in_days: u32,
}

/// Create a token; returns it with its secret (shown once). Audit `token.create`.
pub async fn create_token(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    t: &NewToken,
) -> Result<(Token, SecretString), DbError> {
    if !(1..=365).contains(&t.expires_in_days) {
        return Err(DbError::invalid(
            "validation_failed",
            "expires_in_days must be 1 to 365",
        ));
    }
    let mut scopes: Vec<Scope> = t.scopes.clone();
    scopes.sort();
    scopes.dedup();
    if scopes.is_empty() || scopes.len() != t.scopes.len() {
        return Err(DbError::invalid(
            "validation_failed",
            "scopes must be 1 to 11 distinct values",
        ));
    }
    if let Some(s) = scopes
        .iter()
        .find(|s| !role_allows(t.owner_role, scope_permission(**s)))
    {
        return Err(DbError::invalid("scope_not_allowed", s.as_str()));
    }
    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM api_tokens WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(t.owner)
    .fetch_one(tx.conn())
    .await?;
    if live >= MAX_LIVE_TOKENS_PER_USER {
        return Err(DbError::Conflict("quota_exceeded"));
    }
    let body = random_token()?;
    let secret = format!("{TOKEN_PREFIX}{body}");
    let id = TokenId(Uuid::now_v7());
    let scope_strs: Vec<&str> = scopes.iter().map(|s| s.as_str()).collect();
    sqlx::query(
        "INSERT INTO api_tokens (id, user_id, name, token_hash, display_prefix, scopes, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6, now() + make_interval(days => $7))",
    )
    .bind(id)
    .bind(t.owner)
    .bind(&t.name)
    .bind(&sha256(secret.as_bytes())[..])
    .bind(body.chars().take(8).collect::<String>())
    .bind(&scope_strs)
    .bind(i32::try_from(t.expires_in_days).unwrap_or(90))
    .execute(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::TokenCreate,
        Some(Target::new("api_token", id)),
        Outcome::Success,
        json!({ "name": t.name, "scopes": scope_strs, "expires_in_days": t.expires_in_days }),
    )
    .await?;
    let token = get_token(tx, id).await?;
    Ok((token, secret.into()))
}

async fn get_token(tx: &mut TenantTx<'_>, id: TokenId) -> Result<Token, DbError> {
    let r: TokenRow = sqlx::query_as(
        "SELECT t.id, t.name, t.display_prefix, t.scopes, t.created_at, t.expires_at, t.last_used_at,
                t.revoked_at, u.id AS owner_id, u.display_name AS owner_name
         FROM api_tokens t JOIN users u ON u.tenant_id = t.tenant_id AND u.id = t.user_id
         WHERE t.id = $1",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    Ok(r.into())
}

async fn list(
    tx: &mut TenantTx<'_>,
    user: Option<UserId>,
    page: PageReq,
) -> Result<Page<Token>, DbError> {
    let rows: Vec<TokenRow> = sqlx::query_as(
        "SELECT t.id, t.name, t.display_prefix, t.scopes, t.created_at, t.expires_at, t.last_used_at,
                t.revoked_at, u.id AS owner_id, u.display_name AS owner_name
         FROM api_tokens t JOIN users u ON u.tenant_id = t.tenant_id AND u.id = t.user_id
         WHERE ($1::uuid IS NULL OR t.user_id = $1)
           AND ($2::uuid IS NULL OR (t.created_at, t.id) < (SELECT created_at, id FROM api_tokens WHERE id = $2))
         ORDER BY t.created_at DESC, t.id DESC LIMIT $3",
    )
    .bind(user)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<Token> = rows.into_iter().map(Token::from).collect();
    Ok(Page::from_rows(rows, page, |t| t.id.0))
}

/// The caller's own tokens, newest first.
pub async fn list_own_tokens(
    tx: &mut TenantTx<'_>,
    user: UserId,
    page: PageReq,
) -> Result<Page<Token>, DbError> {
    list(tx, Some(user), page).await
}

/// Every token in the tenant (admins), optionally for one user.
pub async fn list_all_tokens(
    tx: &mut TenantTx<'_>,
    user: Option<UserId>,
    page: PageReq,
) -> Result<Page<Token>, DbError> {
    list(tx, user, page).await
}

/// Revoke a token. `only_owner` restricts to the caller's own tokens (another user's is 404).
/// Audit `token.revoke`; revoking an already revoked token changes nothing and records nothing.
pub async fn revoke_token(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: TokenId,
    only_owner: Option<UserId>,
) -> Result<(), DbError> {
    let revoked: Option<Option<DateTime<Utc>>> = sqlx::query_scalar(
        "SELECT revoked_at FROM api_tokens WHERE id = $1 AND ($2::uuid IS NULL OR user_id = $2) FOR UPDATE",
    )
    .bind(id)
    .bind(only_owner)
    .fetch_optional(tx.conn())
    .await?;
    match revoked {
        None => return Err(DbError::NotFound),
        Some(Some(_)) => return Ok(()),
        Some(None) => {}
    }
    sqlx::query("UPDATE api_tokens SET revoked_at = now(), revoked_by = $2 WHERE id = $1")
        .bind(id)
        .bind(actor.user_id)
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::TokenRevoke,
        Some(Target::new("api_token", id)),
        Outcome::Success,
        json!({}),
    )
    .await?;
    Ok(())
}

/// Record use, at most once per 60 seconds. Not audited (C9).
pub async fn touch_token(tx: &mut TenantTx<'_>, id: TokenId) -> Result<(), DbError> {
    sqlx::query(
        "UPDATE api_tokens SET last_used_at = now()
         WHERE id = $1 AND (last_used_at IS NULL OR last_used_at < now() - interval '60 seconds')",
    )
    .bind(id)
    .execute(tx.conn())
    .await?;
    Ok(())
}
