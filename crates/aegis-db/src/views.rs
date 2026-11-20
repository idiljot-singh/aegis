//! Heatmap, trends and comparison queries (handoff Part T). Read-only, from stored rows:
//! `assessment_techniques`, assessments as of a date, and `assessment_snapshots`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::Page;
use crate::assessments::{AssessmentSummary, RuleSetRef, Snapshot, SnapshotRow, get_summary};
use crate::assets::AssetRef;
use crate::{DbError, TenantTx};

fn release() -> &'static str {
    aegis_data::PINNED_RELEASE
}

// ---------------------------------------------------------------- heatmap (T1)

/// A tactic column of the matrix.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct HeatTactic {
    pub id: String,
    pub name: String,
    pub position: i32,
}

/// The numbers of one cell; the scope decides which kind.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
#[allow(missing_docs)]
pub enum CellDetail {
    /// Organisation scope: over live assets' latest assessments, 0 when none. `max_residual` is
    /// taken over assets where the technique `applies` (undetermined ones are counted apart).
    Organisation {
        applies: i64,
        undetermined: i64,
        defended: i64,
        max_residual: i32,
    },
    /// Asset scope: from the asset's latest assessment, `None` when the technique is not in it.
    Asset {
        status: Option<String>,
        residual: Option<i32>,
        f: Option<i32>,
        counted: Option<bool>,
    },
}

/// One technique of the pinned release.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct HeatCell {
    pub technique_id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub tactic_ids: Vec<String>,
    #[serde(flatten)]
    pub detail: CellDetail,
}

/// `Heatmap` (T1).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Heatmap {
    /// `organisation` or `asset`.
    pub scope: &'static str,
    pub asset: Option<AssetRef>,
    pub atlas_release: String,
    pub tactics: Vec<HeatTactic>,
    pub cells: Vec<HeatCell>,
}

/// The ATLAS matrix with exposure per technique: for the organisation (live assets) or one asset.
/// `NotFound` when `asset_id` is not a live asset.
pub async fn heatmap(tx: &mut TenantTx<'_>, asset_id: Option<Uuid>) -> Result<Heatmap, DbError> {
    let asset: Option<AssetRef> = match asset_id {
        Some(id) => Some(
            sqlx::query_as(
                "SELECT id, type, name FROM assets WHERE id = $1 AND deleted_at IS NULL",
            )
            .bind(id)
            .fetch_one(tx.conn())
            .await?,
        ),
        None => None,
    };
    let tactics: Vec<HeatTactic> = sqlx::query_as(
        "SELECT id, name, position FROM atlas_tactics WHERE release = $1 ORDER BY position",
    )
    .bind(release())
    .fetch_all(tx.conn())
    .await?;
    let techniques: Vec<(String, String, Option<String>, Vec<String>)> = sqlx::query_as(
        "SELECT id, name, parent_id, tactic_ids FROM atlas_techniques WHERE release = $1 ORDER BY id",
    )
    .bind(release())
    .fetch_all(tx.conn())
    .await?;
    let cells = if let Some(a) = &asset {
        let rows: Vec<(String, String, i32, i32, bool)> = sqlx::query_as(
            "SELECT technique_id, status, residual, f, counted FROM assessment_techniques
             WHERE assessment_id = (SELECT id FROM assessments WHERE asset_id = $1
                                    ORDER BY created_at DESC, id DESC LIMIT 1)",
        )
        .bind(a.id)
        .fetch_all(tx.conn())
        .await?;
        let by: BTreeMap<String, (String, i32, i32, bool)> = rows
            .into_iter()
            .map(|r| (r.0, (r.1, r.2, r.3, r.4)))
            .collect();
        techniques
            .into_iter()
            .map(|(technique_id, name, parent_id, tactic_ids)| {
                let t = by.get(&technique_id);
                HeatCell {
                    detail: CellDetail::Asset {
                        status: t.map(|t| t.0.clone()),
                        residual: t.map(|t| t.1),
                        f: t.map(|t| t.2),
                        counted: t.map(|t| t.3),
                    },
                    technique_id,
                    name,
                    parent_id,
                    tactic_ids,
                }
            })
            .collect()
    } else {
        let rows: Vec<(String, i64, i64, i64, i32)> = sqlx::query_as(
            "WITH latest AS (
               SELECT DISTINCT ON (a.asset_id) a.id FROM assessments a
               JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id AND s.deleted_at IS NULL
               ORDER BY a.asset_id, a.created_at DESC, a.id DESC)
             SELECT t.technique_id,
                    count(*) FILTER (WHERE t.status = 'applies'),
                    count(*) FILTER (WHERE t.status = 'undetermined'),
                    count(*) FILTER (WHERE t.status = 'applies' AND t.f <= 2),
                    coalesce(max(t.residual) FILTER (WHERE t.status = 'applies'), 0)::int
             FROM assessment_techniques t JOIN latest l ON l.id = t.assessment_id
             GROUP BY t.technique_id",
        )
        .fetch_all(tx.conn())
        .await?;
        let by: BTreeMap<String, (i64, i64, i64, i32)> = rows
            .into_iter()
            .map(|r| (r.0, (r.1, r.2, r.3, r.4)))
            .collect();
        techniques
            .into_iter()
            .map(|(technique_id, name, parent_id, tactic_ids)| {
                let (applies, undetermined, defended, max_residual) =
                    by.get(&technique_id).copied().unwrap_or_default();
                HeatCell {
                    detail: CellDetail::Organisation {
                        applies,
                        undetermined,
                        defended,
                        max_residual,
                    },
                    technique_id,
                    name,
                    parent_id,
                    tactic_ids,
                }
            })
            .collect()
    };
    Ok(Heatmap {
        scope: if asset.is_some() {
            "asset"
        } else {
            "organisation"
        },
        asset,
        atlas_release: release().to_owned(),
        tactics,
        cells,
    })
}

// ---------------------------------------------------------------- trends (T2)

/// Bucket size of [`trends`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Bucket {
    Day,
    Week,
    Month,
}

impl Bucket {
    fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }
}

/// One bucket's last snapshot (T2).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct TrendPoint {
    pub bucket_start: NaiveDate,
    pub snapshot_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub assets_total: i32,
    pub assets_assessed: i32,
    pub score_total: i32,
    pub potential_score_total: i32,
    pub rating_counts: Value,
    pub blockers: Option<i32>,
    pub controls_relevant: Option<i32>,
    pub controls_implemented: Option<i32>,
    pub controls_verified: Option<i32>,
    pub controls_not_applicable: Option<i32>,
    pub acceptances_active: Option<i32>,
    pub scoring_version: i32,
    pub rule_set: RuleSetRef,
    /// Compared with the previous point (false for the first one).
    pub scoring_changed: bool,
    pub rules_changed: bool,
}

#[derive(sqlx::FromRow)]
struct TrendRow {
    bucket_start: NaiveDate,
    #[sqlx(flatten)]
    snap: SnapshotRow,
}

const SNAP_COLS: &str =
    "n.id, n.created_at, n.assessment_id, n.reason, r.id AS rs_id, r.version AS rs_version,
       n.rule_bundle_sha256, (g.bundle_sha256 IS NOT NULL) AS signed, n.atlas_release,
       n.scoring_version, n.assets_total, n.assets_assessed, n.assets_on_old_rules,
       n.score_total, n.potential_score_total, n.rating_counts, n.technique_counts,
       n.blockers, n.controls_relevant, n.controls_implemented, n.controls_verified,
       n.controls_not_applicable, n.acceptances_active";

fn midnight(d: NaiveDate) -> DateTime<Utc> {
    d.and_time(chrono::NaiveTime::MIN).and_utc()
}

/// The last snapshot of each bucket between `from` and `to` (inclusive, UTC dates; at most about
/// three years apart), oldest first. Buckets without a snapshot are left out.
pub async fn trends(
    tx: &mut TenantTx<'_>,
    from: NaiveDate,
    to: NaiveDate,
    bucket: Bucket,
) -> Result<Vec<TrendPoint>, DbError> {
    if from > to || (to - from).num_days() > 3 * 366 {
        return Err(DbError::invalid(
            "validation_failed",
            "from, to: at most 3 years apart",
        ));
    }
    let rows: Vec<TrendRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "WITH s AS (
           SELECT n.*, date_trunc($1, n.created_at AT TIME ZONE 'UTC')::date AS bucket_start
           FROM assessment_snapshots n WHERE n.created_at >= $2 AND n.created_at < $3)
         SELECT DISTINCT ON (n.bucket_start) n.bucket_start, {SNAP_COLS}
         FROM s n
         JOIN rule_sets r ON r.bundle_sha256 = n.rule_bundle_sha256
         LEFT JOIN signoffs g ON g.bundle_sha256 = n.rule_bundle_sha256
         ORDER BY n.bucket_start, n.created_at DESC, n.id DESC"
    )))
    .bind(bucket.as_str())
    .bind(midnight(from))
    .bind(midnight(to + Duration::days(1)))
    .fetch_all(tx.conn())
    .await?;
    let mut out: Vec<TrendPoint> = Vec::with_capacity(rows.len());
    for r in rows {
        let s: Snapshot = r.snap.into();
        let (scoring_changed, rules_changed) = out.last().map_or((false, false), |p| {
            (
                p.scoring_version != s.scoring_version,
                p.rule_set.bundle_sha256 != s.rule_set.bundle_sha256,
            )
        });
        out.push(TrendPoint {
            bucket_start: r.bucket_start,
            snapshot_id: s.id,
            created_at: s.created_at,
            assets_total: s.assets_total,
            assets_assessed: s.assets_assessed,
            score_total: s.score_total,
            potential_score_total: s.potential_score_total,
            rating_counts: s.rating_counts,
            blockers: s.blockers,
            controls_relevant: s.controls_relevant,
            controls_implemented: s.controls_implemented,
            controls_verified: s.controls_verified,
            controls_not_applicable: s.controls_not_applicable,
            acceptances_active: s.acceptances_active,
            scoring_version: s.scoring_version,
            rule_set: s.rule_set,
            scoring_changed,
            rules_changed,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------- compare (T3)

/// One end of a comparison.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct CompareSide {
    pub date: NaiveDate,
    pub snapshot: Option<Snapshot>,
}

/// Status and residual of a technique at one date.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[allow(missing_docs)]
pub struct TechState {
    pub status: String,
    pub residual: i32,
}

#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct TechniqueChange {
    pub technique_id: String,
    pub name: Option<String>,
    /// `added`, `removed` or `changed`.
    pub change: &'static str,
    pub from: Option<TechState>,
    pub to: Option<TechState>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct FactChange {
    pub asset_id: String,
    pub attribute: String,
    pub from: Option<Value>,
    pub to: Option<Value>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct LinkChange {
    pub from_asset_id: String,
    pub rel: String,
    pub to_asset_id: String,
    /// `added` or `removed`.
    pub change: &'static str,
}

#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct ControlChange {
    pub mitigation_id: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

/// What changed for one asset between the two dates.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct AssetChange {
    pub asset: AssetRef,
    pub deleted: bool,
    pub from: Option<AssessmentSummary>,
    pub to: Option<AssessmentSummary>,
    pub techniques: Vec<TechniqueChange>,
    pub facts: Vec<FactChange>,
    pub links: Vec<LinkChange>,
    pub controls: Vec<ControlChange>,
}

/// `Comparison` (T3).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Comparison {
    pub from: CompareSide,
    pub to: CompareSide,
    pub scoring_changed: bool,
    pub rules_changed: bool,
    pub assets: Page<AssetChange>,
}

async fn snapshot_before(
    tx: &mut TenantTx<'_>,
    end: DateTime<Utc>,
) -> Result<Option<Snapshot>, DbError> {
    let r: Option<SnapshotRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {SNAP_COLS} FROM assessment_snapshots n
         JOIN rule_sets r ON r.bundle_sha256 = n.rule_bundle_sha256
         LEFT JOIN signoffs g ON g.bundle_sha256 = n.rule_bundle_sha256
         WHERE n.created_at < $1 ORDER BY n.created_at DESC, n.id DESC LIMIT 1"
    )))
    .bind(end)
    .fetch_optional(tx.conn())
    .await?;
    Ok(r.map(Into::into))
}

/// The stored data of one assessment that the comparison reads.
#[derive(Default, Clone)]
struct Stored {
    techniques: BTreeMap<String, TechState>,
    facts: BTreeMap<(String, String), Value>,
    links: BTreeSet<(String, String, String)>,
    controls: BTreeMap<String, String>,
}

async fn load_stored(
    tx: &mut TenantTx<'_>,
    ids: &[Uuid],
) -> Result<BTreeMap<Uuid, Stored>, DbError> {
    let mut out: BTreeMap<Uuid, Stored> = ids.iter().map(|i| (*i, Stored::default())).collect();
    let rows: Vec<(Uuid, Value, Value)> = sqlx::query_as(
        "SELECT id, input_graph, control_states FROM assessments WHERE id = ANY ($1)",
    )
    .bind(ids)
    .fetch_all(tx.conn())
    .await?;
    for (id, graph, states) in rows {
        let s = out.entry(id).or_default();
        for a in graph["assets"].as_array().into_iter().flatten() {
            let aid = a["id"].as_str().unwrap_or_default();
            for (name, v) in a["attributes"].as_object().into_iter().flatten() {
                s.facts
                    .insert((aid.to_owned(), name.clone()), v["value"].clone());
            }
        }
        for l in graph["links"].as_array().into_iter().flatten() {
            s.links.insert((
                l["from"].as_str().unwrap_or_default().to_owned(),
                l["rel"].as_str().unwrap_or_default().to_owned(),
                l["to"].as_str().unwrap_or_default().to_owned(),
            ));
        }
        for (m, st) in states.as_object().into_iter().flatten() {
            s.controls
                .insert(m.clone(), st.as_str().unwrap_or_default().to_owned());
        }
    }
    let techs: Vec<(Uuid, String, String, i32)> = sqlx::query_as(
        "SELECT assessment_id, technique_id, status, residual FROM assessment_techniques
         WHERE assessment_id = ANY ($1)",
    )
    .bind(ids)
    .fetch_all(tx.conn())
    .await?;
    for (id, technique_id, status, residual) in techs {
        out.entry(id)
            .or_default()
            .techniques
            .insert(technique_id, TechState { status, residual });
    }
    Ok(out)
}

fn diff<K: Ord + Clone, V: PartialEq + Clone>(
    a: &BTreeMap<K, V>,
    b: &BTreeMap<K, V>,
) -> Vec<(K, Option<V>, Option<V>)> {
    a.keys()
        .chain(b.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|k| {
            let (x, y) = (a.get(k), b.get(k));
            (x != y).then(|| (k.clone(), x.cloned(), y.cloned()))
        })
        .collect()
}

/// What changed between the end of `from` and the end of `to` (UTC dates; "as of D" is the latest
/// row created before the end of D). Assets by ID, `after` is the last asset ID of the previous
/// page, `limit` 1 to 50. `changed_only` leaves out assets whose profile, facts, links and control
/// states are the same on both dates. `NotFound` for an unknown `asset_id`.
pub async fn compare(
    tx: &mut TenantTx<'_>,
    from: NaiveDate,
    to: NaiveDate,
    asset_id: Option<Uuid>,
    changed_only: bool,
    after: Option<Uuid>,
    limit: u32,
) -> Result<Comparison, DbError> {
    if from >= to {
        return Err(DbError::invalid(
            "validation_failed",
            "from must be before to",
        ));
    }
    let limit = limit.clamp(1, 50) as usize;
    let end_from = midnight(from + Duration::days(1));
    let end_to = midnight(to + Duration::days(1));
    if let Some(a) = asset_id {
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM assets WHERE id = $1")
            .bind(a)
            .fetch_one(tx.conn())
            .await?;
        if n == 0 {
            return Err(DbError::NotFound);
        }
    }
    let snap_from = snapshot_before(tx, end_from).await?;
    let snap_to = snapshot_before(tx, end_to).await?;
    let scoring_changed = matches!((&snap_from, &snap_to), (Some(a), Some(b)) if a.scoring_version != b.scoring_version);
    let rules_changed = matches!((&snap_from, &snap_to), (Some(a), Some(b)) if a.rule_set.bundle_sha256 != b.rule_set.bundle_sha256);

    let mut items: Vec<AssetChange> = Vec::new();
    let mut cursor = after;
    let mut exhausted = false;
    while items.len() <= limit && !exhausted {
        let batch: Vec<Uuid> = sqlx::query_scalar(
            "SELECT DISTINCT asset_id FROM assessments
             WHERE created_at < $1 AND ($2::uuid IS NULL OR asset_id = $2)
               AND ($3::uuid IS NULL OR asset_id > $3)
             ORDER BY asset_id LIMIT 100",
        )
        .bind(end_to)
        .bind(asset_id)
        .bind(cursor)
        .fetch_all(tx.conn())
        .await?;
        exhausted = batch.len() < 100;
        let Some(last) = batch.last().copied() else {
            break;
        };
        cursor = Some(last);

        let as_of = |end: DateTime<Utc>| {
            sqlx::query_as::<_, (Uuid, Uuid)>(
                "SELECT DISTINCT ON (asset_id) asset_id, id FROM assessments
                 WHERE asset_id = ANY ($1) AND created_at < $2
                 ORDER BY asset_id, created_at DESC, id DESC",
            )
            .bind(batch.clone())
            .bind(end)
        };
        let a_from: BTreeMap<Uuid, Uuid> = as_of(end_from)
            .fetch_all(tx.conn())
            .await?
            .into_iter()
            .collect();
        let a_to: BTreeMap<Uuid, Uuid> = as_of(end_to)
            .fetch_all(tx.conn())
            .await?
            .into_iter()
            .collect();
        let stored_ids: Vec<Uuid> = a_from.values().chain(a_to.values()).copied().collect();
        let stored = load_stored(tx, &stored_ids).await?;
        let refs: Vec<(Uuid, String, String, Option<DateTime<Utc>>)> =
            sqlx::query_as("SELECT id, type, name, deleted_at FROM assets WHERE id = ANY ($1)")
                .bind(&batch)
                .fetch_all(tx.conn())
                .await?;
        let refs: BTreeMap<Uuid, (AssetRef, bool)> = refs
            .into_iter()
            .map(|(id, ty, name, deleted)| {
                (
                    id,
                    (
                        AssetRef {
                            id,
                            asset_type: ty,
                            name,
                        },
                        deleted.is_some_and(|d| d < end_to),
                    ),
                )
            })
            .collect();
        let names: BTreeMap<String, String> =
            sqlx::query_as("SELECT id, name FROM atlas_techniques WHERE release = $1")
                .bind(release())
                .fetch_all(tx.conn())
                .await?
                .into_iter()
                .collect();

        let empty = Stored::default();
        for id in batch {
            let (f_id, t_id) = (a_from.get(&id), a_to.get(&id));
            let f = f_id.and_then(|i| stored.get(i)).unwrap_or(&empty);
            let t = t_id.and_then(|i| stored.get(i)).unwrap_or(&empty);
            let techniques: Vec<TechniqueChange> = diff(&f.techniques, &t.techniques)
                .into_iter()
                .map(|(technique_id, x, y)| TechniqueChange {
                    name: names.get(&technique_id).cloned(),
                    change: match (&x, &y) {
                        (None, _) => "added",
                        (_, None) => "removed",
                        _ => "changed",
                    },
                    technique_id,
                    from: x,
                    to: y,
                })
                .collect();
            let facts: Vec<FactChange> = diff(&f.facts, &t.facts)
                .into_iter()
                .map(|((asset_id, attribute), from, to)| FactChange {
                    asset_id,
                    attribute,
                    from,
                    to,
                })
                .collect();
            let links: Vec<LinkChange> = f
                .links
                .symmetric_difference(&t.links)
                .map(|l| LinkChange {
                    from_asset_id: l.0.clone(),
                    rel: l.1.clone(),
                    to_asset_id: l.2.clone(),
                    change: if t.links.contains(l) {
                        "added"
                    } else {
                        "removed"
                    },
                })
                .collect();
            let controls: Vec<ControlChange> = diff(&f.controls, &t.controls)
                .into_iter()
                .map(|(mitigation_id, from, to)| ControlChange {
                    mitigation_id,
                    from,
                    to,
                })
                .collect();
            let appeared = f_id.is_none() != t_id.is_none();
            let (asset, deleted) = match refs.get(&id) {
                Some((a, d)) => (a.clone(), *d),
                None => continue,
            };
            let unchanged = techniques.is_empty()
                && facts.is_empty()
                && links.is_empty()
                && controls.is_empty()
                && !appeared;
            if changed_only && unchanged {
                continue;
            }
            items.push(AssetChange {
                asset,
                deleted,
                from: match f_id {
                    Some(i) => Some(get_summary(tx, *i).await?),
                    None => None,
                },
                to: match t_id {
                    Some(i) => Some(get_summary(tx, *i).await?),
                    None => None,
                },
                techniques,
                facts,
                links,
                controls,
            });
            if items.len() > limit {
                break;
            }
        }
    }
    let more = items.len() > limit;
    items.truncate(limit);
    let next = if more {
        items.last().map(|c| c.asset.id)
    } else {
        None
    };
    Ok(Comparison {
        from: CompareSide {
            date: from,
            snapshot: snap_from,
        },
        to: CompareSide {
            date: to,
            snapshot: snap_to,
        },
        scoring_changed,
        rules_changed,
        assets: Page { items, next },
    })
}
