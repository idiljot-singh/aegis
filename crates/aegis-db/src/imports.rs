//! Config import review queue (phase 2b handoff, Part D; ADR 0031). A run stores the file's name,
//! size and SHA-256, never its bytes. Proposals change the inventory only when confirmed, through
//! the same functions as a manual edit.
//!
//! Payload asset references are `"target"` (the run's target asset) or `{ "seq": n }` (the asset
//! of the run's `create_asset` proposal `n`: its matched or created asset).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::assessments::{self, Trigger};
use crate::assets::{self, NewAsset, Source};
use crate::audit::{self, AuditAction, Outcome, Target};
use crate::engine::Engine;
use crate::{Actor, ActorKind, DbError, Page, PageReq, TenantTx};

const MAX_PROPOSALS: usize = 2000;

/// A new run.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct NewRun {
    /// `mcp_config`, `tools_list` or `oauth_scopes`.
    pub kind: String,
    /// 1 to 120 characters.
    pub file_name: String,
    /// Lowercase hex.
    pub file_sha256: String,
    pub file_size: i32,
    pub target_asset_id: Option<Uuid>,
    /// JSON array.
    pub notes: Value,
}

/// A new proposal, in run order (parents first).
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct NewProposal {
    pub op: String,
    pub payload: Value,
    /// Index of the `create_asset` it depends on.
    pub parent_seq: Option<usize>,
    /// JSON array.
    pub notes: Value,
}

/// A run.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct ImportRun {
    pub id: Uuid,
    pub kind: String,
    pub file_name: String,
    pub file_sha256: String,
    pub file_size: i32,
    pub target_asset_id: Option<Uuid>,
    pub notes: Value,
    pub created_by_user_id: Option<Uuid>,
    pub created_by_token_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    /// Proposals in the run.
    pub proposal_count: i64,
    /// Proposals still `new`.
    pub open_count: i64,
}

/// A proposal with the current value of the fact it would change (`set_attribute` only).
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct ImportProposal {
    pub id: Uuid,
    pub seq: i32,
    pub op: String,
    pub payload: Value,
    pub parent_id: Option<Uuid>,
    pub matched_asset_id: Option<Uuid>,
    pub notes: Value,
    pub status: String,
    pub decided_by_user_id: Option<Uuid>,
    pub decided_at: Option<DateTime<Utc>>,
    #[sqlx(skip)]
    pub current_value: Option<Value>,
}

/// A run with its proposals.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct ImportDetail {
    #[serde(flatten)]
    pub run: ImportRun,
    pub proposals: Vec<ImportProposal>,
}

/// The result of [`decide`].
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct Decided {
    pub proposals: Vec<ImportProposal>,
    /// Assets re-assessed in the same transaction.
    pub reassessed: Vec<Uuid>,
}

macro_rules! run_cols {
    () => {
        "r.id, r.kind, r.file_name, r.file_sha256, r.file_size, r.target_asset_id,
    r.notes, r.created_by_user_id, r.created_by_token_id, r.created_at,
    (SELECT count(*) FROM import_proposals p WHERE p.run_id = r.id) AS proposal_count,
    (SELECT count(*) FROM import_proposals p WHERE p.run_id = r.id AND p.status = 'new') AS open_count"
    };
}

/// The asset a payload reference points at.
fn resolve(r: &Value, target: Option<Uuid>, matched: &[Option<Uuid>]) -> Option<Uuid> {
    if r.as_str() == Some("target") {
        return target;
    }
    let n = usize::try_from(r.get("seq")?.as_u64()?).ok()?;
    matched.get(n).copied().flatten()
}

/// The `seq` references of a payload.
fn refs(payload: &Value) -> Vec<usize> {
    ["asset", "from", "to"]
        .iter()
        .filter_map(|k| payload.get(k)?.get("seq")?.as_u64())
        .filter_map(|n| usize::try_from(n).ok())
        .collect()
}

fn strings(v: &Value) -> BTreeSet<&str> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

async fn live(tx: &mut TenantTx<'_>, id: Uuid) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM assets WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?)
}

/// Store a run and its proposals in one transaction; match `create_asset` proposals to live assets
/// (I5); audit `import.create`. The target, if any, must be a live asset.
pub async fn create_import(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    run: &NewRun,
    proposals: &[NewProposal],
) -> Result<Uuid, DbError> {
    if proposals.len() > MAX_PROPOSALS {
        return Err(DbError::invalid(
            "too_many_items",
            "at most 2000 proposals per run",
        ));
    }
    if let Some(t) = run.target_asset_id
        && !live(tx, t).await?
    {
        return Err(DbError::NotFound);
    }
    let run_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO import_runs (id, kind, file_name, file_sha256, file_size, target_asset_id, notes,
                                  created_by_user_id, created_by_token_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(run_id)
    .bind(&run.kind)
    .bind(&run.file_name)
    .bind(&run.file_sha256)
    .bind(run.file_size)
    .bind(run.target_asset_id)
    .bind(&run.notes)
    .bind(actor.user_id)
    .bind(actor.token_id)
    .execute(tx.conn())
    .await?;
    let mut ids: Vec<Uuid> = Vec::with_capacity(proposals.len());
    let mut matched: Vec<Option<Uuid>> = Vec::with_capacity(proposals.len());
    for (seq, p) in proposals.iter().enumerate() {
        let mut notes = p.notes.as_array().cloned().unwrap_or_default();
        let mut m = None;
        if p.op == "create_asset" {
            let found: Vec<Uuid> = sqlx::query_scalar(
                "SELECT id FROM assets WHERE deleted_at IS NULL AND type = $1
                   AND lower(btrim(name)) = lower(btrim($2)) ORDER BY id LIMIT 2",
            )
            .bind(p.payload["type"].as_str().unwrap_or_default())
            .bind(p.payload["name"].as_str().unwrap_or_default())
            .fetch_all(tx.conn())
            .await?;
            match found.as_slice() {
                [one] => m = Some(*one),
                [] => {}
                _ => notes.push(json!({ "code": "several_matches" })),
            }
        } else if p.op == "set_attribute"
            && p.payload["value"].is_array()
            && let Some(a) = resolve(&p.payload["asset"], run.target_asset_id, &matched)
        {
            let cur: Option<Value> = sqlx::query_scalar(
                "SELECT value FROM asset_attributes WHERE asset_id = $1 AND name = $2",
            )
            .bind(a)
            .bind(p.payload["name"].as_str().unwrap_or_default())
            .fetch_optional(tx.conn())
            .await?;
            if let Some(cur) = cur {
                let new = strings(&p.payload["value"]);
                let kept: Vec<&str> = strings(&cur)
                    .into_iter()
                    .filter(|v| !new.contains(v))
                    .collect();
                if !kept.is_empty() {
                    notes.push(json!({ "code": "user_values_kept", "values": kept }));
                }
            }
        }
        let id = Uuid::now_v7();
        let seq_i = i32::try_from(seq).map_err(|_| DbError::Internal("seq out of range".into()))?;
        sqlx::query(
            "INSERT INTO import_proposals (id, run_id, seq, op, payload, parent_id, matched_asset_id, notes)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(run_id)
        .bind(seq_i)
        .bind(&p.op)
        .bind(&p.payload)
        .bind(p.parent_seq.and_then(|n| ids.get(n).copied()))
        .bind(m)
        .bind(Value::Array(notes))
        .execute(tx.conn())
        .await?;
        ids.push(id);
        matched.push(m);
    }
    audit::record(
        tx,
        actor,
        AuditAction::ImportCreate,
        Some(Target::new("import_run", run_id)),
        Outcome::Success,
        json!({ "kind": run.kind, "file_name": run.file_name, "file_sha256": run.file_sha256,
                "file_size": run.file_size, "proposals": proposals.len() }),
    )
    .await?;
    Ok(run_id)
}

/// Runs, newest first.
pub async fn list_imports(
    tx: &mut TenantTx<'_>,
    page: PageReq,
) -> Result<Page<ImportRun>, DbError> {
    let rows: Vec<ImportRun> = sqlx::query_as(concat!(
        "SELECT ",
        run_cols!(),
        " FROM import_runs r
         WHERE ($1::uuid IS NULL OR (r.created_at, r.id) < (SELECT created_at, id FROM import_runs WHERE id = $1))
         ORDER BY r.created_at DESC, r.id DESC LIMIT $2"
    ))
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    Ok(Page::from_rows(rows, page, |r| r.id))
}

/// A run with its proposals in `seq` order and the current value of each `set_attribute` fact.
pub async fn get_import(tx: &mut TenantTx<'_>, id: Uuid) -> Result<ImportDetail, DbError> {
    let run: ImportRun = sqlx::query_as(concat!(
        "SELECT ",
        run_cols!(),
        " FROM import_runs r WHERE r.id = $1"
    ))
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let mut proposals: Vec<ImportProposal> = sqlx::query_as(
        "SELECT id, seq, op, payload, parent_id, matched_asset_id, notes, status, decided_by_user_id, decided_at
         FROM import_proposals WHERE run_id = $1 ORDER BY seq",
    )
    .bind(id)
    .fetch_all(tx.conn())
    .await?;
    let matched: Vec<Option<Uuid>> = proposals.iter().map(|p| p.matched_asset_id).collect();
    let assets: Vec<Uuid> = proposals
        .iter()
        .filter(|p| p.op == "set_attribute")
        .filter_map(|p| resolve(&p.payload["asset"], run.target_asset_id, &matched))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let attrs: Vec<(Uuid, String, Value)> = sqlx::query_as(
        "SELECT asset_id, name, value FROM asset_attributes WHERE asset_id = ANY ($1)",
    )
    .bind(&assets)
    .fetch_all(tx.conn())
    .await?;
    let attrs: BTreeMap<(Uuid, String), Value> =
        attrs.into_iter().map(|(a, n, v)| ((a, n), v)).collect();
    for p in proposals.iter_mut().filter(|p| p.op == "set_attribute") {
        if let (Some(a), Some(n)) = (
            resolve(&p.payload["asset"], run.target_asset_id, &matched),
            p.payload["name"].as_str(),
        ) {
            p.current_value = attrs.get(&(a, n.to_owned())).cloned();
        }
    }
    Ok(ImportDetail { run, proposals })
}

/// Confirm and ignore proposals (Part D). Confirming a proposal confirms every `create_asset` it
/// refers to; ignoring a `create_asset` ignores every proposal that refers to it. Only `new`
/// proposals change. Confirmed proposals are applied in `seq` order through the asset, attribute
/// and link functions; afterwards every assessed asset whose input graph (two outgoing steps)
/// reaches a changed asset is re-assessed. Audit `import.decide`.
pub async fn decide(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    engine: &dyn Engine,
    run_id: Uuid,
    confirm: &[Uuid],
    ignore: &[Uuid],
) -> Result<Decided, DbError> {
    let (target, file_name, sha): (Option<Uuid>, String, String) = sqlx::query_as(
        "SELECT target_asset_id, file_name, file_sha256 FROM import_runs WHERE id = $1 FOR UPDATE",
    )
    .bind(run_id)
    .fetch_one(tx.conn())
    .await?;
    let rows: Vec<(Uuid, String, Value, Option<Uuid>, String)> = sqlx::query_as(
        "SELECT id, op, payload, matched_asset_id, status FROM import_proposals
         WHERE run_id = $1 ORDER BY seq FOR UPDATE",
    )
    .bind(run_id)
    .fetch_all(tx.conn())
    .await?;
    let index: BTreeMap<Uuid, usize> = rows.iter().enumerate().map(|(i, r)| (r.0, i)).collect();
    let pick = |ids: &[Uuid]| -> Result<BTreeSet<usize>, DbError> {
        ids.iter()
            .map(|id| {
                index.get(id).copied().ok_or_else(|| {
                    DbError::invalid("validation_failed", "unknown proposal for this run")
                })
            })
            .collect()
    };
    let mut conf = pick(confirm)?;
    let mut ign = pick(ignore)?;
    for i in conf.clone() {
        conf.extend(refs(&rows[i].2).into_iter().filter(|n| *n < rows.len()));
    }
    for (i, r) in rows.iter().enumerate() {
        if refs(&r.2).iter().any(|n| ign.contains(n)) {
            ign.insert(i);
        }
    }
    let is_new = |i: &usize| rows[*i].4 == "new";
    conf.retain(is_new);
    ign.retain(is_new);
    if !conf.is_disjoint(&ign) {
        return Err(DbError::invalid(
            "validation_failed",
            "a proposal would be both confirmed and ignored",
        ));
    }
    let source_ref = format!("{file_name} sha256:{sha}");
    let mut matched: Vec<Option<Uuid>> = rows.iter().map(|r| r.3).collect();
    let mut touched = BTreeSet::new();
    for &i in &conf {
        let (_, op, payload, _, _) = &rows[i];
        let missing = || DbError::Conflict("parent_ignored");
        match op.as_str() {
            "create_asset" => {
                let keep = match matched[i] {
                    Some(m) => live(tx, m).await?,
                    None => false,
                };
                if !keep {
                    let a = assets::create_asset(
                        tx,
                        actor,
                        engine,
                        &NewAsset {
                            asset_type: payload["type"].as_str().unwrap_or_default().to_owned(),
                            name: payload["name"].as_str().unwrap_or_default().to_owned(),
                            description: payload["description"]
                                .as_str()
                                .unwrap_or_default()
                                .to_owned(),
                            owner_user_id: None,
                            tags: Vec::new(),
                            attributes: BTreeMap::new(),
                            source: Source::Scan,
                        },
                    )
                    .await?;
                    matched[i] = Some(a.id);
                    touched.insert(a.id);
                }
            }
            "set_attribute" => {
                let a = resolve(&payload["asset"], target, &matched).ok_or_else(missing)?;
                let name = payload["name"].as_str().unwrap_or_default();
                if assets::import_attribute(
                    tx,
                    actor,
                    engine,
                    a,
                    name,
                    &payload["value"],
                    &source_ref,
                )
                .await?
                {
                    touched.insert(a);
                }
            }
            _ => {
                let from = resolve(&payload["from"], target, &matched).ok_or_else(missing)?;
                let to = resolve(&payload["to"], target, &matched).ok_or_else(missing)?;
                let rel = payload["rel"].as_str().unwrap_or_default();
                let exists: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM asset_links WHERE from_asset_id = $1 AND rel = $2 AND to_asset_id = $3)",
                )
                .bind(from)
                .bind(rel)
                .bind(to)
                .fetch_one(tx.conn())
                .await?;
                if !exists {
                    assets::create_link(tx, actor, engine, from, rel, to).await?;
                    touched.extend([from, to]);
                }
            }
        }
        sqlx::query(
            "UPDATE import_proposals SET status = 'confirmed', matched_asset_id = $2,
                    decided_by_user_id = $3, decided_at = now() WHERE id = $1",
        )
        .bind(rows[i].0)
        .bind(matched[i])
        .bind(actor.user_id)
        .execute(tx.conn())
        .await?;
    }
    let ignored: Vec<Uuid> = ign.iter().map(|i| rows[*i].0).collect();
    sqlx::query(
        "UPDATE import_proposals SET status = 'ignored', decided_by_user_id = $2, decided_at = now()
         WHERE id = ANY ($1)",
    )
    .bind(&ignored)
    .bind(actor.user_id)
    .execute(tx.conn())
    .await?;
    let touched: Vec<Uuid> = touched.into_iter().collect();
    let reassessed: Vec<Uuid> = sqlx::query_scalar(
        "WITH RECURSIVE up (id, d) AS (
           SELECT unnest($1::uuid[]), 0
           UNION SELECT l.from_asset_id, up.d + 1 FROM asset_links l JOIN up ON l.to_asset_id = up.id WHERE up.d < 2)
         SELECT DISTINCT a.id FROM up JOIN assets a ON a.id = up.id
         WHERE a.deleted_at IS NULL AND EXISTS (SELECT 1 FROM assessments s WHERE s.asset_id = a.id)
         ORDER BY a.id",
    )
    .bind(&touched)
    .fetch_all(tx.conn())
    .await?;
    let trigger = if actor.kind == ActorKind::ApiToken {
        Trigger::Api
    } else {
        Trigger::Manual
    };
    for a in &reassessed {
        assessments::run_assessment(tx, engine, *a, trigger, actor).await?;
    }
    audit::record(
        tx,
        actor,
        AuditAction::ImportDecide,
        Some(Target::new("import_run", run_id)),
        Outcome::Success,
        json!({ "confirmed": conf.len(), "ignored": ignored.len(), "reassessed": reassessed.len() }),
    )
    .await?;
    Ok(Decided {
        proposals: get_import(tx, run_id).await?.proposals,
        reassessed,
    })
}
