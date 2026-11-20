//! The handlers' door to `aegis-db` for phase 2: thin adapters that convert database rows into
//! the wire JSON (handoff A1) and the `aegis_engine::review` types. Validation, crypto and
//! rendering stay in the handlers.

use std::collections::{BTreeMap, BTreeSet};

use aegis_db::assessments::{self, FindingEntry, FindingFilter};
use aegis_db::assets::{self, AssetFilter};
use aegis_db::controls::{self, Control, ControlFilter, ControlPatch, ControlStatus, Route};
use aegis_db::engine::Engine;
use aegis_db::evidence::{self, Evidence, SealedFile};
use aegis_db::review::{self as dbr, FactAge, FactSelection};
use aegis_db::{Page, PageReq, TenantTx, tenancy};
use aegis_engine::review::{self, AcceptanceRef, DecisionContext, TechniqueRow};
use chrono::Utc;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};
use crate::evidence::Sealed;

/// JSON of a serialisable row.
pub fn to_json(v: &impl serde::Serialize) -> ApiResult<Value> {
    serde_json::to_value(v).map_err(|e| ApiError::internal(&e))
}

/// Every page of a keyset-paged list. A macro, not an async closure: async closures over the
/// transaction make the handler futures fail axum's `Send` bound.
macro_rules! all {
    (|$p:ident| $call:expr) => {{
        let mut out = Vec::new();
        let mut after = None;
        loop {
            let $p = PageReq { limit: 200, after };
            let page = $call.await?;
            out.extend(page.items);
            match page.next {
                Some(n) => after = Some(n),
                None => break,
            }
        }
        out
    }};
}

/// IDs of every live asset.
pub async fn live_asset_ids(tx: &mut TenantTx<'_>) -> ApiResult<Vec<Uuid>> {
    let f = AssetFilter::default();
    let list = all!(|p| assets::list_assets(tx, &f, p));
    Ok(list.into_iter().map(|a| a.id).collect())
}

/// Every relevant (or no-longer-relevant) control.
pub async fn all_controls(tx: &mut TenantTx<'_>, relevant: bool) -> ApiResult<Vec<Control>> {
    let f = ControlFilter {
        relevant,
        ..ControlFilter::default()
    };
    Ok(all!(|p| controls::list_controls(tx, &f, p)))
}

/// Every risk acceptance (any status).
pub async fn all_acceptances(
    tx: &mut TenantTx<'_>,
) -> ApiResult<Vec<aegis_db::risk::RiskAcceptance>> {
    let f = aegis_db::risk::AcceptanceFilter::default();
    Ok(all!(|p| aegis_db::risk::list_acceptances(tx, &f, p)))
}

/// User ID to display name, for the PDF.
pub async fn member_names(tx: &mut TenantTx<'_>) -> ApiResult<BTreeMap<Uuid, String>> {
    let m = all!(|p| tenancy::list_members(tx, p));
    Ok(m.into_iter().map(|m| (m.id.0, m.display_name)).collect())
}

/// User ID to e-mail address, for the CSV exports.
pub async fn member_emails(tx: &mut TenantTx<'_>) -> ApiResult<BTreeMap<Uuid, String>> {
    let m = all!(|p| tenancy::list_members(tx, p));
    Ok(m.into_iter().map(|m| (m.id.0, m.email)).collect())
}

/// Status from the wire spelling (already checked by the handler).
pub fn status(s: &str) -> ApiResult<ControlStatus> {
    ControlStatus::parse(s).ok_or_else(|| ApiError::field("status", "unknown", "unknown status"))
}

// ---- Review (S2 loaders into S1 types) ----

/// One asset's review inputs in `aegis_engine::review` types.
#[derive(Debug)]
pub struct ReviewInputs {
    pub db: dbr::ReviewInputs,
    pub rows: Vec<TechniqueRow>,
    pub ctx: DecisionContext,
    pub controls: BTreeMap<String, review::ControlStatus>,
}

fn convert(i: dbr::ReviewInputs) -> ApiResult<ReviewInputs> {
    let rows: Vec<TechniqueRow> = i
        .techniques
        .iter()
        .map(|t| serde_json::from_value(to_json(t)?).map_err(|e| ApiError::internal(&e)))
        .collect::<ApiResult<_>>()?;
    let controls = i
        .controls
        .iter()
        .map(|(m, s)| {
            serde_json::from_value(json!(s))
                .map(|s| (m.clone(), s))
                .map_err(|e| ApiError::internal(&e))
        })
        .collect::<ApiResult<_>>()?;
    let ctx = DecisionContext {
        assessed: i.assessment.is_some(),
        rules_signed: i.rules_signed,
        sensitivity_assumed: i.sensitivity_assumed,
        stale_reasons: i.stale_reasons.iter().map(|s| (*s).to_owned()).collect(),
        accepted: i
            .accepted
            .iter()
            .map(|(t, a)| {
                (
                    t.clone(),
                    AcceptanceRef {
                        id: a.id.to_string(),
                        expires_on: a.expires_on,
                    },
                )
            })
            .collect(),
        stale_facts: i.stale_facts(),
        oldest_fact_days: i.oldest_fact_days(),
    };
    Ok(ReviewInputs {
        db: i,
        rows,
        ctx,
        controls,
    })
}

/// `review_inputs` for one asset (`404` unknown or deleted) or every live asset.
pub async fn review_inputs(
    tx: &mut TenantTx<'_>,
    eng: &dyn Engine,
    asset: Option<Uuid>,
) -> ApiResult<BTreeMap<Uuid, ReviewInputs>> {
    let ids = match asset {
        Some(a) => vec![a],
        None => live_asset_ids(tx).await?,
    };
    let m = dbr::review_inputs(tx, eng, &ids, Utc::now()).await?;
    if asset.is_some() && m.is_empty() {
        return Err(ApiError::not_found());
    }
    m.into_iter().map(|(k, v)| Ok((k, convert(v)?))).collect()
}

/// The stored output of an assessment (for `clearing_facts`).
pub async fn assessment_output(tx: &mut TenantTx<'_>, id: Uuid) -> ApiResult<Value> {
    Ok(assessments::get_assessment(tx, id).await?.output)
}

/// `confirm_facts`; `None` means all.
pub async fn confirm_facts(
    tx: &mut TenantTx<'_>,
    actor: &aegis_db::Actor,
    asset: Uuid,
    names: Option<&[String]>,
) -> ApiResult<u64> {
    let which = match names {
        None => FactSelection::All,
        Some(n) => FactSelection::Names(n.to_vec()),
    };
    Ok(dbr::confirm_facts(tx, actor, asset, &which).await?)
}

/// Fix-first order of one asset's mitigations (for `GET /controls?asset_id`).
pub async fn fix_order(
    tx: &mut TenantTx<'_>,
    eng: &dyn Engine,
    asset: Uuid,
) -> ApiResult<Vec<String>> {
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(e))?;
    let m = review_inputs(tx, eng, Some(asset)).await?;
    Ok(m.values()
        .flat_map(|i| review::rank_fixes(&i.rows, atlas, &i.controls))
        .map(|f| f.mitigation_id)
        .collect())
}

// ---- Crosswalk coverage (X6) ----

/// What X6 counts over, from live assets' latest assessments and their controls.
#[derive(Debug, Default)]
pub struct CoverageInputs {
    /// `(technique_id, f)` for every (live asset, technique) with status `applies`.
    pub exposures: Vec<(String, u32)>,
    /// `(mitigation_id, in_place)` for every relevant control.
    pub controls: Vec<(String, bool)>,
}

/// X6 inputs from already-loaded review inputs and relevant controls.
pub fn coverage_from(inputs: &BTreeMap<Uuid, ReviewInputs>, ctl: &[Control]) -> CoverageInputs {
    CoverageInputs {
        exposures: inputs
            .values()
            .flat_map(|i| i.db.techniques.iter())
            .filter(|t| t.status == "applies")
            .map(|t| (t.technique_id.clone(), t.f))
            .collect(),
        controls: ctl
            .iter()
            .map(|c| {
                let in_place = matches!(c.engine_state, "implemented" | "verified");
                (c.mitigation.id.clone(), in_place)
            })
            .collect(),
    }
}

/// X6 inputs.
pub async fn coverage_inputs(tx: &mut TenantTx<'_>, eng: &dyn Engine) -> ApiResult<CoverageInputs> {
    let inputs = review_inputs(tx, eng, None).await?;
    let ctl = all_controls(tx, true).await?;
    Ok(coverage_from(&inputs, &ctl))
}

// ---- Evidence ----

/// Insert an encrypted file (E2 step 5).
pub async fn add_file(
    tx: &mut TenantTx<'_>,
    actor: &aegis_db::Actor,
    control: Uuid,
    f: SealedFile,
) -> ApiResult<Evidence> {
    Ok(evidence::add_file(tx, actor, control, &f).await?)
}

/// A stored file for download: metadata and the sealed bytes; `404` for links and purged files.
pub async fn evidence_blob(tx: &mut TenantTx<'_>, id: Uuid) -> ApiResult<(Evidence, Sealed)> {
    let (ev, blob) = evidence::get_content(tx, id).await?;
    let nonce: [u8; 12] = blob
        .nonce
        .as_slice()
        .try_into()
        .map_err(|_| ApiError::internal(&"stored nonce is not 12 bytes"))?;
    Ok((
        ev,
        Sealed {
            key_id: blob.key_id,
            nonce,
            ciphertext: blob.ciphertext,
        },
    ))
}

// ---- Reports: rows shared by CSV, PDF and Navigator ----

/// Technique name from the pinned release.
pub fn technique_name(id: &str) -> String {
    let Ok(atlas) = aegis_data::pinned() else {
        return String::new();
    };
    aegis_data::AtlasId::parse(id)
        .ok()
        .and_then(|a| match a {
            aegis_data::AtlasId::Technique(t) => atlas.technique(&t).map(|x| x.name.clone()),
            aegis_data::AtlasId::Mitigation(m) => atlas.mitigation(&m).map(|x| x.name.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Every finding of the latest assessments (optionally one asset).
pub async fn all_findings(
    tx: &mut TenantTx<'_>,
    asset: Option<Uuid>,
) -> ApiResult<Vec<FindingEntry>> {
    let f = FindingFilter {
        asset_id: asset,
        ..FindingFilter::default()
    };
    let mut out = Vec::new();
    let mut after = None;
    loop {
        let (rows, next) = assessments::list_findings(tx, &f, 200, after.as_ref()).await?;
        out.extend(rows);
        match next {
            Some(n) => after = Some(n),
            None => return Ok(out),
        }
    }
}

/// Facts counted once per (asset, attribute) across focus assets (S3).
pub fn dedup_facts<'a>(inputs: impl Iterator<Item = &'a ReviewInputs>) -> Vec<&'a FactAge> {
    let mut seen = BTreeSet::new();
    inputs
        .flat_map(|i| i.db.facts.iter())
        .filter(|f| seen.insert((f.asset_id, f.attribute.clone())))
        .collect()
}

/// `Route` for the handler's path.
pub fn route(progress: bool) -> Route {
    if progress {
        Route::Progress
    } else {
        Route::Write
    }
}

/// A validated control change.
pub fn patch(
    status: Option<ControlStatus>,
    note: Option<String>,
    owner_user_id: Option<Option<Uuid>>,
    due_on: Option<Option<chrono::NaiveDate>>,
) -> ControlPatch {
    ControlPatch {
        status,
        note,
        owner_user_id,
        due_on,
    }
}
