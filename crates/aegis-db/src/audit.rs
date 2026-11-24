//! The append-only audit log (ADR 0013). Entries are written in the same transaction as the
//! change they record. Details never contain secrets, token values, cookies or file contents.

use std::net::IpAddr;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{Actor, ActorKind, Db, DbError, Page, PageReq, TenantId, TenantTx, trunc};

/// The phase 1 action catalogue (handoff C9). Renaming a value is not allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum AuditAction {
    AuthLogin,
    AuthLoginDenied,
    AuthLogout,
    AuthzDenied,
    TenantCreate,
    TenantUpdate,
    MemberInvite,
    MemberInviteRevoke,
    MemberJoin,
    MemberRoleChange,
    MemberRemove,
    TokenCreate,
    TokenRevoke,
    AssetCreate,
    AssetUpdate,
    AssetDelete,
    AssetLinkCreate,
    AssetLinkDelete,
    AssessmentRun,
    AssetConfirm,
    ControlUpdate,
    EvidenceUpload,
    EvidenceDownload,
    EvidenceWithdraw,
    EvidencePurge,
    RiskRequest,
    RiskApprove,
    RiskReject,
    RiskRevoke,
    /// Reserved for the phase 4 worker.
    RiskExpire,
    ReportExport,
    AuditExport,
    ImportCreate,
    ImportDecide,
}

impl AuditAction {
    /// The stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AuthLogin => "auth.login",
            Self::AuthLoginDenied => "auth.login_denied",
            Self::AuthLogout => "auth.logout",
            Self::AuthzDenied => "authz.denied",
            Self::TenantCreate => "tenant.create",
            Self::TenantUpdate => "tenant.update",
            Self::MemberInvite => "member.invite",
            Self::MemberInviteRevoke => "member.invite_revoke",
            Self::MemberJoin => "member.join",
            Self::MemberRoleChange => "member.role_change",
            Self::MemberRemove => "member.remove",
            Self::TokenCreate => "token.create",
            Self::TokenRevoke => "token.revoke",
            Self::AssetCreate => "asset.create",
            Self::AssetUpdate => "asset.update",
            Self::AssetDelete => "asset.delete",
            Self::AssetLinkCreate => "asset_link.create",
            Self::AssetLinkDelete => "asset_link.delete",
            Self::AssessmentRun => "assessment.run",
            Self::AssetConfirm => "asset.confirm",
            Self::ControlUpdate => "control.update",
            Self::EvidenceUpload => "evidence.upload",
            Self::EvidenceDownload => "evidence.download",
            Self::EvidenceWithdraw => "evidence.withdraw",
            Self::EvidencePurge => "evidence.purge",
            Self::RiskRequest => "risk.request",
            Self::RiskApprove => "risk.approve",
            Self::RiskReject => "risk.reject",
            Self::RiskRevoke => "risk.revoke",
            Self::RiskExpire => "risk.expire",
            Self::ReportExport => "report.export",
            Self::AuditExport => "audit.export",
            Self::ImportCreate => "import.create",
            Self::ImportDecide => "import.decide",
        }
    }
}

/// How the action ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Done.
    Success,
    /// Refused.
    Denied,
    /// Tried and failed.
    Failed,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Denied => "denied",
            Self::Failed => "failed",
        }
    }
}

/// What the action was about.
#[derive(Debug, Clone)]
pub struct Target {
    /// For example `asset`, `user`, `invitation`.
    pub kind: &'static str,
    /// The ID as text.
    pub id: String,
}

impl Target {
    /// Build a target.
    pub fn new(kind: &'static str, id: impl ToString) -> Self {
        Self {
            kind,
            id: id.to_string(),
        }
    }
}

/// Write one entry in `tx`. If `tx` rolls back, so does the entry.
pub async fn record(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    action: AuditAction,
    target: Option<Target>,
    outcome: Outcome,
    details: Value,
) -> Result<Uuid, DbError> {
    let tenant = tx.tenant();
    insert(tx.conn(), tenant, actor, action, target, outcome, details).await
}

/// Shared by `record` and the owner's `create_tenant`.
pub(crate) async fn insert(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: &Actor,
    action: AuditAction,
    target: Option<Target>,
    outcome: Outcome,
    details: Value,
) -> Result<Uuid, DbError> {
    let id = Uuid::now_v7();
    let actor_type = match actor.kind {
        ActorKind::User => "user",
        ActorKind::ApiToken => "api_token",
        ActorKind::System => "system",
    };
    let (tk, tid) = match target {
        Some(t) => (Some(t.kind), Some(trunc(&t.id, 100))),
        None => (None, None),
    };
    sqlx::query(
        "INSERT INTO audit_log (id, tenant_id, actor_type, actor_id, token_id, action, target_type,
                                target_id, outcome, request_id, ip, user_agent, details)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(id)
    .bind(tenant)
    .bind(actor_type)
    .bind(actor.user_id)
    .bind(actor.token_id)
    .bind(action.as_str())
    .bind(tk)
    .bind(tid)
    .bind(outcome.as_str())
    .bind(actor.request_id)
    .bind(actor.ip)
    .bind(actor.user_agent.as_deref().map(|u| trunc(u, 200)))
    .bind(details)
    .execute(conn)
    .await?;
    Ok(id)
}

/// Record `authz.denied` in its own short transaction (the request's own one is rolled back).
pub async fn record_denied(
    db: &Db,
    tenant: TenantId,
    actor: &Actor,
    target: Option<Target>,
    details: Value,
) -> Result<Uuid, DbError> {
    let mut tx = db.begin_tenant(tenant).await?;
    let id = record(
        &mut tx,
        actor,
        AuditAction::AuthzDenied,
        target,
        Outcome::Denied,
        details,
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// One audit entry as the API returns it.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct AuditEntry {
    pub id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub actor_type: String,
    pub actor_id: Option<Uuid>,
    pub token_id: Option<Uuid>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub outcome: String,
    pub request_id: Option<Uuid>,
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub details: Value,
}

/// Filters for [`list`]. All optional.
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct AuditFilter {
    pub action: Option<String>,
    pub actor_id: Option<Uuid>,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub outcome: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

/// Newest first.
pub async fn list(
    tx: &mut TenantTx<'_>,
    f: &AuditFilter,
    page: PageReq,
) -> Result<Page<AuditEntry>, DbError> {
    let rows: Vec<AuditEntry> = sqlx::query_as(
        "SELECT id, occurred_at, actor_type, actor_id, token_id, action, target_type, target_id,
                outcome, request_id, ip, user_agent, details
         FROM audit_log
         WHERE ($1::text IS NULL OR action = $1)
           AND ($2::uuid IS NULL OR actor_id = $2)
           AND ($3::text IS NULL OR target_type = $3)
           AND ($4::text IS NULL OR target_id = $4)
           AND ($5::text IS NULL OR outcome = $5)
           AND ($6::timestamptz IS NULL OR occurred_at >= $6)
           AND ($7::timestamptz IS NULL OR occurred_at < $7)
           AND ($8::uuid IS NULL OR (occurred_at, id) <
                (SELECT occurred_at, id FROM audit_log WHERE id = $8))
         ORDER BY occurred_at DESC, id DESC
         LIMIT $9",
    )
    .bind(&f.action)
    .bind(f.actor_id)
    .bind(&f.target_type)
    .bind(&f.target_id)
    .bind(&f.outcome)
    .bind(f.from)
    .bind(f.to)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    Ok(Page::from_rows(rows, page, |r| r.id))
}
