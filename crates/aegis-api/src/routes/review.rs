//! Review, fact confirmation, heatmap, trends, comparison and crosswalks (handoff Part S, T, X).

use std::collections::BTreeMap;

use aegis_engine::crosswalk::{self, Crosswalk, Relation};
use aegis_engine::review::{self, Decision, Fix, Reason, Verdict};
use axum::extract::State;
use axum::response::Response;
use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::controls::one_of;
use super::tenant::ok;
use super::{Body, Check, Id, Key, Q, page, tx};
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;
use crate::{AppState, pending};

/// `POST /assets/{id}/attributes/confirm`: either `names` or `all: true`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmReq {
    /// 1 to 100 attribute names, no duplicates.
    pub names: Option<Vec<String>>,
    /// Confirm every attribute of the asset.
    pub all: Option<bool>,
}

/// `GET /assets/{id}/review`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AssetReviewQ {
    /// 1 to 50, default 10.
    pub fixes_limit: Option<u32>,
}

/// `GET /review`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReviewQ {
    /// `go`, `conditional`, `no_go` or `not_assessed`.
    pub verdict: Option<String>,
    /// 1 to 50, default 10.
    pub fixes_limit: Option<u32>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `GET /heatmap`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct HeatmapQ {
    /// One asset instead of the organisation.
    pub asset_id: Option<Uuid>,
}

/// `GET /trends`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TrendsQ {
    /// Default 90 days ago.
    pub from: Option<NaiveDate>,
    /// Default today; at most 3 years after `from`.
    pub to: Option<NaiveDate>,
    /// `day`, `week` (default) or `month`.
    pub bucket: Option<String>,
}

/// `GET /compare`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CompareQ {
    /// Earlier date.
    pub from: NaiveDate,
    /// Later date.
    pub to: NaiveDate,
    /// One asset.
    pub asset_id: Option<Uuid>,
    /// Default `true`.
    pub changed_only: Option<bool>,
    /// Cursor.
    pub cursor: Option<String>,
    /// 1 to 50, default 20.
    pub limit: Option<u32>,
}

fn fixes_limit(n: Option<u32>) -> ApiResult<u32> {
    match n {
        None => Ok(10),
        Some(n) if (1..=50).contains(&n) => Ok(n),
        Some(_) => Err(ApiError::field(
            "fixes_limit",
            "out_of_range",
            "fixes_limit must be 1 to 50",
        )),
    }
}

#[utoipa::path(post, path = "/api/v1/assets/{id}/attributes/confirm", tag = "assets",
    params(("id" = Uuid, Path)), request_body = ConfirmReq,
    responses((status = 200, body = s::Confirmed), (status = 404)))]
pub async fn confirm(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<ConfirmReq>,
) -> ApiResult<Response> {
    let names = match (&b.names, b.all) {
        (Some(n), None) => {
            if n.is_empty() {
                return Err(ApiError::field(
                    "names",
                    "length",
                    "names needs 1 to 100 entries",
                ));
            }
            let mut c = Check::default();
            c.tags("names", n, 100, 64);
            c.done()?;
            Some(n.as_slice())
        }
        (None, Some(true)) => None,
        _ => {
            return Err(ApiError::field(
                "body",
                "invalid",
                "give either names or all: true",
            ));
        }
    };
    let mut tx = tx(&st, &ctx).await?;
    let n = pending::confirm_facts(&mut tx, &ctx.actor(), id, names).await?;
    tx.commit().await?;
    ok(json!({ "confirmed": n }))
}

#[utoipa::path(get, path = "/api/v1/assets/{id}/review", tag = "review",
    params(("id" = Uuid, Path), AssetReviewQ),
    responses((status = 200, body = s::AssetReview), (status = 404)))]
pub async fn asset_review(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Q(q): Q<AssetReviewQ>,
) -> ApiResult<Response> {
    let n = fixes_limit(q.fixes_limit)?;
    let mut tx = tx(&st, &ctx).await?;
    let mut inputs = pending::review_inputs(&mut tx, Some(id)).await?;
    let inp = inputs.remove(&id).ok_or_else(ApiError::not_found)?;
    let r = review_one(&inp)?;
    let fixes: Vec<&Fix> = r.fixes.iter().take(n as usize).collect();
    ok(json!({
        "asset": inp.asset, "assessment_id": inp.assessment_id, "decision": r.decision,
        "fixes": fixes, "clearing_facts": r.clearing, "facts": inp.facts,
    }))
}

/// The S1 calculations for one asset.
struct Reviewed {
    decision: Decision,
    fixes: Vec<Fix>,
    clearing: Vec<Value>,
}

fn review_one(inp: &pending::ReviewInputs) -> ApiResult<Reviewed> {
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(e))?;
    let bundle = aegis_engine::bundled().map_err(|e| ApiError::internal(e))?;
    let decision = review::decide(&inp.rows, &inp.ctx);
    let fixes = review::rank_fixes(&inp.rows, atlas, &inp.controls);
    let mut clearing = Vec::new();
    if let Some(out) = &inp.output {
        for f in review::clearing_facts(out, bundle).map_err(|e| ApiError::internal(&e))? {
            let age = inp.facts.iter().find(|a| {
                a["asset_id"].as_str() == Some(f.asset_id.as_str())
                    && a["attribute"].as_str() == Some(f.attribute.as_str())
            });
            let mut v = serde_json::to_value(&f).map_err(|e| ApiError::internal(&e))?;
            if let Some(o) = v.as_object_mut() {
                o.insert(
                    "asset_name".into(),
                    age.map_or(Value::Null, |a| a["asset_name"].clone()),
                );
                o.insert(
                    "age_days".into(),
                    age.map_or(Value::Null, |a| a["age_days"].clone()),
                );
                o.insert(
                    "stale".into(),
                    Value::Bool(age.is_some_and(|a| a["stale"] == true)),
                );
            }
            clearing.push(v);
        }
    }
    Ok(Reviewed {
        decision,
        fixes,
        clearing,
    })
}

fn verdict_rank(v: Verdict) -> u8 {
    match v {
        Verdict::NoGo => 0,
        Verdict::Conditional => 1,
        Verdict::Go => 2,
        Verdict::NotAssessed => 3,
    }
}

fn verdict_str(v: Verdict) -> &'static str {
    match v {
        Verdict::NoGo => "no_go",
        Verdict::Conditional => "conditional",
        Verdict::Go => "go",
        Verdict::NotAssessed => "not_assessed",
    }
}

/// `GET /review` from per-asset inputs (S4). `counts` and `fixes` cover every asset.
fn org_review_json(
    inputs: &BTreeMap<Uuid, pending::ReviewInputs>,
    verdict: Option<&str>,
    n: u32,
    p: aegis_db::PageReq,
) -> ApiResult<Value> {
    let mut counts = BTreeMap::from([
        ("go", 0u32),
        ("conditional", 0),
        ("no_go", 0),
        ("not_assessed", 0),
    ]);
    let mut all_fixes = Vec::new();
    let mut items = Vec::new();
    for (id, inp) in inputs {
        let r = review_one(inp)?;
        let v = r.decision.verdict;
        *counts.entry(verdict_str(v)).or_default() += 1;
        let blockers = r
            .decision
            .reasons
            .iter()
            .filter(|x| matches!(x, Reason::Blocker { .. } | Reason::AcceptedBlocker { .. }))
            .count();
        let (score, rating, potential, potential_rating) = match &inp.score {
            Some((s, r, p, pr)) => (json!(s), json!(r), json!(p), json!(pr)),
            None => (Value::Null, Value::Null, Value::Null, Value::Null),
        };
        let sort = (
            verdict_rank(v),
            std::cmp::Reverse(inp.score.as_ref().map_or(0, |s| s.0)),
            *id,
        );
        items.push((sort, verdict_str(v), json!({
            "asset": inp.asset, "verdict": verdict_str(v), "reasons_count": r.decision.reasons.len(),
            "blockers": blockers, "score": score, "rating": rating, "potential": potential,
            "potential_rating": potential_rating, "stale_facts": inp.ctx.stale_facts,
            "assessed_at": inp.assessed_at,
        })));
        all_fixes.push(r.fixes);
    }
    items.sort_by_key(|a| a.0);
    let items: Vec<(Uuid, Value)> = items
        .into_iter()
        .filter(|(_, v, _)| verdict.is_none_or(|f| f == *v))
        .map(|(k, _, j)| (k.2, j))
        .collect();
    let start = match p.after {
        None => 0,
        Some(a) => items
            .iter()
            .position(|(id, _)| *id == a)
            .map_or(items.len(), |i| i + 1),
    };
    let limit = if p.limit == 0 { 50 } else { p.limit as usize };
    let page: Vec<&(Uuid, Value)> = items.iter().skip(start).take(limit).collect();
    let next = (start + limit < items.len())
        .then(|| page.last().map(|(id, _)| super::cursor_enc(id.as_bytes())))
        .flatten();
    let mut fixes = review::sum_fixes(&all_fixes);
    fixes.truncate(n as usize);
    Ok(json!({
        "counts": counts, "fixes": fixes,
        "items": { "items": page.iter().map(|(_, j)| j).collect::<Vec<_>>(), "next_cursor": next },
    }))
}

#[utoipa::path(get, path = "/api/v1/review", tag = "review", params(ReviewQ),
    responses((status = 200, body = s::OrgReview)))]
pub async fn org_review(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<ReviewQ>,
) -> ApiResult<Response> {
    if let Some(v) = &q.verdict {
        one_of(
            "verdict",
            v,
            &["go", "conditional", "no_go", "not_assessed"],
        )?;
    }
    let n = fixes_limit(q.fixes_limit)?;
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    let inputs = pending::review_inputs(&mut tx, None).await?;
    ok(org_review_json(&inputs, q.verdict.as_deref(), n, p)?)
}

/// The full matrix of the pinned release (T1), with the scope's fields merged in.
fn heatmap_json(
    atlas: &aegis_data::Atlas,
    asset: Option<Value>,
    mut fields: BTreeMap<String, Value>,
) -> Value {
    let org = asset.is_none();
    let tactics: Vec<Value> = atlas
        .tactic_order()
        .iter()
        .enumerate()
        .filter_map(|(i, id)| atlas.tactic(id).map(|t| (i, t)))
        .map(|(i, t)| json!({ "id": t.id.as_str(), "name": t.name, "position": i + 1 }))
        .collect();
    let empty = if org {
        json!({ "applies": 0, "undetermined": 0, "defended": 0, "max_residual": 0 })
    } else {
        json!({ "status": null, "residual": null, "f": null, "counted": null })
    };
    let cells: Vec<Value> = atlas
        .techniques()
        .map(|t| {
            let mut c = json!({
                "technique_id": t.id.as_str(), "name": t.name,
                "parent_id": t.parent.as_ref().map(|p| p.as_str()),
                "tactic_ids": t.tactics.iter().map(|x| x.as_str()).collect::<Vec<_>>(),
            });
            let f = fields
                .remove(t.id.as_str())
                .unwrap_or_else(|| empty.clone());
            if let (Some(o), Value::Object(f)) = (c.as_object_mut(), f) {
                o.extend(f);
            }
            c
        })
        .collect();
    json!({
        "scope": if org { "organisation" } else { "asset" },
        "asset": asset, "atlas_release": atlas.release(), "tactics": tactics, "cells": cells,
    })
}

#[utoipa::path(get, path = "/api/v1/heatmap", tag = "review", params(HeatmapQ),
    responses((status = 200, body = s::Heatmap), (status = 404)))]
pub async fn heatmap(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<HeatmapQ>,
) -> ApiResult<Response> {
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(e))?;
    let mut tx = tx(&st, &ctx).await?;
    let (asset, fields) = pending::heatmap_cells(&mut tx, q.asset_id).await?;
    ok(heatmap_json(atlas, asset, fields))
}

/// Start of the bucket holding `d` (T2; ISO weeks from Monday).
fn bucket_start(d: NaiveDate, bucket: &str) -> NaiveDate {
    match bucket {
        "day" => d,
        "month" => d.with_day(1).unwrap_or(d),
        _ => d
            .checked_sub_days(Days::new(u64::from(d.weekday().num_days_from_monday())))
            .unwrap_or(d),
    }
}

/// One `TrendPoint` per bucket: the last snapshot in it, with the change flags (T2).
fn trend_points(snapshots: &[Value], bucket: &str) -> Vec<Value> {
    let mut last: BTreeMap<NaiveDate, &Value> = BTreeMap::new();
    for s in snapshots {
        let Some(at) = s["created_at"]
            .as_str()
            .and_then(|t| t.parse::<DateTime<Utc>>().ok())
        else {
            continue;
        };
        let k = bucket_start(at.date_naive(), bucket);
        if last
            .get(&k)
            .is_none_or(|p| p["created_at"].as_str() <= s["created_at"].as_str())
        {
            last.insert(k, s);
        }
    }
    let mut prev: Option<&Value> = None;
    let mut out = Vec::new();
    for (k, s) in last {
        let changed = |f: &dyn Fn(&Value) -> &Value| prev.is_some_and(|p| f(p) != f(s));
        let mut p = json!({
            "bucket_start": k, "snapshot_id": s["id"], "scoring_changed": changed(&|v| &v["scoring_version"]),
            "rules_changed": changed(&|v| &v["rule_set"]["bundle_sha256"]),
        });
        if let Some(o) = p.as_object_mut() {
            for f in [
                "created_at",
                "assets_total",
                "assets_assessed",
                "score_total",
                "potential_score_total",
                "rating_counts",
                "blockers",
                "controls_relevant",
                "controls_implemented",
                "controls_verified",
                "controls_not_applicable",
                "acceptances_active",
                "scoring_version",
                "rule_set",
            ] {
                o.insert(f.into(), s.get(f).cloned().unwrap_or(Value::Null));
            }
        }
        out.push(p);
        prev = Some(s);
    }
    out
}

#[utoipa::path(get, path = "/api/v1/trends", tag = "review", params(TrendsQ),
    responses((status = 200, body = s::Items<s::TrendPoint>)))]
pub async fn trends(State(st): State<AppState>, ctx: Ctx, Q(q): Q<TrendsQ>) -> ApiResult<Response> {
    let today = Utc::now().date_naive();
    let to = q.to.unwrap_or(today);
    let from = q
        .from
        .unwrap_or_else(|| to.checked_sub_days(Days::new(90)).unwrap_or(to));
    let bucket = q.bucket.as_deref().unwrap_or("week");
    one_of("bucket", bucket, &["day", "week", "month"])?;
    let max = from.checked_add_days(Days::new(3 * 366)).unwrap_or(from);
    if from > to || to > max {
        return Err(ApiError::field(
            "from",
            "out_of_range",
            "from must not be after to, and at most 3 years before it",
        ));
    }
    let mut tx = tx(&st, &ctx).await?;
    let snaps = pending::snapshots_between(&mut tx, from, to).await?;
    ok(json!({ "items": trend_points(&snaps, bucket) }))
}

#[utoipa::path(get, path = "/api/v1/compare", tag = "review", params(CompareQ),
    responses((status = 200, body = s::Comparison), (status = 404)))]
pub async fn compare(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<CompareQ>,
) -> ApiResult<Response> {
    if q.from >= q.to {
        return Err(ApiError::field(
            "from",
            "out_of_range",
            "from must be before to",
        ));
    }
    if q.limit.is_some_and(|l| !(1..=50).contains(&l)) {
        return Err(ApiError::field(
            "limit",
            "out_of_range",
            "limit must be 1 to 50",
        ));
    }
    let mut p = page(q.cursor.as_deref(), None)?;
    p.limit = q.limit.unwrap_or(20);
    let mut tx = tx(&st, &ctx).await?;
    let changed_only = q.changed_only.unwrap_or(true);
    ok(pending::compare(&mut tx, q.from, q.to, q.asset_id, changed_only, p).await?)
}

/// Crosswalk IDs: `^[a-z0-9-]{3,40}$` (X1); anything else is `404` without a lookup.
fn crosswalk_id(id: &str) -> ApiResult<&str> {
    let ok = (3..=40).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if ok {
        Ok(id)
    } else {
        Err(ApiError::not_found())
    }
}

/// The bundled crosswalks the caller may see: signed ones, plus unsigned ones in development
/// (`AEGIS_ALLOW_UNSIGNED_RULES`, ADR 0028).
pub(crate) fn visible_crosswalks(allow_unsigned: bool) -> ApiResult<Vec<&'static Crosswalk>> {
    let all = crosswalk::bundled_crosswalks().map_err(|e| ApiError::internal(e))?;
    Ok(all
        .iter()
        .filter(|c| allow_unsigned || c.signoff.is_some())
        .collect())
}

fn find_crosswalk(id: &str, allow_unsigned: bool) -> ApiResult<&'static Crosswalk> {
    let id = crosswalk_id(id)?;
    visible_crosswalks(allow_unsigned)?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(ApiError::not_found)
}

/// X6 coverage of one crosswalk, item by item in file order of `items`.
pub(crate) fn coverage_items(c: &Crosswalk, inp: &pending::CoverageInputs) -> Vec<Value> {
    c.items
        .iter()
        .map(|item| {
            let entries = c.entries.iter().filter(|e| e.item == item.id);
            let (mut techniques, mut mitigations) = (Vec::new(), Vec::new());
            for e in entries {
                match e.relation {
                    Relation::Supports => mitigations.push(e.atlas.clone()),
                    _ => techniques.push(e.atlas.clone()),
                }
            }
            let exp: Vec<u32> = inp
                .exposures
                .iter()
                .filter(|(t, _)| techniques.contains(t))
                .map(|(_, f)| *f)
                .collect();
            let exposures = exp.len();
            let defended = exp.iter().filter(|f| **f <= 2).count();
            let ctl: Vec<bool> = inp
                .controls
                .iter()
                .filter(|(m, _)| mitigations.contains(m))
                .map(|(_, p)| *p)
                .collect();
            let relevant = ctl.len();
            let in_place = ctl.iter().filter(|p| **p).count();
            let status = if exposures == 0 && relevant == 0 {
                "not_relevant"
            } else if defended == exposures && in_place == relevant {
                "covered"
            } else if defended == 0 && in_place == 0 {
                "gap"
            } else {
                "partial"
            };
            json!({
                "item_id": item.id, "title": item.title, "group": item.group, "status": status,
                "exposures": exposures, "defended": defended, "controls_relevant": relevant,
                "controls_in_place": in_place, "technique_ids": techniques, "mitigation_ids": mitigations,
            })
        })
        .collect()
}

fn atlas_name(atlas: &aegis_data::Atlas, id: &str) -> Option<String> {
    match aegis_data::AtlasId::parse(id).ok()? {
        aegis_data::AtlasId::Technique(t) => atlas.technique(&t).map(|x| x.name.clone()),
        aegis_data::AtlasId::Mitigation(m) => atlas.mitigation(&m).map(|x| x.name.clone()),
        _ => None,
    }
}

#[utoipa::path(get, path = "/api/v1/crosswalks", tag = "crosswalks",
    responses((status = 200, body = s::Items<s::CrosswalkSummary>)))]
pub async fn crosswalks(State(st): State<AppState>, ctx: Ctx) -> ApiResult<Response> {
    let list = visible_crosswalks(st.cfg.allow_unsigned_rules)?;
    let mut tx = tx(&st, &ctx).await?;
    let inp = pending::coverage_inputs(&mut tx).await?;
    let items: Vec<Value> = list
        .iter()
        .map(|c| {
            let cov = coverage_items(c, &inp);
            let n = |s: &str| cov.iter().filter(|i| i["status"] == s).count();
            json!({
                "id": c.id, "version": c.version, "title": c.title, "framework": c.framework,
                "licence": c.licence, "signed": c.signoff.is_some(), "fingerprint": c.fingerprint_hex,
                "items_count": c.items.len(), "entries_count": c.entries.len(),
                "summary": { "covered": n("covered"), "partial": n("partial"), "gap": n("gap"),
                             "not_relevant": n("not_relevant") },
            })
        })
        .collect();
    ok(json!({ "items": items }))
}

#[utoipa::path(get, path = "/api/v1/crosswalks/{id}", tag = "crosswalks",
    params(("id" = String, Path)), responses((status = 200, body = s::Crosswalk), (status = 404)))]
pub async fn crosswalk(State(st): State<AppState>, _ctx: Ctx, Key(id): Key) -> ApiResult<Response> {
    let c = find_crosswalk(&id, st.cfg.allow_unsigned_rules)?;
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(e))?;
    let entries: Vec<Value> = c
        .entries
        .iter()
        .map(|e| {
            let mut v = serde_json::to_value(e).unwrap_or(Value::Null);
            if let Some(o) = v.as_object_mut() {
                o.insert("atlas_name".into(), json!(atlas_name(atlas, &e.atlas)));
            }
            v
        })
        .collect();
    ok(json!({
        "id": c.id, "version": c.version, "title": c.title, "atlas_release": c.atlas_release,
        "framework": c.framework, "licence": c.licence, "signed": c.signoff.is_some(),
        "fingerprint": c.fingerprint_hex, "sources": c.sources, "items": c.items,
        "entries": entries, "unmapped": c.unmapped,
    }))
}

#[utoipa::path(get, path = "/api/v1/crosswalks/{id}/coverage", tag = "crosswalks",
    params(("id" = String, Path)),
    responses((status = 200, body = s::Items<s::CoverageItem>), (status = 404)))]
pub async fn coverage(State(st): State<AppState>, ctx: Ctx, Key(id): Key) -> ApiResult<Response> {
    let c = find_crosswalk(&id, st.cfg.allow_unsigned_rules)?;
    let mut tx = tx(&st, &ctx).await?;
    let inp = pending::coverage_inputs(&mut tx).await?;
    ok(json!({ "items": coverage_items(c, &inp) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crosswalk_coverage_statuses() {
        let all = crosswalk::bundled_crosswalks().unwrap();
        let c = all
            .iter()
            .find(|c| c.id == "mitre-attack")
            .unwrap_or(&all[0]);
        let e = c
            .entries
            .iter()
            .find(|e| e.relation != Relation::Supports)
            .unwrap();
        let none = coverage_items(c, &pending::CoverageInputs::default());
        assert!(none.iter().all(|i| i["status"] == "not_relevant"));
        assert_eq!(none.len(), c.items.len());
        let gap = pending::CoverageInputs {
            exposures: vec![(e.atlas.clone(), 4)],
            controls: vec![],
        };
        let item = |v: &[Value]| {
            v.iter()
                .find(|i| i["item_id"] == e.item.as_str())
                .cloned()
                .unwrap()
        };
        assert_eq!(item(&coverage_items(c, &gap))["status"], "gap");
        let mixed = pending::CoverageInputs {
            exposures: vec![(e.atlas.clone(), 4), (e.atlas.clone(), 2)],
            controls: vec![],
        };
        assert_eq!(item(&coverage_items(c, &mixed))["status"], "partial");
        let covered = pending::CoverageInputs {
            exposures: vec![(e.atlas.clone(), 1)],
            controls: vec![],
        };
        let i = item(&coverage_items(c, &covered));
        assert_eq!(
            (i["status"].as_str(), i["exposures"].as_u64()),
            (Some("covered"), Some(1))
        );
        assert!(
            visible_crosswalks(true).unwrap().len() >= visible_crosswalks(false).unwrap().len()
        );
    }

    #[test]
    fn heatmap_has_every_technique() {
        let atlas = aegis_data::pinned().unwrap();
        let mut f = BTreeMap::new();
        f.insert(
            "AML.T0051".to_owned(),
            json!({ "applies": 2, "undetermined": 0, "defended": 1, "max_residual": 36 }),
        );
        let h = heatmap_json(atlas, None, f);
        let cells = h["cells"].as_array().unwrap();
        assert_eq!(cells.len(), atlas.techniques().count());
        let c = cells
            .iter()
            .find(|c| c["technique_id"] == "AML.T0051")
            .unwrap();
        assert_eq!(c["defended"], 1);
        assert!(cells.iter().all(|c| c.get("status").is_none()));
        assert_eq!(h["scope"], "organisation");
        assert_eq!(h["tactics"][0]["position"], 1);
        let a = heatmap_json(atlas, Some(json!({ "id": "x" })), BTreeMap::new());
        assert!(a["cells"][0]["status"].is_null() && a["cells"][0].get("applies").is_none());
    }

    #[test]
    fn trend_buckets() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert_eq!(bucket_start(d("2026-11-19"), "week"), d("2026-11-16"));
        assert_eq!(bucket_start(d("2026-11-16"), "week"), d("2026-11-16"));
        assert_eq!(bucket_start(d("2026-11-19"), "month"), d("2026-11-01"));
        let snap = |id: &str, at: &str, sv: i32, fp: &str| {
            json!({ "id": id, "created_at": at, "scoring_version": sv,
                    "rule_set": { "bundle_sha256": fp }, "score_total": 1, "blockers": null })
        };
        let s = [
            snap("a", "2026-11-16T10:00:00Z", 1, "x"),
            snap("b", "2026-11-18T10:00:00Z", 1, "x"),
            snap("c", "2026-11-23T10:00:00Z", 2, "x"),
            snap("d", "2026-12-01T10:00:00Z", 2, "y"),
        ];
        let p = trend_points(&s, "week");
        assert_eq!(p.len(), 3);
        assert_eq!(p[0]["snapshot_id"], "b");
        assert_eq!(p[0]["scoring_changed"], false);
        assert_eq!(p[1]["scoring_changed"], true);
        assert_eq!(p[2]["rules_changed"], true);
        assert!(p[0]["blockers"].is_null());
        assert_eq!(trend_points(&s, "day").len(), 4);
    }
}
