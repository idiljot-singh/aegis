//! The tenant, its members and invitations (ADR 0018).

use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::audit::{self, AuditAction, Outcome, Target};
use crate::authz::Role;
use crate::{Actor, DbError, Page, PageReq, TenantId, TenantTx, UserId};

const MAX_OPEN_INVITATIONS: i64 = 200;

/// The tenant row.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct Tenant {
    pub id: TenantId,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Facts older than this many days (since set or confirmed) are listed to re-check (ADR 0027).
    pub fact_review_days: i32,
    /// A verification older than this many days no longer counts as `verified` (ADR 0023).
    pub verification_valid_days: i32,
}

/// A member (a `users` row).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Member {
    pub id: UserId,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct MemberRow {
    id: UserId,
    email: String,
    display_name: String,
    role: String,
    created_at: DateTime<Utc>,
    last_login_at: Option<DateTime<Utc>>,
}

impl TryFrom<MemberRow> for Member {
    type Error = DbError;
    fn try_from(r: MemberRow) -> Result<Self, DbError> {
        Ok(Member {
            id: r.id,
            email: r.email,
            display_name: r.display_name,
            role: Role::parse(&r.role).ok_or_else(|| DbError::Internal("unknown role".into()))?,
            created_at: r.created_at,
            last_login_at: r.last_login_at,
        })
    }
}

/// Invitation status, computed from the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum InvitationStatus {
    Open,
    Accepted,
    Revoked,
    Expired,
}

impl InvitationStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Accepted => "accepted",
            Self::Revoked => "revoked",
            Self::Expired => "expired",
        }
    }
}

/// An invitation.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Invitation {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    pub invited_by: Option<UserId>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub status: InvitationStatus,
}

#[derive(sqlx::FromRow)]
struct InvitationRow {
    id: Uuid,
    email: String,
    role: String,
    invited_by: Option<UserId>,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    status: String,
}

impl TryFrom<InvitationRow> for Invitation {
    type Error = DbError;
    fn try_from(r: InvitationRow) -> Result<Self, DbError> {
        let status = match r.status.as_str() {
            "accepted" => InvitationStatus::Accepted,
            "revoked" => InvitationStatus::Revoked,
            "expired" => InvitationStatus::Expired,
            _ => InvitationStatus::Open,
        };
        Ok(Invitation {
            id: r.id,
            email: r.email,
            role: Role::parse(&r.role).ok_or_else(|| DbError::Internal("unknown role".into()))?,
            invited_by: r.invited_by,
            created_at: r.created_at,
            expires_at: r.expires_at,
            status,
        })
    }
}

/// The current tenant.
pub async fn get_tenant(tx: &mut TenantTx<'_>) -> Result<Tenant, DbError> {
    Ok(
        sqlx::query_as(
            "SELECT id, name, created_at, updated_at, fact_review_days, verification_valid_days FROM tenants",
        )
            .fetch_one(tx.conn())
            .await?,
    )
}

/// Rename the tenant; audit `tenant.update`.
pub async fn update_tenant(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    name: &str,
) -> Result<Tenant, DbError> {
    update_tenant_settings(tx, actor, Some(name), None, None).await
}

/// Change any of name, `fact_review_days` (30 to 730) and `verification_valid_days` (30 to 730);
/// `None` leaves a field alone. Audit `tenant.update` with `{ field: { old, new } }` for changes.
pub async fn update_tenant_settings(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    name: Option<&str>,
    fact_review_days: Option<i32>,
    verification_valid_days: Option<i32>,
) -> Result<Tenant, DbError> {
    for (field, v) in [
        ("fact_review_days", fact_review_days),
        ("verification_valid_days", verification_valid_days),
    ] {
        if v.is_some_and(|d| !(30..=730).contains(&d)) {
            return Err(DbError::invalid(
                "validation_failed",
                format!("{field}: 30 to 730"),
            ));
        }
    }
    let old = get_tenant(tx).await?;
    let t: Tenant = sqlx::query_as(
        "UPDATE tenants SET name = coalesce($1, name), fact_review_days = coalesce($2, fact_review_days),
           verification_valid_days = coalesce($3, verification_valid_days), updated_at = now()
         RETURNING id, name, created_at, updated_at, fact_review_days, verification_valid_days",
    )
    .bind(name)
    .bind(fact_review_days)
    .bind(verification_valid_days)
    .fetch_one(tx.conn())
    .await?;
    let mut details = serde_json::Map::new();
    if t.name != old.name {
        details.insert("name".into(), json!({ "old": old.name, "new": t.name }));
    }
    if t.fact_review_days != old.fact_review_days {
        details.insert(
            "fact_review_days".into(),
            json!({ "old": old.fact_review_days, "new": t.fact_review_days }),
        );
    }
    if t.verification_valid_days != old.verification_valid_days {
        details.insert(
            "verification_valid_days".into(),
            json!({ "old": old.verification_valid_days, "new": t.verification_valid_days }),
        );
    }
    audit::record(
        tx,
        actor,
        AuditAction::TenantUpdate,
        Some(Target::new("tenant", t.id)),
        Outcome::Success,
        serde_json::Value::Object(details),
    )
    .await?;
    Ok(t)
}

/// Members by display name, then ID.
pub async fn list_members(tx: &mut TenantTx<'_>, page: PageReq) -> Result<Page<Member>, DbError> {
    let rows: Vec<MemberRow> = sqlx::query_as(
        "SELECT id, email, display_name, role, created_at, last_login_at FROM users
         WHERE ($1::uuid IS NULL OR (display_name, id) > (SELECT display_name, id FROM users WHERE id = $1))
         ORDER BY display_name, id LIMIT $2",
    )
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows = rows
        .into_iter()
        .map(Member::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Page::from_rows(rows, page, |m| m.id.0))
}

async fn get_member(tx: &mut TenantTx<'_>, id: UserId) -> Result<Member, DbError> {
    let r: MemberRow = sqlx::query_as(
        "SELECT id, email, display_name, role, created_at, last_login_at FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    r.try_into()
}

/// Locks the tenant's admin rows and refuses if `leaving` is the last one.
async fn guard_last_admin(tx: &mut TenantTx<'_>, leaving: UserId) -> Result<(), DbError> {
    let tenant = tx.tenant();
    let admins: Vec<UserId> = sqlx::query_scalar(
        "SELECT id FROM users WHERE tenant_id = $1 AND role = 'admin' ORDER BY id FOR UPDATE",
    )
    .bind(tenant)
    .fetch_all(tx.conn())
    .await?;
    if admins.contains(&leaving) && admins.len() == 1 {
        return Err(DbError::Conflict("last_admin"));
    }
    Ok(())
}

/// Change a member's role; audit `member.role_change`. Refuses to demote the last admin.
pub async fn change_role(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    user_id: UserId,
    role: Role,
) -> Result<Member, DbError> {
    let old = get_member(tx, user_id).await?;
    if old.role == role {
        return Ok(old);
    }
    if old.role == Role::Admin {
        guard_last_admin(tx, user_id).await?;
    }
    sqlx::query("UPDATE users SET role = $2, updated_at = now() WHERE id = $1")
        .bind(user_id)
        .bind(role.as_str())
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::MemberRoleChange,
        Some(Target::new("user", user_id)),
        Outcome::Success,
        json!({ "role": { "old": old.role.as_str(), "new": role.as_str() } }),
    )
    .await?;
    get_member(tx, user_id).await
}

/// Remove a member (their sessions and tokens go with them); audit `member.remove`.
pub async fn remove_member(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    user_id: UserId,
) -> Result<(), DbError> {
    let old = get_member(tx, user_id).await?;
    if old.role == Role::Admin {
        guard_last_admin(tx, user_id).await?;
    }
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::MemberRemove,
        Some(Target::new("user", user_id)),
        Outcome::Success,
        json!({ "role": old.role.as_str() }),
    )
    .await?;
    Ok(())
}

/// Invitations, newest first, optionally by status.
pub async fn list_invitations(
    tx: &mut TenantTx<'_>,
    status: Option<InvitationStatus>,
    page: PageReq,
) -> Result<Page<Invitation>, DbError> {
    let rows: Vec<InvitationRow> = sqlx::query_as(
        "SELECT * FROM (SELECT id, email, role, invited_by, created_at, expires_at,
            CASE WHEN accepted_at IS NOT NULL THEN 'accepted' WHEN revoked_at IS NOT NULL THEN 'revoked'
                 WHEN expires_at <= now() THEN 'expired' ELSE 'open' END AS status
          FROM invitations) i
         WHERE ($1::text IS NULL OR status = $1)
           AND ($2::uuid IS NULL OR (created_at, id) < (SELECT created_at, id FROM invitations WHERE id = $2))
         ORDER BY created_at DESC, id DESC LIMIT $3",
    )
        .bind(status.map(InvitationStatus::as_str))
        .bind(page.after)
        .bind(page.fetch())
        .fetch_all(tx.conn())
        .await?;
    let rows = rows
        .into_iter()
        .map(Invitation::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Page::from_rows(rows, page, |i| i.id))
}

/// Invite someone (expires in 7 days); audit `member.invite`.
pub async fn create_invitation(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    email: &str,
    role: Role,
) -> Result<Invitation, DbError> {
    let (members, open): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM users WHERE lower(email) = lower($1)),
                (SELECT count(*) FROM invitations WHERE accepted_at IS NULL AND revoked_at IS NULL
                   AND expires_at > now())",
    )
    .bind(email)
    .fetch_one(tx.conn())
    .await?;
    if members > 0 {
        return Err(DbError::Conflict("already_member"));
    }
    if open >= MAX_OPEN_INVITATIONS {
        return Err(DbError::Conflict("quota_exceeded"));
    }
    // An expired, never-closed invitation still holds the one-open index; close it first.
    sqlx::query(
        "UPDATE invitations SET revoked_at = now()
         WHERE lower(email) = lower($1) AND accepted_at IS NULL AND revoked_at IS NULL AND expires_at <= now()",
    )
    .bind(email)
    .execute(tx.conn())
    .await?;
    let id = Uuid::now_v7();
    let r: InvitationRow = sqlx::query_as(
        "INSERT INTO invitations (id, email, role, invited_by, expires_at)
         VALUES ($1, $2, $3, $4, now() + interval '7 days')
         RETURNING id, email, role, invited_by, created_at, expires_at, 'open' AS status",
    )
    .bind(id)
    .bind(email)
    .bind(role.as_str())
    .bind(actor.user_id)
    .fetch_one(tx.conn())
    .await
    .map_err(|e| crate::error::unique_to(e, "invitations_one_open", "invitation_exists"))?;
    audit::record(
        tx,
        actor,
        AuditAction::MemberInvite,
        Some(Target::new("invitation", id)),
        Outcome::Success,
        json!({ "role": role.as_str() }),
    )
    .await?;
    r.try_into()
}

/// Revoke an open invitation; audit `member.invite_revoke`.
pub async fn revoke_invitation(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
) -> Result<(), DbError> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT CASE WHEN accepted_at IS NULL AND revoked_at IS NULL AND expires_at > now()
                     THEN 'open' ELSE 'closed' END
         FROM invitations WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(tx.conn())
    .await?;
    match status.as_deref() {
        None => return Err(DbError::NotFound),
        Some("open") => {}
        Some(_) => return Err(DbError::Conflict("not_open")),
    }
    sqlx::query("UPDATE invitations SET revoked_at = now() WHERE id = $1")
        .bind(id)
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::MemberInviteRevoke,
        Some(Target::new("invitation", id)),
        Outcome::Success,
        json!({}),
    )
    .await?;
    Ok(())
}
