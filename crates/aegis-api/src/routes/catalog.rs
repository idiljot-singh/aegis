//! Vocabulary, rule set and ATLAS (handoff C7). ATLAS text is returned verbatim and is untrusted.

use aegis_data::{AtlasId, CaseStudyId, MitigationId, Resolution, TechniqueId};
use aegis_db::atlas::{self, IdPage, IdPageResult, TechniqueFilter};
use axum::extract::State;
use axum::response::Response;
use serde::Deserialize;
use serde_json::{Value, json};
use utoipa::IntoParams;

use super::tenant::ok;
use super::{Check, Key, PageOut, Q, cursor_dec, cursor_enc, limit};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

/// `Resolution` on the wire.
pub fn resolution_json(r: &Resolution) -> Value {
    let ids = |v: &[AtlasId]| v.iter().map(|i| i.as_str().to_owned()).collect::<Vec<_>>();
    match r {
        Resolution::Current(_) => json!({ "status": "current", "by": [], "since_release": null }),
        Resolution::Replaced {
            by, since_release, ..
        } => json!({ "status": "replaced", "by": ids(by), "since_release": since_release }),
        Resolution::Removed { since_release, .. } => {
            json!({ "status": "removed", "by": [], "since_release": since_release })
        }
        Resolution::Unknown(_) => json!({ "status": "unknown", "by": [], "since_release": null }),
        Resolution::Malformed => json!({ "status": "malformed", "by": [], "since_release": null }),
    }
}

/// Resolve an ATLAS ID against the pinned release and ID-change map.
pub fn resolve_id(id: &str) -> ApiResult<Resolution> {
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(&e))?;
    let changes = aegis_data::pinned_id_changes().map_err(|e| ApiError::internal(&e))?;
    Ok(changes.resolve(id, atlas))
}

fn id_page(cursor: Option<&str>, l: Option<u32>) -> ApiResult<IdPage> {
    let after = match cursor {
        None => None,
        Some(c) => Some(
            String::from_utf8(cursor_dec(c)?)
                .map_err(|_| ApiError::field("cursor", "invalid", "cursor is malformed"))?,
        ),
    };
    Ok(IdPage {
        limit: limit(l)?,
        after,
    })
}

fn id_out<T>(p: IdPageResult<T>) -> PageOut<T> {
    PageOut {
        items: p.items,
        next_cursor: p.next.map(|n| cursor_enc(n.as_bytes())),
    }
}

fn release(r: Option<String>) -> String {
    r.unwrap_or_else(|| aegis_data::PINNED_RELEASE.to_owned())
}

#[utoipa::path(get, path = "/api/v1/vocabulary", tag = "catalog",
    responses((status = 200, description = "`Vocabulary::to_api()`: `{ version, asset_types, links, value_sets, attributes }`", body = Object)))]
pub async fn vocabulary(State(st): State<AppState>, _ctx: Ctx) -> ApiResult<Response> {
    ok(&st.eng.vocabulary)
}

#[utoipa::path(get, path = "/api/v1/rule-set", tag = "catalog",
    responses((status = 200, body = s::RuleSet)))]
pub async fn rule_set(State(st): State<AppState>, _ctx: Ctx) -> ApiResult<Response> {
    let r = st.eng.engine.rule_set();
    ok(json!({
        "id": r.id, "version": r.version, "title": r.title,
        "bundle_sha256": aegis_db::hex(&r.bundle_sha256), "atlas_release": r.atlas_release,
        "vocabulary_version": r.vocabulary_version, "signed": r.signed,
        "signoff": r.signoff.map(|s| json!({
            "approved_by": s.approved_by, "approved_on": s.approved_on, "review_sheet": s.review_sheet })),
    }))
}

/// `GET /rule-set/rules` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct RulesQ {
    /// Rules mapping to this technique.
    pub technique_id: Option<String>,
    /// Rules for this asset type.
    pub applies_to: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/rule-set/rules", tag = "catalog", params(RulesQ),
    responses((status = 200, body = s::Page<s::Rule>)))]
pub async fn rules(State(st): State<AppState>, _ctx: Ctx, Q(q): Q<RulesQ>) -> ApiResult<Response> {
    let p = id_page(q.cursor.as_deref(), q.limit)?;
    let has = |v: &Value, k: &str, want: &Option<String>| match want {
        None => true,
        Some(w) => v[k]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(w.as_str()))),
    };
    let mut items: Vec<&Value> = st
        .eng
        .rules
        .iter()
        .filter(|r| {
            p.after
                .as_deref()
                .is_none_or(|a| r["id"].as_str() > Some(a))
        })
        .filter(|r| has(r, "techniques", &q.technique_id) && has(r, "applies_to", &q.applies_to))
        .take(p.limit as usize + 1)
        .collect();
    let next = (items.len() > p.limit as usize).then(|| {
        items.truncate(p.limit as usize);
        items
            .last()
            .and_then(|r| r["id"].as_str())
            .map(|id| cursor_enc(id.as_bytes()))
    });
    ok(json!({ "items": items, "next_cursor": next.flatten() }))
}

#[utoipa::path(get, path = "/api/v1/atlas/releases", tag = "atlas",
    responses((status = 200, body = s::Items<s::Release>)))]
pub async fn releases(State(st): State<AppState>, _ctx: Ctx) -> ApiResult<Response> {
    let mut g = st.db.begin_global().await?;
    ok(json!({ "items": atlas::list_releases(&mut g).await? }))
}

/// `?release`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReleaseQ {
    /// Default: the pinned release.
    pub release: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/atlas/tactics", tag = "atlas", params(ReleaseQ),
    responses((status = 200, body = s::Items<s::Tactic>), (status = 404)))]
pub async fn tactics(
    State(st): State<AppState>,
    _ctx: Ctx,
    Q(q): Q<ReleaseQ>,
) -> ApiResult<Response> {
    let mut g = st.db.begin_global().await?;
    ok(json!({ "items": atlas::list_tactics(&mut g, &release(q.release)).await? }))
}

/// `GET /atlas/techniques` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TechniquesQ {
    /// Release.
    pub release: Option<String>,
    /// Search term, 1 to 100 characters.
    pub q: Option<String>,
    /// Tactic.
    pub tactic_id: Option<String>,
    /// Parent technique.
    pub parent_id: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/atlas/techniques", tag = "atlas", params(TechniquesQ),
    responses((status = 200, body = s::Page<s::TechniqueRow>), (status = 404)))]
pub async fn techniques(
    State(st): State<AppState>,
    _ctx: Ctx,
    Q(q): Q<TechniquesQ>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.q(q.q.as_deref());
    c.done()?;
    let p = id_page(q.cursor.as_deref(), q.limit)?;
    let f = TechniqueFilter {
        q: q.q,
        tactic_id: q.tactic_id,
        parent_id: q.parent_id,
    };
    let mut g = st.db.begin_global().await?;
    ok(id_out(
        atlas::list_techniques(&mut g, &release(q.release), &f, &p).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/atlas/techniques/{id}", tag = "atlas",
    params(("id" = String, Path), ReleaseQ),
    responses((status = 200, body = s::TechniqueDetail), (status = 404)))]
pub async fn technique(
    State(st): State<AppState>,
    _ctx: Ctx,
    Key(id): Key,
    Q(q): Q<ReleaseQ>,
) -> ApiResult<Response> {
    id.parse::<TechniqueId>()
        .map_err(|_| ApiError::not_found())?;
    let mut g = st.db.begin_global().await?;
    ok(atlas::get_technique(&mut g, &release(q.release), &id).await?)
}

/// `GET /atlas/mitigations` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchQ {
    /// Release.
    pub release: Option<String>,
    /// Search term, 1 to 100 characters.
    pub q: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/atlas/mitigations", tag = "atlas", params(SearchQ),
    responses((status = 200, body = s::Page<s::MitigationRow>), (status = 404)))]
pub async fn mitigations(
    State(st): State<AppState>,
    _ctx: Ctx,
    Q(q): Q<SearchQ>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.q(q.q.as_deref());
    c.done()?;
    let p = id_page(q.cursor.as_deref(), q.limit)?;
    let mut g = st.db.begin_global().await?;
    ok(id_out(
        atlas::list_mitigations(&mut g, &release(q.release), q.q.as_deref(), &p).await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/atlas/mitigations/{id}", tag = "atlas",
    params(("id" = String, Path), ReleaseQ),
    responses((status = 200, body = s::MitigationDetail), (status = 404)))]
pub async fn mitigation(
    State(st): State<AppState>,
    _ctx: Ctx,
    Key(id): Key,
    Q(q): Q<ReleaseQ>,
) -> ApiResult<Response> {
    id.parse::<MitigationId>()
        .map_err(|_| ApiError::not_found())?;
    let mut g = st.db.begin_global().await?;
    ok(atlas::get_mitigation(&mut g, &release(q.release), &id).await?)
}

/// `GET /atlas/case-studies` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CaseStudiesQ {
    /// Release.
    pub release: Option<String>,
    /// Case studies using this technique.
    pub technique_id: Option<String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

#[utoipa::path(get, path = "/api/v1/atlas/case-studies", tag = "atlas", params(CaseStudiesQ),
    responses((status = 200, body = s::Page<s::CaseStudyRow>), (status = 404)))]
pub async fn case_studies(
    State(st): State<AppState>,
    _ctx: Ctx,
    Q(q): Q<CaseStudiesQ>,
) -> ApiResult<Response> {
    let p = id_page(q.cursor.as_deref(), q.limit)?;
    let mut g = st.db.begin_global().await?;
    ok(id_out(
        atlas::list_case_studies(&mut g, &release(q.release), q.technique_id.as_deref(), &p)
            .await?,
    ))
}

#[utoipa::path(get, path = "/api/v1/atlas/case-studies/{id}", tag = "atlas",
    params(("id" = String, Path), ReleaseQ),
    responses((status = 200, body = s::CaseStudyDetail), (status = 404)))]
pub async fn case_study(
    State(st): State<AppState>,
    _ctx: Ctx,
    Key(id): Key,
    Q(q): Q<ReleaseQ>,
) -> ApiResult<Response> {
    id.parse::<CaseStudyId>()
        .map_err(|_| ApiError::not_found())?;
    let mut g = st.db.begin_global().await?;
    ok(atlas::get_case_study(&mut g, &release(q.release), &id).await?)
}

#[utoipa::path(get, path = "/api/v1/atlas/resolve/{id}", tag = "atlas",
    params(("id" = String, Path)), responses((status = 200, body = s::Resolution)))]
pub async fn resolve(_st: State<AppState>, _ctx: Ctx, Key(id): Key) -> ApiResult<Response> {
    ok(resolution_json(&resolve_id(&id)?))
}
