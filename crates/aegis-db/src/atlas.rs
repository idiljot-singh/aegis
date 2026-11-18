//! Read-only ATLAS tables (global, no tenant). All text is untrusted and returned verbatim.

use chrono::NaiveDate;
use serde_json::Value;

use crate::{DbError, GlobalTx, hex, like_pattern};

/// A page keyed by ATLAS ID: `after` is the last ID of the previous page.
#[derive(Debug, Clone, Default)]
pub struct IdPage {
    /// 1 to 200; 0 means 50.
    pub limit: u32,
    /// Last ID of the previous page.
    pub after: Option<String>,
}

impl IdPage {
    fn fetch(&self) -> i64 {
        crate::PageReq {
            limit: self.limit,
            after: None,
        }
        .fetch()
    }
}

/// Rows plus the next cursor.
#[derive(Debug, Clone, serde::Serialize)]
pub struct IdPageResult<T> {
    /// Rows.
    pub items: Vec<T>,
    /// Last ID when more rows exist.
    pub next: Option<String>,
}

fn paged<T>(mut rows: Vec<T>, p: &IdPage, id: impl Fn(&T) -> String) -> IdPageResult<T> {
    let limit = usize::try_from(p.fetch() - 1).unwrap_or(50);
    let more = rows.len() > limit;
    rows.truncate(limit);
    let next = if more { rows.last().map(id) } else { None };
    IdPageResult { items: rows, next }
}

/// A loaded release.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Release {
    pub release: String,
    pub format_version: String,
    pub modified: NaiveDate,
    pub sha256: String,
    /// The release compiled into this build.
    pub current: bool,
}

/// A tactic.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct TacticRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub position: i32,
}

/// A technique in a list.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct TechniqueRow {
    pub id: String,
    pub name: String,
    pub maturity: String,
    pub platforms: Vec<String>,
    pub tactic_ids: Vec<String>,
    pub parent_id: Option<String>,
}

/// `{ id, name, description }` for related objects.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct Related {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// One technique in full.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct TechniqueDetail {
    pub id: String,
    pub name: String,
    pub description: String,
    pub refs: Value,
    pub maturity: String,
    pub platforms: Vec<String>,
    pub tactic_ids: Vec<String>,
    pub parent_id: Option<String>,
    pub subtechnique_ids: Vec<String>,
    /// Link descriptions, not the mitigations' own descriptions.
    pub mitigations: Vec<Related>,
    pub case_study_ids: Vec<String>,
}

/// A mitigation in a list.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct MitigationRow {
    pub id: String,
    pub name: String,
    pub categories: Vec<String>,
    pub lifecycle_phases: Vec<String>,
}

/// One mitigation in full.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct MitigationDetail {
    pub id: String,
    pub name: String,
    pub description: String,
    pub refs: Value,
    pub categories: Vec<String>,
    pub lifecycle_phases: Vec<String>,
    /// Link descriptions.
    pub techniques: Vec<Related>,
}

/// A case study in a list.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct CaseStudyRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub start_date: NaiveDate,
}

/// One case study in full.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct CaseStudyDetail {
    pub id: String,
    pub name: String,
    pub description: String,
    pub refs: Value,
    pub kind: String,
    pub target: String,
    pub actor: Option<String>,
    pub reporter: Option<String>,
    pub start_date: NaiveDate,
    pub start_granularity: String,
    pub end_date: Option<NaiveDate>,
    pub end_granularity: Option<String>,
    pub procedure: Value,
    pub technique_ids: Vec<String>,
    pub created: NaiveDate,
    pub modified: NaiveDate,
}

async fn release_exists(tx: &mut GlobalTx<'_>, release: &str) -> Result<(), DbError> {
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM atlas_versions WHERE release = $1")
        .bind(release)
        .fetch_one(tx.conn())
        .await?;
    if n == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Loaded releases, newest first.
pub async fn list_releases(tx: &mut GlobalTx<'_>) -> Result<Vec<Release>, DbError> {
    let rows: Vec<(String, String, NaiveDate, Vec<u8>)> = sqlx::query_as(
        "SELECT release, format_version, modified, sha256 FROM atlas_versions ORDER BY release DESC",
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| Release {
            current: r.0 == aegis_data::PINNED_RELEASE,
            release: r.0,
            format_version: r.1,
            modified: r.2,
            sha256: hex(&r.3),
        })
        .collect())
}

/// C3 step 4: whether `rule_sets` holds the compiled bundle.
pub async fn rule_set_exists(
    tx: &mut GlobalTx<'_>,
    bundle_sha256: &[u8; 32],
) -> Result<bool, DbError> {
    Ok(
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM rule_sets WHERE bundle_sha256 = $1)")
            .bind(bundle_sha256.as_slice())
            .fetch_one(tx.conn())
            .await?,
    )
}

/// Tactics in matrix order.
pub async fn list_tactics(tx: &mut GlobalTx<'_>, release: &str) -> Result<Vec<TacticRow>, DbError> {
    release_exists(tx, release).await?;
    Ok(sqlx::query_as(
        "SELECT id, name, description, position FROM atlas_tactics WHERE release = $1 ORDER BY position",
    )
    .bind(release)
    .fetch_all(tx.conn())
    .await?)
}

/// Filters for [`list_techniques`].
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct TechniqueFilter {
    pub q: Option<String>,
    pub tactic_id: Option<String>,
    pub parent_id: Option<String>,
}

/// Techniques by ID.
pub async fn list_techniques(
    tx: &mut GlobalTx<'_>,
    release: &str,
    f: &TechniqueFilter,
    page: &IdPage,
) -> Result<IdPageResult<TechniqueRow>, DbError> {
    release_exists(tx, release).await?;
    let rows: Vec<TechniqueRow> = sqlx::query_as(
        "SELECT id, name, maturity, platforms, tactic_ids, parent_id FROM atlas_techniques
         WHERE release = $1
           AND ($2::text IS NULL OR name ILIKE $2 OR id ILIKE $2)
           AND ($3::text IS NULL OR $3 = ANY (tactic_ids))
           AND ($4::text IS NULL OR parent_id = $4)
           AND ($5::text IS NULL OR id > $5)
         ORDER BY id LIMIT $6",
    )
    .bind(release)
    .bind(f.q.as_deref().map(like_pattern))
    .bind(&f.tactic_id)
    .bind(&f.parent_id)
    .bind(&page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    Ok(paged(rows, page, |t| t.id.clone()))
}

/// One technique with sub-techniques, mitigations and case studies.
pub async fn get_technique(
    tx: &mut GlobalTx<'_>,
    release: &str,
    id: &str,
) -> Result<TechniqueDetail, DbError> {
    let r: (
        String,
        String,
        String,
        Value,
        String,
        Vec<String>,
        Vec<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT id, name, description, refs, maturity, platforms, tactic_ids, parent_id
         FROM atlas_techniques WHERE release = $1 AND id = $2",
    )
    .bind(release)
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let subtechnique_ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM atlas_techniques WHERE release = $1 AND parent_id = $2 ORDER BY id",
    )
    .bind(release)
    .bind(id)
    .fetch_all(tx.conn())
    .await?;
    let mitigations: Vec<Related> = sqlx::query_as(
        "SELECT m.id, m.name, l.description FROM atlas_mitigation_links l
         JOIN atlas_mitigations m ON m.release = l.release AND m.id = l.mitigation_id
         WHERE l.release = $1 AND l.technique_id = $2 ORDER BY m.id",
    )
    .bind(release)
    .bind(id)
    .fetch_all(tx.conn())
    .await?;
    let case_study_ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM atlas_case_studies WHERE release = $1 AND $2 = ANY (technique_ids) ORDER BY id",
    )
    .bind(release)
    .bind(id)
    .fetch_all(tx.conn())
    .await?;
    Ok(TechniqueDetail {
        id: r.0,
        name: r.1,
        description: r.2,
        refs: r.3,
        maturity: r.4,
        platforms: r.5,
        tactic_ids: r.6,
        parent_id: r.7,
        subtechnique_ids,
        mitigations,
        case_study_ids,
    })
}

/// Mitigations by ID.
pub async fn list_mitigations(
    tx: &mut GlobalTx<'_>,
    release: &str,
    q: Option<&str>,
    page: &IdPage,
) -> Result<IdPageResult<MitigationRow>, DbError> {
    release_exists(tx, release).await?;
    let rows: Vec<MitigationRow> = sqlx::query_as(
        "SELECT id, name, categories, lifecycle_phases FROM atlas_mitigations
         WHERE release = $1 AND ($2::text IS NULL OR name ILIKE $2 OR id ILIKE $2)
           AND ($3::text IS NULL OR id > $3)
         ORDER BY id LIMIT $4",
    )
    .bind(release)
    .bind(q.map(like_pattern))
    .bind(&page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    Ok(paged(rows, page, |m| m.id.clone()))
}

/// One mitigation with the techniques it applies to.
pub async fn get_mitigation(
    tx: &mut GlobalTx<'_>,
    release: &str,
    id: &str,
) -> Result<MitigationDetail, DbError> {
    let r: (String, String, String, Value, Vec<String>, Vec<String>) = sqlx::query_as(
        "SELECT id, name, description, refs, categories, lifecycle_phases
         FROM atlas_mitigations WHERE release = $1 AND id = $2",
    )
    .bind(release)
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let techniques: Vec<Related> = sqlx::query_as(
        "SELECT t.id, t.name, l.description FROM atlas_mitigation_links l
         JOIN atlas_techniques t ON t.release = l.release AND t.id = l.technique_id
         WHERE l.release = $1 AND l.mitigation_id = $2 ORDER BY t.id",
    )
    .bind(release)
    .bind(id)
    .fetch_all(tx.conn())
    .await?;
    Ok(MitigationDetail {
        id: r.0,
        name: r.1,
        description: r.2,
        refs: r.3,
        categories: r.4,
        lifecycle_phases: r.5,
        techniques,
    })
}

/// Case studies by ID, optionally those that employ a technique.
pub async fn list_case_studies(
    tx: &mut GlobalTx<'_>,
    release: &str,
    technique_id: Option<&str>,
    page: &IdPage,
) -> Result<IdPageResult<CaseStudyRow>, DbError> {
    release_exists(tx, release).await?;
    let rows: Vec<CaseStudyRow> = sqlx::query_as(
        "SELECT id, name, kind, start_date FROM atlas_case_studies
         WHERE release = $1 AND ($2::text IS NULL OR $2 = ANY (technique_ids))
           AND ($3::text IS NULL OR id > $3)
         ORDER BY id LIMIT $4",
    )
    .bind(release)
    .bind(technique_id)
    .bind(&page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    Ok(paged(rows, page, |c| c.id.clone()))
}

/// One case study, including its procedure.
pub async fn get_case_study(
    tx: &mut GlobalTx<'_>,
    release: &str,
    id: &str,
) -> Result<CaseStudyDetail, DbError> {
    Ok(sqlx::query_as(
        "SELECT id, name, description, refs, kind, target, actor, reporter, start_date, start_granularity,
                end_date, end_granularity, procedure, technique_ids, created, modified
         FROM atlas_case_studies WHERE release = $1 AND id = $2",
    )
    .bind(release)
    .bind(id)
    .fetch_one(tx.conn())
    .await?)
}
