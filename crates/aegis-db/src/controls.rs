//! Controls lifecycle (handoff Part K, ADR 0023): one control per (asset, ATLAS mitigation),
//! created by `run_assessment`, moved by `set_control_status`, fed to the engine as `ControlStates`.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::assessments::{self, Trigger};
use crate::assets::AssetRef;
use crate::audit::{self, AuditAction, Outcome, Target};
use crate::engine::{ControlStates, Engine, EngineState};
use crate::{Actor, ActorKind, DbError, Page, PageReq, TenantTx, trunc};

/// Control status (K1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ControlStatus {
    Open,
    InProgress,
    Implemented,
    Verified,
    NotApplicable,
}

impl ControlStatus {
    /// The stored and wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::InProgress => "in_progress",
            Self::Implemented => "implemented",
            Self::Verified => "verified",
            Self::NotApplicable => "not_applicable",
        }
    }
    /// Parse the stored spelling.
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "open" => Self::Open,
            "in_progress" => Self::InProgress,
            "implemented" => Self::Implemented,
            "verified" => Self::Verified,
            "not_applicable" => Self::NotApplicable,
            _ => return None,
        })
    }
}

/// Which API route is asking (K2): `POST /controls/{id}/progress` or `PATCH /controls/{id}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `controls:implement`: the "implement" transitions only.
    Progress,
    /// `controls:write`: every transition of K2.
    Write,
}

/// A person on a record; `display_name` is `None` when they left the tenant.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct PersonRef {
    pub id: Uuid,
    pub display_name: Option<String>,
}

/// `{ id, name }` of an ATLAS mitigation (`name` from the pinned release).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct MitigationRef {
    pub id: String,
    pub name: Option<String>,
}

/// A technique of the asset's latest profile that this control's mitigation defends against.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct ControlTechnique {
    pub technique_id: String,
    pub name: String,
    pub status: String,
    pub residual: i32,
}

/// A control as the API returns it (A1).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Control {
    pub id: Uuid,
    pub asset: AssetRef,
    pub mitigation: MitigationRef,
    pub status: ControlStatus,
    /// `not_recorded`, `implemented` or `verified` (K4, at the time of the read).
    pub engine_state: &'static str,
    pub relevant: bool,
    pub owner: Option<PersonRef>,
    pub due_on: Option<NaiveDate>,
    pub overdue: bool,
    pub note: String,
    pub implemented_at: Option<DateTime<Utc>>,
    pub implemented_by_user_id: Option<Uuid>,
    pub verified_at: Option<DateTime<Utc>>,
    pub verified_by_user_id: Option<Uuid>,
    /// `verified` older than the tenant's `verification_valid_days`.
    pub reverify_due: bool,
    pub status_changed_at: DateTime<Utc>,
    pub evidence_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Only from [`get_control`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub techniques: Option<Vec<ControlTechnique>>,
}

/// Filters for [`list_controls`].
#[derive(Debug, Clone)]
pub struct ControlFilter {
    /// One asset; with it the list follows `fix_order`.
    pub asset_id: Option<Uuid>,
    /// Status.
    pub status: Option<ControlStatus>,
    /// Owner.
    pub owner_user_id: Option<Uuid>,
    /// Mitigation ID.
    pub mitigation_id: Option<String>,
    /// `Some(true)`: due date passed and status `open` or `in_progress`.
    pub overdue: Option<bool>,
    /// Default `true` (K6); `false` lists "no longer needed".
    pub relevant: bool,
    /// Mitigation IDs in fix-first order for `asset_id` (from `aegis_engine::review::rank_fixes`);
    /// controls not listed follow by mitigation ID. Ignored without `asset_id`.
    pub fix_order: Vec<String>,
}

impl Default for ControlFilter {
    fn default() -> Self {
        Self {
            asset_id: None,
            status: None,
            owner_user_id: None,
            mitigation_id: None,
            overdue: None,
            relevant: true,
            fix_order: Vec::new(),
        }
    }
}

/// What a `PATCH` or `progress` call asks for (K2, K3). `None` leaves a field alone; the doubled
/// `Option` of `owner_user_id` and `due_on` distinguishes "clear" from "unchanged".
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct ControlPatch {
    pub status: Option<ControlStatus>,
    pub note: Option<String>,
    pub owner_user_id: Option<Option<Uuid>>,
    pub due_on: Option<Option<NaiveDate>>,
}

/// K4 for one control.
pub fn engine_state(
    status: &str,
    verified_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    valid_days: i32,
) -> Option<EngineState> {
    match status {
        "implemented" => Some(EngineState::Implemented),
        "verified" => {
            let cutoff = now - Duration::days(i64::from(valid_days));
            if verified_at.is_some_and(|v| v >= cutoff) {
                Some(EngineState::Verified)
            } else {
                Some(EngineState::Implemented)
            }
        }
        _ => None,
    }
}

/// K4 for several assets in one query (plus one for the tenant setting).
pub async fn control_states_for_many(
    tx: &mut TenantTx<'_>,
    asset_ids: &[Uuid],
    now: DateTime<Utc>,
) -> Result<BTreeMap<Uuid, ControlStates>, DbError> {
    let days: i32 = sqlx::query_scalar("SELECT verification_valid_days FROM tenants")
        .fetch_one(tx.conn())
        .await?;
    let rows: Vec<(Uuid, String, String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT asset_id, mitigation_id, status, verified_at FROM controls
         WHERE asset_id = ANY ($1) AND status IN ('implemented', 'verified')",
    )
    .bind(asset_ids)
    .fetch_all(tx.conn())
    .await?;
    let mut out: BTreeMap<Uuid, ControlStates> = asset_ids
        .iter()
        .map(|a| (*a, ControlStates::new()))
        .collect();
    for (asset, mitigation, status, verified_at) in rows {
        if let Some(s) = engine_state(&status, verified_at, now, days) {
            out.entry(asset).or_default().insert(mitigation, s);
        }
    }
    Ok(out)
}

/// K4: the control states an assessment of `asset_id` uses at `now`.
pub async fn control_states_for(
    tx: &mut TenantTx<'_>,
    asset_id: Uuid,
    now: DateTime<Utc>,
) -> Result<ControlStates, DbError> {
    Ok(control_states_for_many(tx, &[asset_id], now)
        .await?
        .remove(&asset_id)
        .unwrap_or_default())
}

#[derive(sqlx::FromRow)]
struct ControlRow {
    id: Uuid,
    asset_id: Uuid,
    asset_type: String,
    asset_name: String,
    mitigation_id: String,
    mitigation_name: Option<String>,
    status: String,
    relevant: bool,
    owner_user_id: Option<Uuid>,
    owner_name: Option<String>,
    due_on: Option<NaiveDate>,
    note: String,
    implemented_at: Option<DateTime<Utc>>,
    implemented_by_user_id: Option<Uuid>,
    verified_at: Option<DateTime<Utc>>,
    verified_by_user_id: Option<Uuid>,
    status_changed_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    evidence_count: i64,
    overdue: bool,
    verification_valid_days: i32,
}

fn select_controls() -> String {
    format!(
        "SELECT c.id, c.asset_id, s.type AS asset_type, s.name AS asset_name, c.mitigation_id,
                m.name AS mitigation_name, c.status, c.relevant, c.owner_user_id,
                o.display_name AS owner_name, c.due_on, c.note, c.implemented_at,
                c.implemented_by_user_id, c.verified_at, c.verified_by_user_id,
                c.status_changed_at, c.created_at, c.updated_at,
                (SELECT count(*) FROM evidence e WHERE e.tenant_id = c.tenant_id
                   AND e.control_id = c.id AND e.withdrawn_at IS NULL) AS evidence_count,
                coalesce(c.due_on < (now() AT TIME ZONE 'UTC')::date
                         AND c.status IN ('open', 'in_progress'), false) AS overdue,
                t.verification_valid_days
         FROM controls c
         JOIN tenants t ON t.id = c.tenant_id
         JOIN assets s ON s.tenant_id = c.tenant_id AND s.id = c.asset_id AND s.deleted_at IS NULL
         LEFT JOIN atlas_mitigations m ON m.release = '{}' AND m.id = c.mitigation_id
         LEFT JOIN users o ON o.tenant_id = c.tenant_id AND o.id = c.owner_user_id",
        aegis_data::PINNED_RELEASE
    )
}

fn to_control(r: ControlRow, now: DateTime<Utc>) -> Result<Control, DbError> {
    let status = ControlStatus::parse(&r.status)
        .ok_or_else(|| DbError::Internal("unknown control status".into()))?;
    let state = engine_state(&r.status, r.verified_at, now, r.verification_valid_days);
    Ok(Control {
        id: r.id,
        asset: AssetRef {
            id: r.asset_id,
            asset_type: r.asset_type,
            name: r.asset_name,
        },
        mitigation: MitigationRef {
            id: r.mitigation_id,
            name: r.mitigation_name,
        },
        status,
        engine_state: state.map_or("not_recorded", EngineState::as_str),
        relevant: r.relevant,
        owner: r.owner_user_id.map(|id| PersonRef {
            id,
            display_name: r.owner_name,
        }),
        due_on: r.due_on,
        overdue: r.overdue,
        note: r.note,
        implemented_at: r.implemented_at,
        implemented_by_user_id: r.implemented_by_user_id,
        reverify_due: status == ControlStatus::Verified && state == Some(EngineState::Implemented),
        verified_at: r.verified_at,
        verified_by_user_id: r.verified_by_user_id,
        status_changed_at: r.status_changed_at,
        evidence_count: r.evidence_count,
        created_at: r.created_at,
        updated_at: r.updated_at,
        techniques: None,
    })
}

/// One control with the techniques of the asset's latest profile it defends against.
pub async fn get_control(tx: &mut TenantTx<'_>, id: Uuid) -> Result<Control, DbError> {
    let r: ControlRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE c.id = $1",
        select_controls()
    )))
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let (asset_id, mitigation) = (r.asset_id, r.mitigation_id.clone());
    let mut c = to_control(r, Utc::now())?;
    let techs: Vec<(String, String, String, i32)> = sqlx::query_as(
        "SELECT t.technique_id, at.name, t.status, t.residual
         FROM assessment_techniques t
         JOIN atlas_techniques at ON at.release = t.atlas_release AND at.id = t.technique_id
         WHERE t.assessment_id = (SELECT id FROM assessments WHERE asset_id = $1
                                  ORDER BY created_at DESC, id DESC LIMIT 1)
           AND EXISTS (SELECT 1 FROM atlas_mitigation_links l
                       WHERE l.release = t.atlas_release AND l.mitigation_id = $2
                         AND l.technique_id = t.technique_id)
         ORDER BY t.technique_id",
    )
    .bind(asset_id)
    .bind(&mitigation)
    .fetch_all(tx.conn())
    .await?;
    c.techniques = Some(
        techs
            .into_iter()
            .map(|(technique_id, name, status, residual)| ControlTechnique {
                technique_id,
                name,
                status,
                residual,
            })
            .collect(),
    );
    Ok(c)
}

/// Stored controls of live assets (K6). With `asset_id`: the asset's fix-first order, then the
/// rest by mitigation ID; otherwise by due date (none last), asset name, mitigation ID.
// ponytail: ranks the whole filtered set to find the cursor; fine for thousands of controls,
// move to a keyset on (due_on, name, mitigation) if a tenant reaches hundreds of thousands.
pub async fn list_controls(
    tx: &mut TenantTx<'_>,
    f: &ControlFilter,
    page: PageReq,
) -> Result<Page<Control>, DbError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "WITH ranked AS (
           SELECT c.id, row_number() OVER (ORDER BY
               CASE WHEN $1::uuid IS NULL THEN c.due_on END NULLS LAST,
               CASE WHEN $1::uuid IS NOT NULL
                    THEN coalesce(array_position($7::text[], c.mitigation_id), 1000000) END,
               s.name, c.mitigation_id, c.id) AS rn
           FROM controls c
           JOIN assets s ON s.tenant_id = c.tenant_id AND s.id = c.asset_id AND s.deleted_at IS NULL
           WHERE ($1::uuid IS NULL OR c.asset_id = $1)
             AND ($2::text IS NULL OR c.status = $2)
             AND ($3::uuid IS NULL OR c.owner_user_id = $3)
             AND ($4::text IS NULL OR c.mitigation_id = $4)
             AND ($5::bool IS NULL OR $5 = coalesce(c.due_on < (now() AT TIME ZONE 'UTC')::date
                                                    AND c.status IN ('open', 'in_progress'), false))
             AND c.relevant = $6)
         SELECT id FROM ranked
         WHERE rn > coalesce((SELECT rn FROM ranked WHERE id = $8), 0)
         ORDER BY rn LIMIT $9",
    )
    .bind(f.asset_id)
    .bind(f.status.map(ControlStatus::as_str))
    .bind(f.owner_user_id)
    .bind(&f.mitigation_id)
    .bind(f.overdue)
    .bind(f.relevant)
    .bind(&f.fix_order)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<ControlRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{} WHERE c.id = ANY ($1) ORDER BY array_position($1, c.id)",
        select_controls()
    )))
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let now = Utc::now();
    let items = rows
        .into_iter()
        .map(|r| to_control(r, now))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Page::from_rows(items, page, |c| c.id))
}

fn transition_allowed(route: Route, from: ControlStatus, to: ControlStatus) -> bool {
    use ControlStatus::{Implemented, InProgress, NotApplicable, Open, Verified};
    match (from, to) {
        (Open, InProgress) | (InProgress, Open) | (Open | InProgress, Implemented) => true,
        (Implemented | Verified, Verified)
        | (Open | InProgress | Implemented | Verified, NotApplicable)
        | (NotApplicable | Implemented | Verified, Open) => route == Route::Write,
        _ => false,
    }
}

#[derive(sqlx::FromRow)]
struct Current {
    asset_id: Uuid,
    mitigation_id: String,
    status: String,
    note: String,
    implemented_at: Option<DateTime<Utc>>,
    implemented_by_user_id: Option<Uuid>,
    verified_at: Option<DateTime<Utc>>,
    verified_by_user_id: Option<Uuid>,
}

fn note_len(n: &str) -> usize {
    n.chars().count()
}

/// Move a control and edit its owner, due date or note (K2, K3). Checks the rules of K3 in order,
/// audits `control.update`, and when the engine state of the control changes and the asset has an
/// assessment, runs `run_assessment(.., control_change, ..)` in the same transaction.
pub async fn set_control_status(
    tx: &mut TenantTx<'_>,
    engine: &dyn Engine,
    actor: &Actor,
    id: Uuid,
    route: Route,
    patch: &ControlPatch,
) -> Result<Control, DbError> {
    let cur: Current = sqlx::query_as(
        "SELECT c.asset_id, c.mitigation_id, c.status, c.note, c.implemented_at,
                c.implemented_by_user_id, c.verified_at, c.verified_by_user_id
         FROM controls c
         JOIN assets s ON s.tenant_id = c.tenant_id AND s.id = c.asset_id AND s.deleted_at IS NULL
         WHERE c.id = $1 FOR UPDATE OF c",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let from = ControlStatus::parse(&cur.status)
        .ok_or_else(|| DbError::Internal("unknown control status".into()))?;
    let to = patch.status.unwrap_or(from);
    // Same status is no transition, except re-verifying.
    let moving = to != from || to == ControlStatus::Verified;

    if let Some(n) = &patch.note
        && note_len(n) > 2000
    {
        return Err(DbError::invalid(
            "validation_failed",
            "note: at most 2000 characters",
        ));
    }
    // 1
    if moving && !transition_allowed(route, from, to) {
        return Err(DbError::Conflict("invalid_transition"));
    }
    let is_person = actor.kind == ActorKind::User;
    if moving && matches!(to, ControlStatus::Implemented | ControlStatus::Verified) {
        // 2
        let live: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM evidence WHERE control_id = $1 AND withdrawn_at IS NULL",
        )
        .bind(id)
        .fetch_one(tx.conn())
        .await?;
        if live == 0 {
            return Err(DbError::Conflict("evidence_required"));
        }
    }
    if moving && to == ControlStatus::Verified {
        // 3
        if !is_person {
            return Err(DbError::Forbidden("person_required"));
        }
        // 4
        if actor.user_id.map(|u| u.0) == cur.implemented_by_user_id
            && cur.implemented_by_user_id.is_some()
        {
            return Err(DbError::Conflict("same_person"));
        }
    }
    // 5
    let needs_note = moving
        && (to == ControlStatus::NotApplicable
            || (to == ControlStatus::Open
                && matches!(
                    from,
                    ControlStatus::Implemented
                        | ControlStatus::Verified
                        | ControlStatus::NotApplicable
                )));
    if needs_note
        && !patch
            .note
            .as_deref()
            .is_some_and(|n| (20..=2000).contains(&note_len(n)))
    {
        return Err(DbError::invalid(
            "validation_failed",
            "note: 20 to 2000 characters",
        ));
    }
    let new_note = patch.note.clone().unwrap_or_else(|| cur.note.clone());
    if to == ControlStatus::NotApplicable && note_len(&new_note) < 20 {
        return Err(DbError::invalid(
            "validation_failed",
            "note: 20 to 2000 characters",
        ));
    }
    // 6
    if let Some(Some(owner)) = patch.owner_user_id {
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE id = $1")
            .bind(owner)
            .fetch_one(tx.conn())
            .await?;
        if n == 0 {
            return Err(DbError::NotFound);
        }
    }

    let now = Utc::now();
    let days: i32 = sqlx::query_scalar("SELECT verification_valid_days FROM tenants")
        .fetch_one(tx.conn())
        .await?;
    let person = if is_person {
        actor.user_id.map(|u| u.0)
    } else {
        None
    };
    let (mut imp_at, mut imp_by, mut ver_at, mut ver_by) = (
        cur.implemented_at,
        cur.implemented_by_user_id,
        cur.verified_at,
        cur.verified_by_user_id,
    );
    if moving {
        match to {
            ControlStatus::Implemented => {
                (imp_at, imp_by, ver_at, ver_by) = (Some(now), person, None, None);
            }
            ControlStatus::Verified => {
                ver_at = Some(now);
                ver_by = person;
            }
            ControlStatus::Open | ControlStatus::NotApplicable => {
                (imp_at, imp_by, ver_at, ver_by) = (None, None, None, None);
            }
            ControlStatus::InProgress => {}
        }
    }
    let (status_changed_at, status_changed_by): (Option<DateTime<Utc>>, Option<Uuid>) = if moving {
        (Some(now), person)
    } else {
        (None, None)
    };
    sqlx::query(
        "UPDATE controls SET status = $2, note = $3,
           owner_user_id = CASE WHEN $4 THEN $5 ELSE owner_user_id END,
           due_on = CASE WHEN $6 THEN $7 ELSE due_on END,
           implemented_at = $8, implemented_by_user_id = $9, verified_at = $10, verified_by_user_id = $11,
           status_changed_at = coalesce($12, status_changed_at),
           status_changed_by_user_id = CASE WHEN $12::timestamptz IS NULL THEN status_changed_by_user_id ELSE $13 END,
           updated_at = $14
         WHERE id = $1",
    )
    .bind(id)
    .bind(to.as_str())
    .bind(&new_note)
    .bind(patch.owner_user_id.is_some())
    .bind(patch.owner_user_id.flatten())
    .bind(patch.due_on.is_some())
    .bind(patch.due_on.flatten())
    .bind(imp_at)
    .bind(imp_by)
    .bind(ver_at)
    .bind(ver_by)
    .bind(status_changed_at)
    .bind(status_changed_by)
    .bind(now)
    .execute(tx.conn())
    .await?;

    let mut details = json!({
        "asset_id": cur.asset_id,
        "mitigation_id": cur.mitigation_id,
        "from": from.as_str(),
        "to": to.as_str(),
    });
    if let (Some(n), Some(o)) = (&patch.note, details.as_object_mut()) {
        o.insert("note".into(), json!(trunc(n, 200)));
    }
    audit::record(
        tx,
        actor,
        AuditAction::ControlUpdate,
        Some(Target::new("control", id)),
        Outcome::Success,
        details,
    )
    .await?;

    let before = engine_state(from.as_str(), cur.verified_at, now, days);
    let after = engine_state(to.as_str(), ver_at, now, days);
    if before != after {
        let assessed: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM assessments WHERE asset_id = $1)")
                .bind(cur.asset_id)
                .fetch_one(tx.conn())
                .await?;
        if assessed {
            // Does not recurse: run_assessment writes `relevant` and new `open` controls only.
            assessments::run_assessment(tx, engine, cur.asset_id, Trigger::ControlChange, actor)
                .await?;
        }
    }
    get_control(tx, id).await
}
