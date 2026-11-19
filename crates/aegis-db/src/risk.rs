//! Risk acceptance per asset and technique (handoff Part R, ADR 0025). `expired` is never stored:
//! every read computes the effective status in UTC.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::assets::AssetRef;
use crate::audit::{self, AuditAction, Outcome, Target};
use crate::controls::PersonRef;
use crate::error::unique_to;
use crate::{Actor, ActorKind, DbError, Page, PageReq, TenantTx};

const TODAY: &str = "(now() AT TIME ZONE 'UTC')::date";

/// A risk acceptance with its effective status (A1).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct RiskAcceptance {
    pub id: Uuid,
    pub asset: AssetRef,
    pub technique_id: String,
    pub technique_name: Option<String>,
    pub reason: String,
    pub expires_on: NaiveDate,
    /// `requested`, `active`, `expired`, `rejected` or `revoked`.
    pub status: String,
    /// Active and ends within 14 days.
    pub expiring_soon: bool,
    pub requested_by: PersonRef,
    pub requested_at: DateTime<Utc>,
    pub decided_by: Option<PersonRef>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decision_note: Option<String>,
    pub revoked_by: Option<PersonRef>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoke_note: Option<String>,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    asset_id: Uuid,
    asset_type: String,
    asset_name: String,
    technique_id: String,
    technique_name: Option<String>,
    reason: String,
    expires_on: NaiveDate,
    status: String,
    expiring_soon: bool,
    requested_by_user_id: Uuid,
    requested_by_name: Option<String>,
    requested_at: DateTime<Utc>,
    decided_by_user_id: Option<Uuid>,
    decided_by_name: Option<String>,
    decided_at: Option<DateTime<Utc>>,
    decision_note: Option<String>,
    revoked_by_user_id: Option<Uuid>,
    revoked_by_name: Option<String>,
    revoked_at: Option<DateTime<Utc>>,
    revoke_note: Option<String>,
}

impl From<Row> for RiskAcceptance {
    fn from(r: Row) -> Self {
        let p = |id: Option<Uuid>, name: Option<String>| {
            id.map(|id| PersonRef {
                id,
                display_name: name,
            })
        };
        RiskAcceptance {
            id: r.id,
            asset: AssetRef {
                id: r.asset_id,
                asset_type: r.asset_type,
                name: r.asset_name,
            },
            technique_id: r.technique_id,
            technique_name: r.technique_name,
            reason: r.reason,
            expires_on: r.expires_on,
            status: r.status,
            expiring_soon: r.expiring_soon,
            requested_by: PersonRef {
                id: r.requested_by_user_id,
                display_name: r.requested_by_name,
            },
            requested_at: r.requested_at,
            decided_by: p(r.decided_by_user_id, r.decided_by_name),
            decided_at: r.decided_at,
            decision_note: r.decision_note,
            revoked_by: p(r.revoked_by_user_id, r.revoked_by_name),
            revoked_at: r.revoked_at,
            revoke_note: r.revoke_note,
        }
    }
}

fn select() -> String {
    format!(
        "SELECT r.id, r.asset_id, s.type AS asset_type, s.name AS asset_name, r.technique_id,
           at.name AS technique_name, r.reason, r.expires_on,
           CASE WHEN r.status = 'approved' AND r.expires_on >= {TODAY} THEN 'active'
                WHEN r.status = 'approved' THEN 'expired'
                ELSE r.status END AS status,
           (r.status = 'approved' AND r.expires_on >= {TODAY} AND r.expires_on <= {TODAY} + 14) AS expiring_soon,
           r.requested_by_user_id, ru.display_name AS requested_by_name, r.requested_at,
           r.decided_by_user_id, du.display_name AS decided_by_name, r.decided_at, r.decision_note,
           r.revoked_by_user_id, vu.display_name AS revoked_by_name, r.revoked_at, r.revoke_note
         FROM risk_acceptances r
         JOIN assets s ON s.tenant_id = r.tenant_id AND s.id = r.asset_id
         LEFT JOIN atlas_techniques at ON at.release = '{}' AND at.id = r.technique_id
         LEFT JOIN users ru ON ru.tenant_id = r.tenant_id AND ru.id = r.requested_by_user_id
         LEFT JOIN users du ON du.tenant_id = r.tenant_id AND du.id = r.decided_by_user_id
         LEFT JOIN users vu ON vu.tenant_id = r.tenant_id AND vu.id = r.revoked_by_user_id",
        aegis_data::PINNED_RELEASE
    )
}

/// One acceptance.
pub async fn get_acceptance(tx: &mut TenantTx<'_>, id: Uuid) -> Result<RiskAcceptance, DbError> {
    let r: Row = sqlx::query_as(sqlx::AssertSqlSafe(format!("{} WHERE r.id = $1", select())))
        .bind(id)
        .fetch_one(tx.conn())
        .await?;
    Ok(r.into())
}

/// Request body of [`request_acceptance`].
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct NewAcceptance {
    pub asset_id: Uuid,
    pub technique_id: String,
    pub reason: String,
    pub expires_on: NaiveDate,
}

/// All four actions need a signed-in person (R2 rule 7): the person's user ID.
fn person(actor: &Actor) -> Result<Uuid, DbError> {
    match (actor.kind, actor.user_id) {
        (ActorKind::User, Some(u)) => Ok(u.0),
        _ => Err(DbError::Forbidden("person_required")),
    }
}

fn check_note(note: &str, min: usize, what: &str) -> Result<(), DbError> {
    if !(min..=2000).contains(&note.chars().count()) {
        return Err(DbError::invalid(
            "validation_failed",
            format!("{what}: {min} to 2000 characters"),
        ));
    }
    Ok(())
}

async fn audit_one(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    action: AuditAction,
    id: Uuid,
    asset_id: Uuid,
    technique_id: &str,
    expires_on: NaiveDate,
) -> Result<(), DbError> {
    audit::record(
        tx,
        actor,
        action,
        Some(Target::new("risk_acceptance", id)),
        Outcome::Success,
        json!({ "asset_id": asset_id, "technique_id": technique_id, "expires_on": expires_on }),
    )
    .await?;
    Ok(())
}

/// R2 rules 1 to 3: request an acceptance; audit `risk.request`.
pub async fn request_acceptance(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    n: &NewAcceptance,
) -> Result<RiskAcceptance, DbError> {
    let who = person(actor)?;
    check_note(&n.reason, 20, "reason")?;
    // 1
    let live: i64 =
        sqlx::query_scalar("SELECT count(*) FROM assets WHERE id = $1 AND deleted_at IS NULL")
            .bind(n.asset_id)
            .fetch_one(tx.conn())
            .await?;
    if live == 0 {
        return Err(DbError::NotFound);
    }
    let in_profile: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM assessment_techniques
           WHERE technique_id = $2 AND assessment_id =
             (SELECT id FROM assessments WHERE asset_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1))",
    )
    .bind(n.asset_id)
    .bind(&n.technique_id)
    .fetch_one(tx.conn())
    .await?;
    if !in_profile {
        return Err(DbError::invalid(
            "not_in_profile",
            "technique is not in the asset's latest profile",
        ));
    }
    // 3
    let today: NaiveDate = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT {TODAY}")))
        .fetch_one(tx.conn())
        .await?;
    if n.expires_on <= today || n.expires_on > today + Duration::days(365) {
        return Err(DbError::invalid(
            "validation_failed",
            "expires_on: from tomorrow to 365 days ahead",
        ));
    }
    // 2
    let busy: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT EXISTS (SELECT 1 FROM risk_acceptances WHERE asset_id = $1 AND technique_id = $2
           AND (status = 'requested' OR (status = 'approved' AND expires_on >= {TODAY})))"
    )))
    .bind(n.asset_id)
    .bind(&n.technique_id)
    .fetch_one(tx.conn())
    .await?;
    if busy {
        return Err(DbError::Conflict("already_active"));
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO risk_acceptances (id, asset_id, technique_id, reason, expires_on, requested_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(n.asset_id)
    .bind(&n.technique_id)
    .bind(&n.reason)
    .bind(n.expires_on)
    .bind(who)
    .execute(tx.conn())
    .await
    .map_err(|e| unique_to(e, "risk_acceptances_one_request", "already_active"))?;
    audit_one(
        tx,
        actor,
        AuditAction::RiskRequest,
        id,
        n.asset_id,
        &n.technique_id,
        n.expires_on,
    )
    .await?;
    get_acceptance(tx, id).await
}

struct Open {
    asset_id: Uuid,
    technique_id: String,
    expires_on: NaiveDate,
    requested_by: Uuid,
    status: String,
}

async fn lock(tx: &mut TenantTx<'_>, id: Uuid) -> Result<Open, DbError> {
    let (asset_id, technique_id, expires_on, requested_by, status): (
        Uuid,
        String,
        NaiveDate,
        Uuid,
        String,
    ) = sqlx::query_as(
        "SELECT asset_id, technique_id, expires_on, requested_by_user_id, status
             FROM risk_acceptances WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    Ok(Open {
        asset_id,
        technique_id,
        expires_on,
        requested_by,
        status,
    })
}

async fn decide(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    note: Option<&str>,
    approve: bool,
) -> Result<RiskAcceptance, DbError> {
    let who = person(actor)?;
    if let Some(n) = note {
        check_note(n, if approve { 0 } else { 10 }, "note")?;
    } else if !approve {
        return Err(DbError::invalid(
            "validation_failed",
            "note: 10 to 2000 characters",
        ));
    }
    let o = lock(tx, id).await?;
    // 4
    if o.status != "requested" {
        return Err(DbError::Conflict("not_open"));
    }
    // 5 (a requester who wants to withdraw the request uses revoke)
    if o.requested_by == who {
        return Err(DbError::Conflict("self_approval"));
    }
    sqlx::query(
        "UPDATE risk_acceptances SET status = $2, decided_by_user_id = $3, decided_at = now(),
           decision_note = $4 WHERE id = $1",
    )
    .bind(id)
    .bind(if approve { "approved" } else { "rejected" })
    .bind(who)
    .bind(note)
    .execute(tx.conn())
    .await?;
    let action = if approve {
        AuditAction::RiskApprove
    } else {
        AuditAction::RiskReject
    };
    audit_one(
        tx,
        actor,
        action,
        id,
        o.asset_id,
        &o.technique_id,
        o.expires_on,
    )
    .await?;
    get_acceptance(tx, id).await
}

/// R2 rules 4, 5: approve a requested acceptance (another person than the requester);
/// audit `risk.approve`. The note is optional.
pub async fn approve(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    note: Option<&str>,
) -> Result<RiskAcceptance, DbError> {
    decide(tx, actor, id, note, true).await
}

/// R2 rule 4, 8: reject a requested acceptance; the note (10 to 2,000 characters) is required;
/// audit `risk.reject`.
pub async fn reject(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    note: &str,
) -> Result<RiskAcceptance, DbError> {
    decide(tx, actor, id, Some(note), false).await
}

/// R2 rules 6, 8: revoke. A `requested` row may be revoked by its requester or by a holder of
/// `risk:approve`; an `approved` row only by a holder of `risk:approve` (`can_approve`, which the
/// API takes from the caller's permissions). An approved row that has expired is still revocable.
/// Audit `risk.revoke`.
pub async fn revoke(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    note: &str,
    can_approve: bool,
) -> Result<RiskAcceptance, DbError> {
    let who = person(actor)?;
    check_note(note, 10, "note")?;
    let o = lock(tx, id).await?;
    match o.status.as_str() {
        "requested" if o.requested_by == who || can_approve => {}
        "approved" if can_approve => {}
        "requested" | "approved" => return Err(DbError::Forbidden("forbidden")),
        _ => return Err(DbError::Conflict("not_open")),
    }
    sqlx::query(
        "UPDATE risk_acceptances SET status = 'revoked', revoked_by_user_id = $2, revoked_at = now(),
           revoke_note = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(who)
    .bind(note)
    .execute(tx.conn())
    .await?;
    audit_one(
        tx,
        actor,
        AuditAction::RiskRevoke,
        id,
        o.asset_id,
        &o.technique_id,
        o.expires_on,
    )
    .await?;
    get_acceptance(tx, id).await
}

/// Filters for [`list_acceptances`].
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct AcceptanceFilter {
    /// Effective status: `requested`, `active`, `expired`, `rejected`, `revoked`.
    pub status: Option<String>,
    pub asset_id: Option<Uuid>,
    pub technique_id: Option<String>,
    /// 1 to 90: active acceptances ending within that many days, ordered by `expires_on`.
    pub expiring_within_days: Option<u32>,
    /// Expired acceptances that ended within that many days (the dashboard uses 30).
    pub expired_within_days: Option<u32>,
}

/// Acceptances of live assets: newest request first, or by `expires_on` when
/// `expiring_within_days` is given.
pub async fn list_acceptances(
    tx: &mut TenantTx<'_>,
    f: &AcceptanceFilter,
    page: PageReq,
) -> Result<Page<RiskAcceptance>, DbError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "WITH eff AS (
           SELECT r.id, r.asset_id, r.technique_id, r.expires_on, r.requested_at,
             CASE WHEN r.status = 'approved' AND r.expires_on >= {TODAY} THEN 'active'
                  WHEN r.status = 'approved' THEN 'expired' ELSE r.status END AS status
           FROM risk_acceptances r
           JOIN assets s ON s.tenant_id = r.tenant_id AND s.id = r.asset_id AND s.deleted_at IS NULL),
         ranked AS (
           SELECT id, row_number() OVER (ORDER BY
               CASE WHEN $4::int IS NOT NULL THEN expires_on END, requested_at DESC, id DESC) AS rn
           FROM eff
           WHERE ($1::text IS NULL OR status = $1) AND ($2::uuid IS NULL OR asset_id = $2)
             AND ($3::text IS NULL OR technique_id = $3)
             AND ($4::int IS NULL OR (status = 'active' AND expires_on <= {TODAY} + $4))
             AND ($5::int IS NULL OR (status = 'expired' AND expires_on >= {TODAY} - $5)))
         SELECT id FROM ranked WHERE rn > coalesce((SELECT rn FROM ranked WHERE id = $6), 0)
         ORDER BY rn LIMIT $7"
    )))
    .bind(&f.status)
    .bind(f.asset_id)
    .bind(&f.technique_id)
    .bind(f.expiring_within_days.map(|d| d.min(90) as i32))
    .bind(f.expired_within_days.map(|d| d.min(3650) as i32))
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE r.id = ANY ($1) ORDER BY array_position($1, r.id)",
        select()
    )))
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<RiskAcceptance> = rows.into_iter().map(Into::into).collect();
    Ok(Page::from_rows(rows, page, |r| r.id))
}
