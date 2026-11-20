//! Loaders for the review layer (handoff Part S2) and fact confirmation. The calculations
//! (decision, fix-first list) live in `aegis_engine::review`; this module only reads and writes
//! rows, with a fixed number of queries whatever the number of assets.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::assessments::{AssessmentSummary, SummaryRow, build_input_graphs, stale_reasons};
use crate::assets::AssetRef;
use crate::audit::{self, AuditAction, Outcome, Target};
use crate::controls::control_states_for_many;
use crate::{Actor, ActorKind, DbError, TenantTx};

/// One technique of a stored profile, as `aegis_engine::review::TechniqueRow` takes it.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct TechniqueRow {
    pub technique_id: String,
    pub family: String,
    /// `applies` or `undetermined`.
    pub status: String,
    pub inherent: u32,
    pub f: u32,
    pub residual: u32,
}

/// An active acceptance.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct AcceptanceRef {
    pub id: Uuid,
    pub expires_on: NaiveDate,
}

/// The age of one answer (S3).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct FactAge {
    pub asset_id: Uuid,
    pub asset_name: String,
    pub attribute: String,
    pub source: String,
    pub set_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub confirmed_by_user_id: Option<Uuid>,
    /// `now::date - coalesce(confirmed_at, set_at)::date` in UTC.
    pub age_days: i64,
    /// `age_days > tenants.fact_review_days`.
    pub stale: bool,
}

/// Everything the review calculations need for one asset.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ReviewInputs {
    /// The live asset.
    pub asset: AssetRef,
    /// The latest assessment, `None` when the asset was never assessed.
    pub assessment: Option<AssessmentSummary>,
    /// Its techniques (from `assessment_techniques`).
    pub techniques: Vec<TechniqueRow>,
    /// Whether its rule set was signed.
    pub rules_signed: bool,
    /// Any technique with an assumed data sensitivity.
    pub sensitivity_assumed: bool,
    /// Exactly as `get_profile`: `rules_changed`, `inputs_changed`, `controls_changed`.
    pub stale_reasons: Vec<&'static str>,
    /// Active acceptances by technique ID.
    pub accepted: BTreeMap<String, AcceptanceRef>,
    /// Control status by mitigation ID (stored statuses).
    pub controls: BTreeMap<String, String>,
    /// Fact ages for the attributes of every asset in the stored input graph, by asset name,
    /// asset ID, attribute. A fact is one (asset, attribute): callers adding up several focus
    /// assets count each pair once.
    pub facts: Vec<FactAge>,
}

impl ReviewInputs {
    /// Number of stale facts.
    pub fn stale_facts(&self) -> u32 {
        self.facts.iter().filter(|f| f.stale).count() as u32
    }
    /// Age in days of the oldest stale fact, 0 when none.
    pub fn oldest_fact_days(&self) -> u32 {
        self.facts
            .iter()
            .filter(|f| f.stale)
            .map(|f| f.age_days.max(0) as u32)
            .max()
            .unwrap_or(0)
    }
}

#[derive(sqlx::FromRow)]
struct LatestRow {
    #[sqlx(flatten)]
    summary: SummaryRow,
    input_sha256: Vec<u8>,
    control_states: serde_json::Value,
    graph_assets: Option<Vec<String>>,
}

async fn load_facts(
    tx: &mut TenantTx<'_>,
    graph_assets: &BTreeMap<Uuid, Vec<Uuid>>,
    now: DateTime<Utc>,
) -> Result<BTreeMap<Uuid, Vec<FactAge>>, DbError> {
    let days: i32 = sqlx::query_scalar("SELECT fact_review_days FROM tenants")
        .fetch_one(tx.conn())
        .await?;
    let all: Vec<Uuid> = graph_assets
        .values()
        .flatten()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let rows: Vec<(Uuid, String, String, String, DateTime<Utc>, Option<DateTime<Utc>>, Option<Uuid>)> =
        sqlx::query_as(
            "SELECT a.asset_id, s.name, a.name, a.source, a.set_at, a.confirmed_at, a.confirmed_by_user_id
             FROM asset_attributes a
             JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id
             WHERE a.asset_id = ANY ($1)",
        )
        .bind(&all)
        .fetch_all(tx.conn())
        .await?;
    let mut by_asset: BTreeMap<Uuid, Vec<FactAge>> = BTreeMap::new();
    for (asset_id, asset_name, attribute, source, set_at, confirmed_at, confirmed_by) in rows {
        let age_days = (now.date_naive() - confirmed_at.unwrap_or(set_at).date_naive()).num_days();
        by_asset.entry(asset_id).or_default().push(FactAge {
            asset_id,
            asset_name,
            attribute,
            source,
            set_at,
            confirmed_at,
            confirmed_by_user_id: confirmed_by,
            age_days,
            stale: age_days > i64::from(days),
        });
    }
    let mut out = BTreeMap::new();
    for (focus, ids) in graph_assets {
        let mut v: Vec<FactAge> = ids
            .iter()
            .flat_map(|id| by_asset.get(id).into_iter().flatten().cloned())
            .collect();
        v.sort_by(|a, b| {
            (&a.asset_name, a.asset_id, &a.attribute).cmp(&(
                &b.asset_name,
                b.asset_id,
                &b.attribute,
            ))
        });
        out.insert(*focus, v);
    }
    Ok(out)
}

fn parse_ids(v: Option<Vec<String>>) -> Vec<Uuid> {
    v.into_iter()
        .flatten()
        .filter_map(|s| Uuid::parse_str(&s).ok())
        .collect()
}

/// S2: review inputs for several assets in a fixed number of queries (about a dozen, whatever the
/// number of assets), including the batched form of the B11 step 2 neighbourhood load so
/// `inputs_changed` is exact. Missing and soft-deleted assets are left out.
pub async fn review_inputs(
    tx: &mut TenantTx<'_>,
    engine: &dyn crate::engine::Engine,
    asset_ids: &[Uuid],
    now: DateTime<Utc>,
) -> Result<BTreeMap<Uuid, ReviewInputs>, DbError> {
    let refs: Vec<AssetRef> = sqlx::query_as(
        "SELECT id, type, name FROM assets WHERE id = ANY ($1) AND deleted_at IS NULL",
    )
    .bind(asset_ids)
    .fetch_all(tx.conn())
    .await?;
    let ids: Vec<Uuid> = refs.iter().map(|r| r.id).collect();
    let graphs = build_input_graphs(tx, &ids).await?;
    let latest: Vec<LatestRow> = sqlx::query_as(
        "SELECT DISTINCT ON (a.asset_id)
                a.id, a.asset_id, s.type AS asset_type, s.name AS asset_name, a.created_at, a.trigger,
                r.id AS rs_id, r.version AS rs_version, a.rule_bundle_sha256, a.rules_signed,
                a.atlas_release, a.engine_version, a.scoring_version, a.applies_count,
                a.undetermined_count, a.score, a.potential_score, a.rating, a.potential_rating,
                a.input_sha256, a.control_states,
                (SELECT array_agg(x->>'id') FROM jsonb_array_elements(a.input_graph->'assets') x) AS graph_assets
         FROM assessments a
         JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id
         JOIN rule_sets r ON r.bundle_sha256 = a.rule_bundle_sha256
         WHERE a.asset_id = ANY ($1)
         ORDER BY a.asset_id, a.created_at DESC, a.id DESC",
    )
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let assessment_ids: Vec<Uuid> = latest.iter().map(|l| l.summary.id()).collect();
    let techs: Vec<(Uuid, String, String, String, i32, i32, i32, bool)> = sqlx::query_as(
        "SELECT assessment_id, technique_id, family, status, inherent, f, residual, d_assumed
         FROM assessment_techniques WHERE assessment_id = ANY ($1)",
    )
    .bind(&assessment_ids)
    .fetch_all(tx.conn())
    .await?;
    let accepted_rows: Vec<(Uuid, String, Uuid, NaiveDate)> = sqlx::query_as(
        "SELECT asset_id, technique_id, id, expires_on FROM risk_acceptances
         WHERE asset_id = ANY ($1) AND status = 'approved' AND expires_on >= (now() AT TIME ZONE 'UTC')::date
         ORDER BY expires_on, id",
    )
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let control_rows: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT asset_id, mitigation_id, status FROM controls WHERE asset_id = ANY ($1)",
    )
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let fresh = control_states_for_many(tx, &ids, now).await?;
    let graph_assets: BTreeMap<Uuid, Vec<Uuid>> = latest
        .iter()
        .map(|l| (l.summary.asset_id(), parse_ids(l.graph_assets.clone())))
        .collect();
    let facts = load_facts(tx, &graph_assets, now).await?;

    let mut out: BTreeMap<Uuid, ReviewInputs> = refs
        .into_iter()
        .map(|asset| {
            (
                asset.id,
                ReviewInputs {
                    asset,
                    assessment: None,
                    techniques: Vec::new(),
                    rules_signed: false,
                    sensitivity_assumed: false,
                    stale_reasons: Vec::new(),
                    accepted: BTreeMap::new(),
                    controls: BTreeMap::new(),
                    facts: Vec::new(),
                },
            )
        })
        .collect();
    let mut by_assessment: BTreeMap<Uuid, Uuid> = BTreeMap::new();
    for l in latest {
        let asset_id = l.summary.asset_id();
        let bundle = l.summary.bundle().to_vec();
        let summary: AssessmentSummary = l.summary.into();
        by_assessment.insert(summary.id, asset_id);
        let Some(r) = out.get_mut(&asset_id) else {
            continue;
        };
        if let Some(g) = graphs.get(&asset_id) {
            r.stale_reasons = stale_reasons(
                engine,
                &bundle,
                &l.input_sha256,
                g,
                &l.control_states,
                fresh.get(&asset_id).unwrap_or(&Default::default()),
            );
        }
        r.rules_signed = summary.rule_set.signed;
        r.assessment = Some(summary);
        r.facts = facts.get(&asset_id).cloned().unwrap_or_default();
    }
    let to_u32 = |n: i32| u32::try_from(n).unwrap_or(0);
    for (aid, technique_id, family, status, inherent, f, residual, d_assumed) in techs {
        let Some(r) = by_assessment.get(&aid).and_then(|a| out.get_mut(a)) else {
            continue;
        };
        r.sensitivity_assumed |= d_assumed;
        r.techniques.push(TechniqueRow {
            technique_id,
            family,
            status,
            inherent: to_u32(inherent),
            f: to_u32(f),
            residual: to_u32(residual),
        });
    }
    for r in out.values_mut() {
        r.techniques
            .sort_by(|a, b| a.technique_id.cmp(&b.technique_id));
    }
    for (asset, technique, id, expires_on) in accepted_rows {
        if let Some(r) = out.get_mut(&asset) {
            // Ordered by expiry: the one that ends last wins.
            r.accepted
                .insert(technique, AcceptanceRef { id, expires_on });
        }
    }
    for (asset, mitigation, status) in control_rows {
        if let Some(r) = out.get_mut(&asset) {
            r.controls.insert(mitigation, status);
        }
    }
    Ok(out)
}

/// S3: the age of every answer in the latest assessment's input graph of one asset, from the
/// current rows. Empty when the asset was never assessed; `NotFound` for a missing asset.
pub async fn fact_ages(
    tx: &mut TenantTx<'_>,
    asset_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<FactAge>, DbError> {
    let live: i64 =
        sqlx::query_scalar("SELECT count(*) FROM assets WHERE id = $1 AND deleted_at IS NULL")
            .bind(asset_id)
            .fetch_one(tx.conn())
            .await?;
    if live == 0 {
        return Err(DbError::NotFound);
    }
    let ids: Option<Vec<String>> = sqlx::query_scalar(
        "SELECT (SELECT array_agg(x->>'id') FROM jsonb_array_elements(input_graph->'assets') x)
         FROM assessments WHERE asset_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(asset_id)
    .fetch_optional(tx.conn())
    .await?
    .flatten();
    let map = BTreeMap::from([(asset_id, parse_ids(ids))]);
    Ok(load_facts(tx, &map, now)
        .await?
        .remove(&asset_id)
        .unwrap_or_default())
}

/// Which attributes to re-confirm.
#[derive(Debug, Clone)]
pub enum FactSelection {
    /// Every attribute of the asset.
    All,
    /// These attribute names (the caller limits them to 1 to 100, no duplicates).
    Names(Vec<String>),
}

/// "I have re-checked this": set `confirmed_at` and `confirmed_by_user_id` on the asset's own
/// attributes; audit `asset.confirm` with `{ names }`. Tokens may confirm: the person is then
/// `NULL` and the token is in the audit row. Unknown names fail with `422 validation_failed`.
/// Returns how many attributes were confirmed.
pub async fn confirm_facts(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    asset_id: Uuid,
    which: &FactSelection,
) -> Result<u64, DbError> {
    let live: i64 =
        sqlx::query_scalar("SELECT count(*) FROM assets WHERE id = $1 AND deleted_at IS NULL")
            .bind(asset_id)
            .fetch_one(tx.conn())
            .await?;
    if live == 0 {
        return Err(DbError::NotFound);
    }
    let existing: Vec<String> =
        sqlx::query_scalar("SELECT name FROM asset_attributes WHERE asset_id = $1 ORDER BY name")
            .bind(asset_id)
            .fetch_all(tx.conn())
            .await?;
    let names: Vec<String> = match which {
        FactSelection::All => existing,
        FactSelection::Names(n) => {
            if n.iter().any(|x| !existing.contains(x)) {
                return Err(DbError::invalid(
                    "validation_failed",
                    "names: unknown attribute",
                ));
            }
            n.clone()
        }
    };
    let by = if actor.kind == ActorKind::User {
        actor.user_id.map(|u| u.0)
    } else {
        None
    };
    let done = sqlx::query(
        "UPDATE asset_attributes SET confirmed_at = now(), confirmed_by_user_id = $3
         WHERE asset_id = $1 AND name = ANY ($2)",
    )
    .bind(asset_id)
    .bind(&names)
    .bind(by)
    .execute(tx.conn())
    .await?
    .rows_affected();
    audit::record(
        tx,
        actor,
        AuditAction::AssetConfirm,
        Some(Target::new("asset", asset_id)),
        Outcome::Success,
        json!({ "names": names }),
    )
    .await?;
    Ok(done)
}
