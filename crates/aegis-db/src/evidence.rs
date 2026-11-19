//! Evidence for controls (handoff Part E, ADR 0024): links, and files that arrive already
//! encrypted from `aegis-api`. This module never sees plaintext and never opens a file.

use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::audit::{self, AuditAction, Outcome, Target};
use crate::{Actor, ActorKind, DbError, Page, PageReq, TenantTx, hex, trunc};

/// Live (not withdrawn) evidence items per control.
pub const MAX_LIVE_PER_CONTROL: i64 = 20;
/// File evidence per tenant that is not purged.
pub const MAX_TENANT_BYTES: i64 = 2 * 1024 * 1024 * 1024;
/// Largest file.
pub const MAX_FILE_BYTES: i32 = 10 * 1024 * 1024;
/// The stored content types (E2).
pub const CONTENT_TYPES: &[&str] = &[
    "application/pdf",
    "image/png",
    "image/jpeg",
    "text/plain",
    "text/csv",
    "application/json",
    "text/markdown",
];

/// An evidence item (A1). Never contains file content.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Evidence {
    pub id: Uuid,
    pub control_id: Uuid,
    pub kind: String,
    pub title: String,
    pub url: Option<String>,
    pub file_name: Option<String>,
    pub content_type: Option<String>,
    pub size_bytes: Option<i32>,
    pub sha256: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_token_id: Option<Uuid>,
    pub withdrawn_at: Option<DateTime<Utc>>,
    pub withdrawn_by_user_id: Option<Uuid>,
    pub withdraw_reason: Option<String>,
    pub purged: bool,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    control_id: Uuid,
    kind: String,
    title: String,
    url: Option<String>,
    file_name: Option<String>,
    content_type: Option<String>,
    size_bytes: Option<i32>,
    sha256: Option<Vec<u8>>,
    created_at: DateTime<Utc>,
    created_by_user_id: Option<Uuid>,
    created_by_token_id: Option<Uuid>,
    withdrawn_at: Option<DateTime<Utc>>,
    withdrawn_by_user_id: Option<Uuid>,
    withdraw_reason: Option<String>,
    purged: bool,
}

impl From<Row> for Evidence {
    fn from(r: Row) -> Self {
        Evidence {
            id: r.id,
            control_id: r.control_id,
            kind: r.kind,
            title: r.title,
            url: r.url,
            file_name: r.file_name,
            content_type: r.content_type,
            size_bytes: r.size_bytes,
            sha256: r.sha256.map(|h| hex(&h)),
            created_at: r.created_at,
            created_by_user_id: r.created_by_user_id,
            created_by_token_id: r.created_by_token_id,
            withdrawn_at: r.withdrawn_at,
            withdrawn_by_user_id: r.withdrawn_by_user_id,
            withdraw_reason: r.withdraw_reason,
            purged: r.purged,
        }
    }
}

const SELECT: &str = "SELECT id, control_id, kind, title, url, file_name, content_type, size_bytes,
       sha256, created_at, created_by_user_id, created_by_token_id, withdrawn_at,
       withdrawn_by_user_id, withdraw_reason, (purged_at IS NOT NULL) AS purged FROM evidence";

/// A file that is already encrypted (E3): AES-256-GCM, associated data `tenant_id || evidence_id`.
/// The caller picks `evidence_id` with [`new_evidence_id`] before sealing.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct SealedFile {
    pub evidence_id: Uuid,
    pub title: String,
    /// Final path segment, cleaned by the caller.
    pub file_name: String,
    pub content_type: String,
    /// Plaintext size, 1 byte to 10 MiB.
    pub size_bytes: i32,
    /// SHA-256 of the plaintext.
    pub sha256: [u8; 32],
    pub key_id: String,
    pub nonce: [u8; 12],
    /// Includes the 16-byte tag.
    pub ciphertext: Vec<u8>,
}

/// The encrypted bytes of a file evidence item.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct Blob {
    pub key_id: String,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

/// A fresh evidence ID, so the API can bind it into the encryption's associated data.
pub fn new_evidence_id() -> Uuid {
    Uuid::now_v7()
}

fn title_ok(t: &str) -> Result<(), DbError> {
    if t.trim().is_empty() || t.chars().count() > 200 {
        return Err(DbError::invalid(
            "validation_failed",
            "title: 1 to 200 characters",
        ));
    }
    Ok(())
}

fn person(actor: &Actor) -> Option<Uuid> {
    if actor.kind == ActorKind::User {
        actor.user_id.map(|u| u.0)
    } else {
        None
    }
}

/// Lock the control, check the quota and return nothing; shared by both add functions.
async fn lock_control_and_check_quota(
    tx: &mut TenantTx<'_>,
    control_id: Uuid,
) -> Result<(), DbError> {
    let _: Uuid = sqlx::query_scalar(
        "SELECT c.id FROM controls c
         JOIN assets s ON s.tenant_id = c.tenant_id AND s.id = c.asset_id AND s.deleted_at IS NULL
         WHERE c.id = $1 FOR UPDATE OF c",
    )
    .bind(control_id)
    .fetch_one(tx.conn())
    .await?;
    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM evidence WHERE control_id = $1 AND withdrawn_at IS NULL",
    )
    .bind(control_id)
    .fetch_one(tx.conn())
    .await?;
    if live >= MAX_LIVE_PER_CONTROL {
        return Err(DbError::Conflict("quota_exceeded"));
    }
    Ok(())
}

/// Add a link (E1). `url` must be `https://`, at most 2,048 characters, with no user-info part.
pub async fn add_link(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    control_id: Uuid,
    title: &str,
    url: &str,
) -> Result<Evidence, DbError> {
    title_ok(title)?;
    let authority = url
        .strip_prefix("https://")
        .map(|r| r.split(['/', '?', '#']).next().unwrap_or(""));
    if url.chars().count() > 2048 || authority.is_none_or(|a| a.is_empty() || a.contains('@')) {
        return Err(DbError::invalid(
            "validation_failed",
            "url: https only, at most 2048 characters, no user-info",
        ));
    }
    lock_control_and_check_quota(tx, control_id).await?;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO evidence (id, control_id, kind, title, url, created_by_user_id, created_by_token_id)
         VALUES ($1, $2, 'link', $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(control_id)
    .bind(title)
    .bind(url)
    .bind(person(actor))
    .bind(actor.token_id.map(|t| t.0))
    .execute(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::EvidenceUpload,
        Some(Target::new("evidence", id)),
        Outcome::Success,
        json!({ "control_id": control_id, "evidence_id": id, "kind": "link" }),
    )
    .await?;
    get_evidence(tx, id).await
}

/// Store an encrypted file (E2 step 5): quota checks under a lock on the tenant row, then the
/// `evidence` and `evidence_blobs` rows and the audit entry `evidence.upload`.
pub async fn add_file(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    control_id: Uuid,
    f: &SealedFile,
) -> Result<Evidence, DbError> {
    title_ok(&f.title)?;
    if f.file_name.is_empty()
        || f.file_name.chars().count() > 255
        || !CONTENT_TYPES.contains(&f.content_type.as_str())
        || !(1..=MAX_FILE_BYTES).contains(&f.size_bytes)
        || f.ciphertext.len() < 17
    {
        return Err(DbError::invalid(
            "validation_failed",
            "file: name, type or size out of range",
        ));
    }
    lock_control_and_check_quota(tx, control_id).await?;
    // Two uploads cannot both pass the tenant quota.
    let _: uuid::Uuid = sqlx::query_scalar("SELECT id FROM tenants FOR UPDATE")
        .fetch_one(tx.conn())
        .await?;
    let used: i64 = sqlx::query_scalar(
        "SELECT coalesce(sum(size_bytes), 0)::bigint FROM evidence WHERE kind = 'file' AND purged_at IS NULL",
    )
    .fetch_one(tx.conn())
    .await?;
    if used + i64::from(f.size_bytes) > MAX_TENANT_BYTES {
        return Err(DbError::Conflict("quota_exceeded"));
    }
    sqlx::query(
        "INSERT INTO evidence (id, control_id, kind, title, file_name, content_type, size_bytes, sha256,
                               created_by_user_id, created_by_token_id)
         VALUES ($1, $2, 'file', $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(f.evidence_id)
    .bind(control_id)
    .bind(&f.title)
    .bind(&f.file_name)
    .bind(&f.content_type)
    .bind(f.size_bytes)
    .bind(&f.sha256[..])
    .bind(person(actor))
    .bind(actor.token_id.map(|t| t.0))
    .execute(tx.conn())
    .await?;
    sqlx::query(
        "INSERT INTO evidence_blobs (evidence_id, key_id, nonce, ciphertext) VALUES ($1, $2, $3, $4)",
    )
    .bind(f.evidence_id)
    .bind(&f.key_id)
    .bind(&f.nonce[..])
    .bind(&f.ciphertext)
    .execute(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::EvidenceUpload,
        Some(Target::new("evidence", f.evidence_id)),
        Outcome::Success,
        json!({
            "control_id": control_id, "evidence_id": f.evidence_id, "kind": "file",
            "content_type": f.content_type, "size_bytes": f.size_bytes, "sha256": hex(&f.sha256),
            "file_name": trunc(&f.file_name, 200),
        }),
    )
    .await?;
    get_evidence(tx, f.evidence_id).await
}

/// One evidence item (metadata only).
pub async fn get_evidence(tx: &mut TenantTx<'_>, id: Uuid) -> Result<Evidence, DbError> {
    let r: Row = sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} WHERE id = $1")))
        .bind(id)
        .fetch_one(tx.conn())
        .await?;
    Ok(r.into())
}

/// Evidence of a control, oldest first; withdrawn items only with `include_withdrawn`.
pub async fn list_evidence(
    tx: &mut TenantTx<'_>,
    control_id: Uuid,
    include_withdrawn: bool,
    page: PageReq,
) -> Result<Page<Evidence>, DbError> {
    let exists: i64 = sqlx::query_scalar("SELECT count(*) FROM controls WHERE id = $1")
        .bind(control_id)
        .fetch_one(tx.conn())
        .await?;
    if exists == 0 {
        return Err(DbError::NotFound);
    }
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE control_id = $1 AND ($2 OR withdrawn_at IS NULL)
           AND ($3::uuid IS NULL OR (created_at, id) > (SELECT created_at, id FROM evidence WHERE id = $3))
         ORDER BY created_at, id LIMIT $4"
    )))
    .bind(control_id)
    .bind(include_withdrawn)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<Evidence> = rows.into_iter().map(Into::into).collect();
    Ok(Page::from_rows(rows, page, |e| e.id))
}

/// The encrypted file of an evidence item. `NotFound` for links and purged files. Withdrawn but
/// not purged files stay readable (history).
pub async fn get_content(tx: &mut TenantTx<'_>, id: Uuid) -> Result<(Evidence, Blob), DbError> {
    let ev = get_evidence(tx, id).await?;
    if ev.kind != "file" || ev.purged {
        return Err(DbError::NotFound);
    }
    let (key_id, nonce, ciphertext): (String, Vec<u8>, Vec<u8>) = sqlx::query_as(
        "SELECT key_id, nonce, ciphertext FROM evidence_blobs WHERE evidence_id = $1",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    Ok((
        ev,
        Blob {
            key_id,
            nonce,
            ciphertext,
        },
    ))
}

/// Audit `evidence.download`; the API calls it in its own short transaction once the body is ready.
pub async fn record_download(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    ev: &Evidence,
) -> Result<(), DbError> {
    audit::record(
        tx,
        actor,
        AuditAction::EvidenceDownload,
        Some(Target::new("evidence", ev.id)),
        Outcome::Success,
        json!({ "control_id": ev.control_id, "evidence_id": ev.id }),
    )
    .await?;
    Ok(())
}

/// Withdraw an item (E5, K3 rule 7); audit `evidence.withdraw`.
pub async fn withdraw(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    reason: &str,
) -> Result<Evidence, DbError> {
    let n = reason.chars().count();
    if !(10..=500).contains(&n) {
        return Err(DbError::invalid(
            "validation_failed",
            "reason: 10 to 500 characters",
        ));
    }
    let (control_id, withdrawn_at, status): (Uuid, Option<DateTime<Utc>>, String) = sqlx::query_as(
        "SELECT e.control_id, e.withdrawn_at, c.status FROM evidence e
         JOIN controls c ON c.tenant_id = e.tenant_id AND c.id = e.control_id
         WHERE e.id = $1 FOR UPDATE OF c, e",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    if withdrawn_at.is_some() {
        return Err(DbError::Conflict("already_withdrawn"));
    }
    if matches!(status.as_str(), "implemented" | "verified") {
        let live: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM evidence WHERE control_id = $1 AND withdrawn_at IS NULL",
        )
        .bind(control_id)
        .fetch_one(tx.conn())
        .await?;
        if live <= 1 {
            return Err(DbError::Conflict("evidence_required"));
        }
    }
    sqlx::query(
        "UPDATE evidence SET withdrawn_at = now(), withdrawn_by_user_id = $2, withdraw_reason = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(person(actor))
    .bind(reason)
    .execute(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::EvidenceWithdraw,
        Some(Target::new("evidence", id)),
        Outcome::Success,
        json!({ "control_id": control_id, "evidence_id": id }),
    )
    .await?;
    get_evidence(tx, id).await
}

/// Delete the encrypted file of a withdrawn item and mark it purged (E5); metadata stays.
/// `NotFound` for links and already purged files, `not_withdrawn` otherwise.
pub async fn purge(tx: &mut TenantTx<'_>, actor: &Actor, id: Uuid) -> Result<(), DbError> {
    let (kind, control_id, withdrawn_at, purged_at): (
        String,
        Uuid,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
    ) = sqlx::query_as(
        "SELECT kind, control_id, withdrawn_at, purged_at FROM evidence WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    if kind != "file" || purged_at.is_some() {
        return Err(DbError::NotFound);
    }
    if withdrawn_at.is_none() {
        return Err(DbError::Conflict("not_withdrawn"));
    }
    sqlx::query("DELETE FROM evidence_blobs WHERE evidence_id = $1")
        .bind(id)
        .execute(tx.conn())
        .await?;
    sqlx::query("UPDATE evidence SET purged_at = now() WHERE id = $1")
        .bind(id)
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::EvidencePurge,
        Some(Target::new("evidence", id)),
        Outcome::Success,
        json!({ "control_id": control_id, "evidence_id": id }),
    )
    .await?;
    Ok(())
}
