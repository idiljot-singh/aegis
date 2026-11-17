//! Assessments, findings, profiles and snapshots (handoff B11). Stored rows never change.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::assets::AssetRef;
use crate::audit::{self, AuditAction, Outcome, Target};
use crate::engine::Engine;
use crate::{Actor, DbError, Page, PageReq, TenantTx, hex};

/// What started an assessment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// A person in the web app.
    Manual,
    /// An API token.
    Api,
}

impl Trigger {
    fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Api => "api",
        }
    }
}

/// `{ id, version, bundle_sha256, signed }`.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct RuleSetRef {
    pub id: String,
    pub version: String,
    pub bundle_sha256: String,
    pub signed: bool,
}

/// One stored assessment, without its input and output.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct AssessmentSummary {
    pub id: Uuid,
    pub asset: AssetRef,
    pub created_at: DateTime<Utc>,
    pub trigger: String,
    pub rule_set: RuleSetRef,
    pub atlas_release: String,
    pub engine_version: String,
    pub scoring_version: i32,
    pub applies_count: i32,
    pub undetermined_count: i32,
    pub score: i32,
    pub potential_score: i32,
    pub rating: String,
    pub potential_rating: String,
}

/// A stored assessment in full.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct AssessmentDetail {
    pub summary: AssessmentSummary,
    pub input_graph: Value,
    pub output: Value,
    pub input_sha256: String,
    pub output_sha256: String,
}

/// The latest assessment of an asset and whether it still matches the rules and inputs.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Profile {
    /// The latest assessment.
    pub summary: AssessmentSummary,
    /// Its stored `Assessment` (A8); the API takes `score`, `techniques` and `questions` from here.
    pub output: Value,
    /// True when neither the rules nor the inputs changed since.
    pub is_current: bool,
    /// Any of `rules_changed`, `inputs_changed`.
    pub stale_reasons: Vec<&'static str>,
}

/// One finding row (the API adds rule title, rationale and evidence from the stored output).
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct FindingEntry {
    pub assessment_id: Uuid,
    pub asset: AssetRef,
    pub technique_id: String,
    pub rule_id: String,
    pub status: String,
    pub severity: String,
    pub missing_attributes: Vec<String>,
}

/// Keyset cursor for [`list_findings`]: the last row's (technique, asset, rule).
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct FindingCursor {
    pub technique_id: String,
    pub asset_id: Uuid,
    pub rule_id: String,
}

/// Filters for [`list_findings`].
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct FindingFilter {
    pub technique_id: Option<String>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub asset_id: Option<Uuid>,
}

/// A tenant-wide snapshot.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Snapshot {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub assessment_id: Uuid,
    pub reason: String,
    pub rule_set: RuleSetRef,
    pub atlas_release: String,
    pub scoring_version: i32,
    pub assets_total: i32,
    pub assets_assessed: i32,
    pub assets_on_old_rules: i32,
    pub score_total: i32,
    pub potential_score_total: i32,
    pub rating_counts: Value,
    pub technique_counts: Value,
}

#[derive(sqlx::FromRow)]
struct SummaryRow {
    id: Uuid,
    asset_id: Uuid,
    asset_type: String,
    asset_name: String,
    created_at: DateTime<Utc>,
    trigger: String,
    rs_id: String,
    rs_version: String,
    rule_bundle_sha256: Vec<u8>,
    rules_signed: bool,
    atlas_release: String,
    engine_version: String,
    scoring_version: i32,
    applies_count: i32,
    undetermined_count: i32,
    score: i32,
    potential_score: i32,
    rating: String,
    potential_rating: String,
}

impl From<SummaryRow> for AssessmentSummary {
    fn from(r: SummaryRow) -> Self {
        AssessmentSummary {
            id: r.id,
            asset: AssetRef {
                id: r.asset_id,
                asset_type: r.asset_type,
                name: r.asset_name,
            },
            created_at: r.created_at,
            trigger: r.trigger,
            rule_set: RuleSetRef {
                id: r.rs_id,
                version: r.rs_version,
                bundle_sha256: hex(&r.rule_bundle_sha256),
                signed: r.rules_signed,
            },
            atlas_release: r.atlas_release,
            engine_version: r.engine_version,
            scoring_version: r.scoring_version,
            applies_count: r.applies_count,
            undetermined_count: r.undetermined_count,
            score: r.score,
            potential_score: r.potential_score,
            rating: r.rating,
            potential_rating: r.potential_rating,
        }
    }
}

/// Load the live focus asset and its two-step outgoing neighbourhood as an `AssetGraphInput` (A5).
/// Three queries plus the focus lookup; no recursion.
async fn build_input_graph(tx: &mut TenantTx<'_>, focus: Uuid) -> Result<Value, DbError> {
    let focus_ref: AssetRef =
        sqlx::query_as("SELECT id, type, name FROM assets WHERE id = $1 AND deleted_at IS NULL")
            .bind(focus)
            .fetch_one(tx.conn())
            .await?;
    let links_sql = "SELECT l.from_asset_id, l.rel, l.to_asset_id, a.type, a.name
         FROM asset_links l
         JOIN assets a ON a.tenant_id = l.tenant_id AND a.id = l.to_asset_id AND a.deleted_at IS NULL
         WHERE l.from_asset_id = ANY ($1)";
    let level1: Vec<(Uuid, String, Uuid, String, String)> = sqlx::query_as(links_sql)
        .bind(vec![focus])
        .fetch_all(tx.conn())
        .await?;
    let step1: Vec<Uuid> = level1
        .iter()
        .map(|l| l.2)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let level2: Vec<(Uuid, String, Uuid, String, String)> = sqlx::query_as(links_sql)
        .bind(&step1)
        .fetch_all(tx.conn())
        .await?;

    let mut assets: BTreeMap<Uuid, (String, String)> = BTreeMap::new();
    assets.insert(focus, (focus_ref.asset_type, focus_ref.name));
    let mut links = BTreeSet::new();
    for (from, rel, to, ty, name) in level1.into_iter().chain(level2) {
        assets.entry(to).or_insert((ty, name));
        links.insert((from.to_string(), rel, to.to_string()));
    }

    let ids: Vec<Uuid> = assets.keys().copied().collect();
    let attrs: Vec<(
        Uuid,
        String,
        Value,
        String,
        Option<String>,
        Option<Uuid>,
        Option<Uuid>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        "SELECT asset_id, name, value, source, source_ref, set_by_user_id, set_by_token_id, set_at
             FROM asset_attributes WHERE asset_id = ANY ($1)",
    )
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let mut by_asset: BTreeMap<Uuid, Map<String, Value>> = BTreeMap::new();
    for (asset, name, value, source, source_ref, by_user, by_token, set_at) in attrs {
        by_asset.entry(asset).or_default().insert(
            name,
            json!({
                "value": value,
                "source": source,
                "source_ref": source_ref,
                "set_by": by_user.or(by_token).map(|u| u.to_string()),
                "set_at": set_at.to_rfc3339_opts(SecondsFormat::Micros, true),
            }),
        );
    }
    let assets: Vec<Value> = assets
        .into_iter()
        .map(|(id, (ty, name))| {
            json!({
                "id": id.to_string(),
                "type": ty,
                "name": name,
                "attributes": by_asset.remove(&id).unwrap_or_default(),
            })
        })
        .collect();
    let links: Vec<Value> = links
        .into_iter()
        .map(|(from, rel, to)| json!({ "from": from, "rel": rel, "to": to }))
        .collect();
    Ok(json!({ "format": 1, "focus": focus.to_string(), "assets": assets, "links": links }))
}

/// Assess a live asset and store input, output, findings, a tenant snapshot and the audit entry,
/// all in `tx` (B11).
pub async fn run_assessment(
    tx: &mut TenantTx<'_>,
    engine: &dyn Engine,
    asset_id: Uuid,
    trigger: Trigger,
    actor: &Actor,
) -> Result<AssessmentSummary, DbError> {
    let graph = build_input_graph(tx, asset_id).await?;
    let rules = engine.rule_set();
    let run = engine.assess(&graph).map_err(|e| {
        tracing::error!(asset_id = %asset_id, error = %crate::trunc(&e, 200), "stored asset data no longer fits the vocabulary");
        DbError::Internal("stored asset data failed engine validation".into())
    })?;
    let id = Uuid::now_v7();
    let to_i32 =
        |n: u32| i32::try_from(n).map_err(|_| DbError::Internal("count out of range".into()));
    sqlx::query(
        "INSERT INTO assessments (id, asset_id, trigger, requested_by_user_id, requested_by_token_id,
           engine_version, scoring_version, rule_bundle_sha256, rules_signed, atlas_release,
           vocabulary_version, input_graph, input_sha256, output, output_sha256, applies_count,
           undetermined_count, score, potential_score, rating, potential_rating)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)",
    )
    .bind(id)
    .bind(asset_id)
    .bind(trigger.as_str())
    .bind(actor.user_id)
    .bind(actor.token_id)
    .bind(&rules.engine_version)
    .bind(to_i32(rules.scoring_version)?)
    .bind(&rules.bundle_sha256[..])
    .bind(rules.signed)
    .bind(&rules.atlas_release)
    .bind(to_i32(rules.vocabulary_version)?)
    .bind(&graph)
    .bind(&run.input_sha256[..])
    .bind(&run.output)
    .bind(&run.output_sha256[..])
    .bind(to_i32(run.applies_count)?)
    .bind(to_i32(run.undetermined_count)?)
    .bind(to_i32(run.score)?)
    .bind(to_i32(run.potential_score)?)
    .bind(&run.rating)
    .bind(&run.potential_rating)
    .execute(tx.conn())
    .await?;

    let f = &run.findings;
    let missing: Vec<String> = f
        .iter()
        .map(|x| serde_json::to_string(&x.missing_attributes).unwrap_or_else(|_| "[]".into()))
        .collect();
    sqlx::query(
        "INSERT INTO assessment_findings (assessment_id, asset_id, technique_id, rule_id, status,
           severity, atlas_release, missing_attributes)
         SELECT $1, $2, t, r, s, v, $3, ARRAY(SELECT jsonb_array_elements_text(m::jsonb))
         FROM unnest($4::text[], $5::text[], $6::text[], $7::text[], $8::text[]) AS x(t, r, s, v, m)",
    )
    .bind(id)
    .bind(asset_id)
    .bind(&rules.atlas_release)
    .bind(f.iter().map(|x| x.technique_id.as_str()).collect::<Vec<_>>())
    .bind(f.iter().map(|x| x.rule_id.as_str()).collect::<Vec<_>>())
    .bind(f.iter().map(|x| x.status.as_str()).collect::<Vec<_>>())
    .bind(f.iter().map(|x| x.severity.as_str()).collect::<Vec<_>>())
    .bind(&missing)
    .execute(tx.conn())
    .await?;

    // Snapshot over live assets, each with its latest assessment (B11 step 6). Technique counts
    // count assets: a technique applies to an asset if any of its findings applies.
    sqlx::query(
        "WITH latest AS (
           SELECT DISTINCT ON (a.asset_id) a.id, a.rule_bundle_sha256, a.score, a.potential_score, a.rating
           FROM assessments a
           JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id AND s.deleted_at IS NULL
           ORDER BY a.asset_id, a.created_at DESC, a.id DESC),
         per_technique AS (
           SELECT f.technique_id, bool_or(f.status = 'applies') AS applies
           FROM assessment_findings f JOIN latest l ON l.id = f.assessment_id
           GROUP BY f.assessment_id, f.technique_id)
         INSERT INTO assessment_snapshots (id, assessment_id, reason, rule_bundle_sha256, atlas_release,
           scoring_version, assets_total, assets_assessed, assets_on_old_rules, score_total,
           potential_score_total, rating_counts, technique_counts)
         SELECT $1, $2, 'assessment', $3, $4, $5,
           (SELECT count(*) FROM assets WHERE deleted_at IS NULL)::int,
           (SELECT count(*) FROM latest)::int,
           (SELECT count(*) FROM latest WHERE rule_bundle_sha256 <> $3)::int,
           (SELECT coalesce(sum(score), 0) FROM latest)::int,
           (SELECT coalesce(sum(potential_score), 0) FROM latest)::int,
           (SELECT jsonb_build_object(
              'critical', count(*) FILTER (WHERE rating = 'critical'),
              'high', count(*) FILTER (WHERE rating = 'high'),
              'medium', count(*) FILTER (WHERE rating = 'medium'),
              'low', count(*) FILTER (WHERE rating = 'low'),
              'none', count(*) FILTER (WHERE rating = 'none')) FROM latest),
           (SELECT coalesce(jsonb_object_agg(technique_id, jsonb_build_object('applies', ap, 'undetermined', un)), '{}')
            FROM (SELECT technique_id, count(*) FILTER (WHERE applies) AS ap,
                         count(*) FILTER (WHERE NOT applies) AS un
                  FROM per_technique GROUP BY technique_id) t)",
    )
    .bind(Uuid::now_v7())
    .bind(id)
    .bind(&rules.bundle_sha256[..])
    .bind(&rules.atlas_release)
    .bind(to_i32(rules.scoring_version)?)
    .execute(tx.conn())
    .await?;

    audit::record(
        tx,
        actor,
        AuditAction::AssessmentRun,
        Some(Target::new("assessment", id)),
        Outcome::Success,
        json!({ "asset_id": asset_id, "score": run.score, "rating": run.rating, "rule_set_version": rules.version }),
    )
    .await?;
    get_summary(tx, id).await
}

async fn get_summary(tx: &mut TenantTx<'_>, id: Uuid) -> Result<AssessmentSummary, DbError> {
    let r: SummaryRow = sqlx::query_as(
        "SELECT a.id, a.asset_id, s.type AS asset_type, s.name AS asset_name, a.created_at, a.trigger,
                r.id AS rs_id, r.version AS rs_version, a.rule_bundle_sha256, a.rules_signed,
                a.atlas_release, a.engine_version, a.scoring_version, a.applies_count,
                a.undetermined_count, a.score, a.potential_score, a.rating, a.potential_rating
         FROM assessments a
         JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id
         JOIN rule_sets r ON r.bundle_sha256 = a.rule_bundle_sha256
         WHERE a.id = $1",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    Ok(r.into())
}

/// The latest assessment of a live asset, with `is_current` and `stale_reasons`.
pub async fn get_profile(
    tx: &mut TenantTx<'_>,
    engine: &dyn Engine,
    asset_id: Uuid,
) -> Result<Profile, DbError> {
    let graph = build_input_graph(tx, asset_id).await?;
    let latest: Option<(Uuid, Vec<u8>, Vec<u8>, Value)> = sqlx::query_as(
        "SELECT id, rule_bundle_sha256, input_sha256, output FROM assessments
         WHERE asset_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(asset_id)
    .fetch_optional(tx.conn())
    .await?;
    let Some((id, bundle, input, output)) = latest else {
        return Err(DbError::NotAssessed);
    };
    let mut stale_reasons = Vec::new();
    if bundle[..] != engine.rule_set().bundle_sha256[..] {
        stale_reasons.push("rules_changed");
    }
    // A graph that no longer validates also counts as changed input.
    if engine
        .input_sha256(&graph)
        .map(|h| h[..] != input[..])
        .unwrap_or(true)
    {
        stale_reasons.push("inputs_changed");
    }
    Ok(Profile {
        summary: get_summary(tx, id).await?,
        output,
        is_current: stale_reasons.is_empty(),
        stale_reasons,
    })
}

/// Assessments of a live asset, newest first.
pub async fn list_assessments(
    tx: &mut TenantTx<'_>,
    asset_id: Uuid,
    page: PageReq,
) -> Result<Page<AssessmentSummary>, DbError> {
    let live: i64 =
        sqlx::query_scalar("SELECT count(*) FROM assets WHERE id = $1 AND deleted_at IS NULL")
            .bind(asset_id)
            .fetch_one(tx.conn())
            .await?;
    if live == 0 {
        return Err(DbError::NotFound);
    }
    let rows: Vec<SummaryRow> = sqlx::query_as(
        "SELECT a.id, a.asset_id, s.type AS asset_type, s.name AS asset_name, a.created_at, a.trigger,
                r.id AS rs_id, r.version AS rs_version, a.rule_bundle_sha256, a.rules_signed,
                a.atlas_release, a.engine_version, a.scoring_version, a.applies_count,
                a.undetermined_count, a.score, a.potential_score, a.rating, a.potential_rating
         FROM assessments a
         JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id
         JOIN rule_sets r ON r.bundle_sha256 = a.rule_bundle_sha256
         WHERE a.asset_id = $1
           AND ($2::uuid IS NULL OR (a.created_at, a.id) < (SELECT created_at, id FROM assessments WHERE id = $2))
         ORDER BY a.created_at DESC, a.id DESC LIMIT $3",
    )
    .bind(asset_id)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<AssessmentSummary> = rows.into_iter().map(Into::into).collect();
    Ok(Page::from_rows(rows, page, |a| a.id))
}

/// One assessment in full, also for soft-deleted assets.
pub async fn get_assessment(tx: &mut TenantTx<'_>, id: Uuid) -> Result<AssessmentDetail, DbError> {
    let (input_graph, output, input_sha, output_sha): (Value, Value, Vec<u8>, Vec<u8>) = sqlx::query_as(
        "SELECT input_graph, output, input_sha256, output_sha256 FROM assessments WHERE id = $1",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    Ok(AssessmentDetail {
        summary: get_summary(tx, id).await?,
        input_graph,
        output,
        input_sha256: hex(&input_sha),
        output_sha256: hex(&output_sha),
    })
}

/// Findings from each live asset's latest assessment, by technique, asset, rule.
pub async fn list_findings(
    tx: &mut TenantTx<'_>,
    f: &FindingFilter,
    limit: u32,
    after: Option<&FindingCursor>,
) -> Result<(Vec<FindingEntry>, Option<FindingCursor>), DbError> {
    let page = PageReq { limit, after: None };
    let rows: Vec<(
        Uuid,
        Uuid,
        String,
        String,
        String,
        String,
        String,
        String,
        Vec<String>,
    )> = sqlx::query_as(
        "WITH latest AS (
           SELECT DISTINCT ON (a.asset_id) a.id, a.asset_id
           FROM assessments a
           JOIN assets s ON s.tenant_id = a.tenant_id AND s.id = a.asset_id AND s.deleted_at IS NULL
           ORDER BY a.asset_id, a.created_at DESC, a.id DESC)
         SELECT f.assessment_id, f.asset_id, s.type, s.name, f.technique_id, f.rule_id, f.status,
                f.severity, f.missing_attributes
         FROM assessment_findings f
         JOIN latest l ON l.id = f.assessment_id
         JOIN assets s ON s.tenant_id = f.tenant_id AND s.id = f.asset_id
         WHERE ($1::text IS NULL OR f.technique_id = $1)
           AND ($2::text IS NULL OR f.status = $2)
           AND ($3::text IS NULL OR f.severity = $3)
           AND ($4::uuid IS NULL OR f.asset_id = $4)
           AND ($5::text IS NULL OR (f.technique_id, f.asset_id, f.rule_id) > ($5, $6::uuid, $7))
         ORDER BY f.technique_id, f.asset_id, f.rule_id LIMIT $8",
    )
    .bind(&f.technique_id)
    .bind(&f.status)
    .bind(&f.severity)
    .bind(f.asset_id)
    .bind(after.map(|c| c.technique_id.as_str()))
    .bind(after.map(|c| c.asset_id))
    .bind(after.map(|c| c.rule_id.as_str()))
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let mut items: Vec<FindingEntry> = rows
        .into_iter()
        .map(|r| FindingEntry {
            assessment_id: r.0,
            asset: AssetRef {
                id: r.1,
                asset_type: r.2,
                name: r.3,
            },
            technique_id: r.4,
            rule_id: r.5,
            status: r.6,
            severity: r.7,
            missing_attributes: r.8,
        })
        .collect();
    let limit = usize::try_from(page.fetch() - 1).unwrap_or(50);
    let more = items.len() > limit;
    items.truncate(limit);
    let next = if more {
        items.last().map(|l| FindingCursor {
            technique_id: l.technique_id.clone(),
            asset_id: l.asset.id,
            rule_id: l.rule_id.clone(),
        })
    } else {
        None
    };
    Ok((items, next))
}

/// Snapshots, newest first, optionally within `[from, to)`.
pub async fn list_snapshots(
    tx: &mut TenantTx<'_>,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
    page: PageReq,
) -> Result<Page<Snapshot>, DbError> {
    let rows: Vec<SnapshotRow> = sqlx::query_as(
        "SELECT n.id, n.created_at, n.assessment_id, n.reason, r.id AS rs_id, r.version AS rs_version,
                n.rule_bundle_sha256, (s.bundle_sha256 IS NOT NULL) AS signed, n.atlas_release,
                n.scoring_version, n.assets_total, n.assets_assessed, n.assets_on_old_rules,
                n.score_total, n.potential_score_total, n.rating_counts, n.technique_counts
         FROM assessment_snapshots n
         JOIN rule_sets r ON r.bundle_sha256 = n.rule_bundle_sha256
         LEFT JOIN signoffs s ON s.bundle_sha256 = n.rule_bundle_sha256
         WHERE ($1::timestamptz IS NULL OR n.created_at >= $1)
           AND ($2::timestamptz IS NULL OR n.created_at < $2)
           AND ($3::uuid IS NULL OR (n.created_at, n.id) < (SELECT created_at, id FROM assessment_snapshots WHERE id = $3))
         ORDER BY n.created_at DESC, n.id DESC LIMIT $4",
    )
    .bind(from)
    .bind(to)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<Snapshot> = rows.into_iter().map(Into::into).collect();
    Ok(Page::from_rows(rows, page, |s| s.id))
}

#[derive(sqlx::FromRow)]
struct SnapshotRow {
    id: Uuid,
    created_at: DateTime<Utc>,
    assessment_id: Uuid,
    reason: String,
    rs_id: String,
    rs_version: String,
    rule_bundle_sha256: Vec<u8>,
    signed: bool,
    atlas_release: String,
    scoring_version: i32,
    assets_total: i32,
    assets_assessed: i32,
    assets_on_old_rules: i32,
    score_total: i32,
    potential_score_total: i32,
    rating_counts: Value,
    technique_counts: Value,
}

impl From<SnapshotRow> for Snapshot {
    fn from(r: SnapshotRow) -> Self {
        Snapshot {
            id: r.id,
            created_at: r.created_at,
            assessment_id: r.assessment_id,
            reason: r.reason,
            rule_set: RuleSetRef {
                id: r.rs_id,
                version: r.rs_version,
                bundle_sha256: hex(&r.rule_bundle_sha256),
                signed: r.signed,
            },
            atlas_release: r.atlas_release,
            scoring_version: r.scoring_version,
            assets_total: r.assets_total,
            assets_assessed: r.assets_assessed,
            assets_on_old_rules: r.assets_on_old_rules,
            score_total: r.score_total,
            potential_score_total: r.potential_score_total,
            rating_counts: r.rating_counts,
            technique_counts: r.technique_counts,
        }
    }
}
