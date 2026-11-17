//! Assets, links, assessments, findings and snapshots (handoff C7).

use std::collections::BTreeMap;

use aegis_data::Resolution;
use aegis_db::assessments::{self, FindingCursor, FindingFilter, Profile, Trigger};
use aegis_db::assets::{self, AssetFilter, AssetPatch, Direction, NewAsset, Source};
use aegis_db::{TenantTx, UserId};
use axum::extract::State;
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::catalog::{resolution_json, resolve_id};
use super::tenant::{PageQ, created, no_content, ok};
use super::{Body, Check, Id, Q, cursor_dec, cursor_enc, limit, page, page_out, tx};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

const MAX_ATTRIBUTES: usize = 100;

fn source(ctx: &Ctx) -> Source {
    if ctx.caller.is_token() {
        Source::Api
    } else {
        Source::Manual
    }
}

fn double<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Option<Uuid>>, D::Error> {
    Option::<Uuid>::deserialize(d).map(Some)
}

fn check_asset(c: &mut Check, name: Option<&str>, desc: Option<&str>, tags: Option<&[String]>) {
    if let Some(n) = name {
        c.text("name", n, 1, 200, false);
    }
    if let Some(d) = desc {
        c.text("description", d, 0, 5000, true);
    }
    if let Some(t) = tags {
        c.tags("tags", t, 20, 50);
    }
}

fn check_attr_names<V>(c: &mut Check, attrs: &BTreeMap<String, V>) {
    if attrs.len() > MAX_ATTRIBUTES {
        c.0.push(crate::error::FieldError {
            field: "attributes".into(),
            code: "too_many".into(),
            message: "attributes allows at most 100 entries".into(),
        });
    }
    for k in attrs.keys() {
        c.text("attributes", k, 1, 64, false);
    }
}

/// `GET /assets` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AssetsQ {
    /// Asset type.
    #[serde(rename = "type")]
    #[param(rename = "type")]
    pub asset_type: Option<String>,
    /// Search term, 1 to 100 characters.
    pub q: Option<String>,
    /// Owner.
    pub owner_user_id: Option<Uuid>,
    /// Tag.
    pub tag: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/assets", tag = "assets", params(AssetsQ),
    responses((status = 200, body = s::Page<s::AssetSummary>)))]
pub async fn list_assets(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<AssetsQ>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.q(q.q.as_deref());
    c.done()?;
    let p = page(q.cursor.as_deref(), q.limit)?;
    let f = AssetFilter {
        asset_type: q.asset_type,
        q: q.q,
        owner_user_id: q.owner_user_id.map(UserId),
        tag: q.tag,
    };
    let mut tx = tx(&st, &ctx).await?;
    let mut out = serde_json::to_value(page_out(assets::list_assets(&mut tx, &f, p).await?))
        .map_err(|e| ApiError::internal(&e))?;
    if let Some(items) = out["items"].as_array_mut() {
        for i in items {
            if let Some(o) = i.as_object_mut() {
                o.remove("attributes");
            }
        }
    }
    ok(out)
}

/// `POST /assets`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewAssetReq {
    /// Asset type from the vocabulary.
    #[serde(rename = "type")]
    pub asset_type: String,
    /// 1 to 200 characters.
    pub name: String,
    /// Up to 5,000 characters.
    pub description: Option<String>,
    /// A member of the tenant.
    pub owner_user_id: Option<Uuid>,
    /// Up to 20 tags of 1 to 50 characters.
    pub tags: Option<Vec<String>>,
    /// Up to 100 attributes, each validated against the vocabulary.
    pub attributes: Option<BTreeMap<String, Value>>,
}

#[utoipa::path(post, path = "/api/v1/assets", tag = "assets", request_body = NewAssetReq,
    responses((status = 201, body = s::Asset), (status = 404, description = "Owner not in tenant"),
        (status = 409, description = "`quota_exceeded`")))]
pub async fn create_asset(
    State(st): State<AppState>,
    ctx: Ctx,
    Body(b): Body<NewAssetReq>,
) -> ApiResult<Response> {
    let attrs: BTreeMap<String, Value> = b
        .attributes
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, v)| !v.is_null())
        .collect();
    let mut c = Check::default();
    c.text("type", &b.asset_type, 1, 64, false);
    check_asset(
        &mut c,
        Some(&b.name),
        b.description.as_deref(),
        b.tags.as_deref(),
    );
    check_attr_names(&mut c, &attrs);
    c.done()?;
    let mut tx = tx(&st, &ctx).await?;
    let a = assets::create_asset(
        &mut tx,
        &ctx.actor(),
        st.eng.engine.as_ref(),
        &NewAsset {
            asset_type: b.asset_type,
            name: b.name,
            description: b.description.unwrap_or_default(),
            owner_user_id: b.owner_user_id.map(UserId),
            tags: b.tags.unwrap_or_default(),
            attributes: attrs,
            source: source(&ctx),
        },
    )
    .await?;
    tx.commit().await?;
    created(a)
}

#[utoipa::path(get, path = "/api/v1/assets/{id}", tag = "assets", params(("id" = Uuid, Path)),
    responses((status = 200, body = s::Asset), (status = 404)))]
pub async fn get_asset(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    ok(assets::get_asset(&mut tx, id).await?)
}

/// `PATCH /assets/{id}`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetPatchReq {
    /// 1 to 200 characters.
    pub name: Option<String>,
    /// Up to 5,000 characters.
    pub description: Option<String>,
    /// `null` clears the owner.
    #[serde(default, deserialize_with = "double")]
    #[schema(value_type = Option<Uuid>)]
    pub owner_user_id: Option<Option<Uuid>>,
    /// Replaces the tags.
    pub tags: Option<Vec<String>>,
}

#[utoipa::path(patch, path = "/api/v1/assets/{id}", tag = "assets", params(("id" = Uuid, Path)),
    request_body = AssetPatchReq, responses((status = 200, body = s::Asset), (status = 404)))]
pub async fn patch_asset(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<AssetPatchReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    check_asset(
        &mut c,
        b.name.as_deref(),
        b.description.as_deref(),
        b.tags.as_deref(),
    );
    c.done()?;
    let mut tx = tx(&st, &ctx).await?;
    let a = assets::update_asset(
        &mut tx,
        &ctx.actor(),
        id,
        &AssetPatch {
            name: b.name,
            description: b.description,
            owner_user_id: b.owner_user_id.map(|o| o.map(UserId)),
            tags: b.tags,
        },
    )
    .await?;
    tx.commit().await?;
    ok(a)
}

#[utoipa::path(delete, path = "/api/v1/assets/{id}", tag = "assets", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404)))]
pub async fn delete_asset(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    assets::delete_asset(&mut tx, &ctx.actor(), id).await?;
    tx.commit().await?;
    no_content()
}

/// `PATCH /assets/{id}/attributes`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AttributesReq {
    /// Name to value; `null` clears.
    pub attributes: BTreeMap<String, Option<Value>>,
}

#[utoipa::path(patch, path = "/api/v1/assets/{id}/attributes", tag = "assets",
    params(("id" = Uuid, Path)), request_body = AttributesReq,
    responses((status = 200, body = s::Asset), (status = 404)))]
pub async fn patch_attributes(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<AttributesReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    check_attr_names(&mut c, &b.attributes);
    c.done()?;
    let mut tx = tx(&st, &ctx).await?;
    let a = assets::set_attributes(
        &mut tx,
        &ctx.actor(),
        st.eng.engine.as_ref(),
        id,
        &b.attributes,
        source(&ctx),
    )
    .await?;
    tx.commit().await?;
    ok(a)
}

/// `GET /assets/{id}/links` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LinksQ {
    /// `outgoing` (default) or `incoming`.
    pub direction: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/assets/{id}/links", tag = "assets",
    params(("id" = Uuid, Path), LinksQ),
    responses((status = 200, body = s::Page<s::AssetLink>), (status = 404)))]
pub async fn list_links(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Q(q): Q<LinksQ>,
) -> ApiResult<Response> {
    let d = match q.direction.as_deref() {
        None | Some("outgoing") => Direction::Outgoing,
        Some("incoming") => Direction::Incoming,
        Some(_) => return Err(ApiError::field("direction", "unknown", "unknown direction")),
    };
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(assets::list_links(&mut tx, id, d, p).await?))
}

/// `POST /asset-links`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewLinkReq {
    /// Source asset.
    pub from_asset_id: Uuid,
    /// Relationship from the vocabulary.
    pub rel: String,
    /// Target asset.
    pub to_asset_id: Uuid,
}

#[utoipa::path(post, path = "/api/v1/asset-links", tag = "assets", request_body = NewLinkReq,
    responses((status = 201, body = s::AssetLink), (status = 404),
        (status = 409, description = "`link_exists` or `quota_exceeded`")))]
pub async fn create_link(
    State(st): State<AppState>,
    ctx: Ctx,
    Body(b): Body<NewLinkReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.text("rel", &b.rel, 1, 64, false);
    c.done()?;
    let mut tx = tx(&st, &ctx).await?;
    let l = assets::create_link(
        &mut tx,
        &ctx.actor(),
        st.eng.engine.as_ref(),
        b.from_asset_id,
        &b.rel,
        b.to_asset_id,
    )
    .await?;
    tx.commit().await?;
    created(l)
}

#[utoipa::path(delete, path = "/api/v1/asset-links/{id}", tag = "assets",
    params(("id" = Uuid, Path)), responses((status = 204), (status = 404)))]
pub async fn delete_link(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    assets::delete_link(&mut tx, &ctx.actor(), id).await?;
    tx.commit().await?;
    no_content()
}

/// `Profile` on the wire.
fn profile_json(p: &Profile) -> ApiResult<Value> {
    let o = &p.output;
    let mut current_ids = serde_json::Map::new();
    for t in o["techniques"].as_array().into_iter().flatten() {
        if let Some(id) = t["technique_id"].as_str() {
            let r = resolve_id(id)?;
            if !matches!(r, Resolution::Current(_)) {
                current_ids.insert(id.to_owned(), resolution_json(&r));
            }
        }
    }
    Ok(json!({
        "asset": p.summary.asset,
        "assessment": p.summary,
        "is_current": p.is_current,
        "stale_reasons": p.stale_reasons,
        "score": o["score"],
        "techniques": o.get("techniques").cloned().unwrap_or_else(|| json!([])),
        "questions": o.get("questions").cloned().unwrap_or_else(|| json!([])),
        "current_ids": current_ids,
    }))
}

#[utoipa::path(post, path = "/api/v1/assets/{id}/assessments", tag = "assessments",
    params(("id" = Uuid, Path)), responses((status = 201, body = s::AssessmentRun), (status = 404)))]
pub async fn run_assessment(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
) -> ApiResult<Response> {
    let trigger = if ctx.caller.is_token() {
        Trigger::Api
    } else {
        Trigger::Manual
    };
    let eng = st.eng.engine.as_ref();
    let mut tx = tx(&st, &ctx).await?;
    let summary = assessments::run_assessment(&mut tx, eng, id, trigger, &ctx.actor()).await?;
    let profile = assessments::get_profile(&mut tx, eng, id).await?;
    tx.commit().await?;
    created(json!({ "summary": summary, "profile": profile_json(&profile)? }))
}

#[utoipa::path(get, path = "/api/v1/assets/{id}/assessments", tag = "assessments",
    params(("id" = Uuid, Path), PageQ),
    responses((status = 200, body = s::Page<s::AssessmentSummary>), (status = 404)))]
pub async fn list_assessments(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Q(q): Q<PageQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(
        assessments::list_assessments(&mut tx, id, p).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/assets/{id}/profile", tag = "assessments",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = s::Profile), (status = 404, description = "`not_found` or `not_assessed`")))]
pub async fn profile(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    let p = assessments::get_profile(&mut tx, st.eng.engine.as_ref(), id).await?;
    ok(profile_json(&p)?)
}

#[utoipa::path(get, path = "/api/v1/assessments/{id}", tag = "assessments",
    params(("id" = Uuid, Path)), responses((status = 200, body = s::AssessmentDetail), (status = 404)))]
pub async fn get_assessment(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    ok(assessments::get_assessment(&mut tx, id).await?)
}

/// `GET /findings` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FindingsQ {
    /// Technique.
    pub technique_id: Option<String>,
    /// `applies` or `undetermined`.
    pub status: Option<String>,
    /// Severity.
    pub severity: Option<String>,
    /// Asset.
    pub asset_id: Option<Uuid>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

fn by_key<'a>(list: &'a Value, key: &str, want: &str) -> Option<&'a Value> {
    list.as_array()?
        .iter()
        .find(|x| x[key].as_str() == Some(want))
}

async fn output_of(
    tx: &mut TenantTx<'_>,
    cache: &mut BTreeMap<Uuid, Value>,
    id: Uuid,
) -> ApiResult<Value> {
    if let Some(v) = cache.get(&id) {
        return Ok(v.clone());
    }
    let o = assessments::get_assessment(tx, id).await?.output;
    cache.insert(id, o.clone());
    Ok(o)
}

#[utoipa::path(get, path = "/api/v1/findings", tag = "assessments", params(FindingsQ),
    responses((status = 200, body = s::Page<s::Finding>)))]
pub async fn findings(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<FindingsQ>,
) -> ApiResult<Response> {
    let l = limit(q.limit)?;
    let bad = || ApiError::field("cursor", "invalid", "cursor is malformed");
    let after = match q.cursor.as_deref() {
        None => None,
        Some(c) => {
            let v: (String, Uuid, String) =
                serde_json::from_slice(&cursor_dec(c)?).map_err(|_| bad())?;
            Some(FindingCursor {
                technique_id: v.0,
                asset_id: v.1,
                rule_id: v.2,
            })
        }
    };
    let f = FindingFilter {
        technique_id: q.technique_id,
        status: q.status,
        severity: q.severity,
        asset_id: q.asset_id,
    };
    let mut tx = tx(&st, &ctx).await?;
    let (rows, next) = assessments::list_findings(&mut tx, &f, l, after.as_ref()).await?;
    let mut cache = BTreeMap::new();
    let mut items = Vec::with_capacity(rows.len());
    for e in rows {
        let o = output_of(&mut tx, &mut cache, e.assessment_id).await?;
        let tech = by_key(&o["techniques"], "technique_id", &e.technique_id);
        let eval = by_key(&o["evaluations"], "rule_id", &e.rule_id);
        let fnd = o["findings"].as_array().and_then(|a| {
            a.iter().find(|x| {
                x["rule_id"].as_str() == Some(&e.rule_id)
                    && x["technique_id"].as_str() == Some(&e.technique_id)
            })
        });
        let field = |v: Option<&Value>, k: &str, def: Value| {
            v.and_then(|v| v.get(k)).cloned().unwrap_or(def)
        };
        items.push(json!({
            "assessment_id": e.assessment_id,
            "asset": e.asset,
            "technique_id": e.technique_id,
            "technique_name": field(tech, "name", json!("")),
            "rule_id": e.rule_id,
            "rule_title": field(eval, "title", json!("")),
            "status": e.status,
            "severity": e.severity,
            "rationale": field(fnd, "rationale", json!("")),
            "references": field(fnd, "references", json!([])),
            "missing_attributes": e.missing_attributes,
            "evidence": field(eval, "evidence", json!([])),
        }));
    }
    let next_cursor = next
        .map(|n| serde_json::to_vec(&(n.technique_id, n.asset_id, n.rule_id)))
        .transpose()
        .map_err(|e| ApiError::internal(&e))?
        .map(|b| cursor_enc(&b));
    ok(json!({ "items": items, "next_cursor": next_cursor }))
}

/// `GET /snapshots` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SnapshotsQ {
    /// From (inclusive).
    pub from: Option<DateTime<Utc>>,
    /// To (exclusive).
    pub to: Option<DateTime<Utc>>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/snapshots", tag = "assessments", params(SnapshotsQ),
    responses((status = 200, body = s::Page<s::Snapshot>)))]
pub async fn snapshots(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<SnapshotsQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(
        assessments::list_snapshots(&mut tx, q.from, q.to, p).await?,
    ))
}
