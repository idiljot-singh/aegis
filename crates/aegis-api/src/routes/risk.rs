//! Risk acceptance (handoff Part R, A2).

use aegis_db::authz::Permission;
use aegis_db::risk::{self, AcceptanceFilter, NewAcceptance};
use axum::extract::State;
use axum::response::Response;
use chrono::{Days, NaiveDate, Utc};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::controls::one_of;
use super::tenant::{created, ok};
use super::{Body, Check, Id, Q, page, page_out, tx};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

/// `GET /risk-acceptances` filters.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct RiskQ {
    /// Effective status: `requested`, `active`, `expired`, `rejected` or `revoked`.
    pub status: Option<String>,
    /// Asset.
    pub asset_id: Option<Uuid>,
    /// Technique.
    pub technique_id: Option<String>,
    /// 1 to 90: active acceptances ending within this many days, ordered by `expires_on`.
    pub expiring_within_days: Option<u32>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: Option<u32>,
}

/// `POST /risk-acceptances`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewAcceptanceReq {
    /// A live asset.
    pub asset_id: Uuid,
    /// A technique in the asset's latest profile.
    pub technique_id: String,
    /// 20 to 2,000 characters.
    pub reason: String,
    /// Tomorrow to today + 365 (UTC).
    pub expires_on: NaiveDate,
}

/// `POST /risk-acceptances/{id}/approve`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ApproveReq {
    /// Optional, up to 2,000 characters.
    pub note: Option<String>,
}

/// `POST /risk-acceptances/{id}/reject` and `/revoke`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteReq {
    /// 10 to 2,000 characters.
    pub note: String,
}

/// `AML.T0000` or `AML.T0000.000`.
pub(crate) fn technique_id_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    s.starts_with("AML.T")
        && ((b.len() == 9 && digits(5..9))
            || (b.len() == 13 && digits(5..9) && b[9] == b'.' && digits(10..13)))
}

fn check_technique(field: &str, s: &str) -> ApiResult<()> {
    if technique_id_ok(s) {
        Ok(())
    } else {
        Err(ApiError::field(
            field,
            "format",
            format!("{field} must look like AML.T0000 or AML.T0000.000"),
        ))
    }
}

#[utoipa::path(get, path = "/api/v1/risk-acceptances", tag = "risk", params(RiskQ),
    responses((status = 200, body = s::Page<s::RiskAcceptance>)))]
pub async fn list(State(st): State<AppState>, ctx: Ctx, Q(q): Q<RiskQ>) -> ApiResult<Response> {
    if let Some(s) = &q.status {
        one_of(
            "status",
            s,
            &["requested", "active", "expired", "rejected", "revoked"],
        )?;
    }
    if let Some(t) = &q.technique_id {
        check_technique("technique_id", t)?;
    }
    if q.expiring_within_days
        .is_some_and(|d| !(1..=90).contains(&d))
    {
        return Err(ApiError::field(
            "expiring_within_days",
            "out_of_range",
            "expiring_within_days must be 1 to 90",
        ));
    }
    let p = page(q.cursor.as_deref(), q.limit)?;
    let f = AcceptanceFilter {
        status: q.status,
        asset_id: q.asset_id,
        technique_id: q.technique_id,
        expiring_within_days: q.expiring_within_days,
        expired_within_days: None,
    };
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(risk::list_acceptances(&mut tx, &f, p).await?))
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances", tag = "risk",
    request_body = NewAcceptanceReq,
    responses((status = 201, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`already_active`"),
        (status = 422, description = "`not_in_profile` or `validation_failed`")))]
pub async fn request(
    State(st): State<AppState>,
    ctx: Ctx,
    Body(b): Body<NewAcceptanceReq>,
) -> ApiResult<Response> {
    let mut c = Check::default();
    c.text("reason", &b.reason, 20, 2000, true);
    c.done()?;
    check_technique("technique_id", &b.technique_id)?;
    // R2 rule 3, in UTC; the table CHECK repeats it.
    let today = Utc::now().date_naive();
    let last = today.checked_add_days(Days::new(365));
    if b.expires_on <= today || last.is_none_or(|l| b.expires_on > l) {
        return Err(ApiError::field(
            "expires_on",
            "out_of_range",
            "expires_on must be from tomorrow to 365 days from today (UTC)",
        ));
    }
    let mut tx = tx(&st, &ctx).await?;
    let n = NewAcceptance {
        asset_id: b.asset_id,
        technique_id: b.technique_id,
        reason: b.reason,
        expires_on: b.expires_on,
    };
    let out = risk::request_acceptance(&mut tx, &ctx.actor(), &n).await?;
    tx.commit().await?;
    created(out)
}

enum Decide<'a> {
    Approve(Option<&'a str>),
    Reject(&'a str),
    Revoke(&'a str),
}

async fn decide(st: &AppState, ctx: &Ctx, id: Uuid, d: Decide<'_>) -> ApiResult<Response> {
    // R2 rule 7: people only. Tokens never hold these permissions; this keeps it true if a scope
    // is ever added by mistake.
    if ctx.caller.is_token() {
        return Err(ApiError::forbidden());
    }
    let can_approve = ctx.caller.perms.contains(&Permission::RiskApprove);
    let a = ctx.actor();
    let mut tx = tx(st, ctx).await?;
    let out = match d {
        Decide::Approve(n) => risk::approve(&mut tx, &a, id, n).await?,
        Decide::Reject(n) => risk::reject(&mut tx, &a, id, n).await?,
        Decide::Revoke(n) => risk::revoke(&mut tx, &a, id, n, can_approve).await?,
    };
    tx.commit().await?;
    ok(out)
}

fn note(n: &str, min: usize) -> ApiResult<()> {
    let mut c = Check::default();
    c.text("note", n, min, 2000, true);
    c.done()
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances/{id}/approve", tag = "risk",
    params(("id" = Uuid, Path)), request_body = ApproveReq,
    responses((status = 200, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`not_open` or `self_approval`")))]
pub async fn approve(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<ApproveReq>,
) -> ApiResult<Response> {
    if let Some(n) = &b.note {
        note(n, 0)?;
    }
    decide(&st, &ctx, id, Decide::Approve(b.note.as_deref())).await
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances/{id}/reject", tag = "risk",
    params(("id" = Uuid, Path)), request_body = NoteReq,
    responses((status = 200, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`not_open`")))]
pub async fn reject(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<NoteReq>,
) -> ApiResult<Response> {
    note(&b.note, 10)?;
    decide(&st, &ctx, id, Decide::Reject(&b.note)).await
}

#[utoipa::path(post, path = "/api/v1/risk-acceptances/{id}/revoke", tag = "risk",
    params(("id" = Uuid, Path)), request_body = NoteReq,
    responses((status = 200, body = s::RiskAcceptance), (status = 404),
        (status = 409, description = "`not_open`")))]
pub async fn revoke(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<NoteReq>,
) -> ApiResult<Response> {
    note(&b.note, 10)?;
    decide(&st, &ctx, id, Decide::Revoke(&b.note)).await
}

#[cfg(test)]
mod tests {
    #[test]
    fn technique_ids() {
        for ok in ["AML.T0051", "AML.T0051.000"] {
            assert!(super::technique_id_ok(ok), "{ok}");
        }
        for bad in [
            "AML.T051",
            "AML.T0051.00",
            "AML.M0001",
            "AML.T0051x000",
            "aml.t0051",
        ] {
            assert!(!super::technique_id_ok(bad), "{bad}");
        }
    }
}
