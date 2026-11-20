//! The report model (handoff P1) and the CSV and Navigator rows, all from one `TenantTx` and the
//! same Part S, T and X calculations the screens use.

use std::collections::BTreeMap;

use aegis_db::TenantTx;
use aegis_db::controls::Control;
use aegis_db::risk::RiskAcceptance;
use aegis_engine::review::{self, Reason, Verdict};
use chrono::{NaiveDate, Utc};
use serde_json::Value;
use uuid::Uuid;

use super::{Block, LayerEntry, Report, Table};
use crate::data::{self, ReviewInputs};
use crate::error::{ApiError, ApiResult};
use crate::routes::review::{coverage_items, review_one, visible_crosswalks};
use crate::{AppState, EngineHandle};

/// Everything a report or export reads.
pub struct Loaded {
    pub inputs: BTreeMap<Uuid, ReviewInputs>,
    pub controls: Vec<Control>,
    pub acceptances: Vec<RiskAcceptance>,
    pub emails: BTreeMap<Uuid, String>,
}

/// Load for the organisation or one asset (`404` unknown or deleted).
pub async fn load(st: &AppState, tx: &mut TenantTx<'_>, asset: Option<Uuid>) -> ApiResult<Loaded> {
    let inputs = data::review_inputs(tx, st.eng.engine.as_ref(), asset).await?;
    let mut controls = data::all_controls(tx, true).await?;
    controls.extend(data::all_controls(tx, false).await?);
    let mut acceptances = data::all_acceptances(tx).await?;
    if let Some(a) = asset {
        controls.retain(|c| c.asset.id == a);
        acceptances.retain(|r| r.asset.id == a);
    }
    Ok(Loaded {
        inputs,
        controls,
        acceptances,
        emails: data::member_emails(tx).await?,
    })
}

fn verdict(v: Verdict) -> &'static str {
    match v {
        Verdict::Go => "go",
        Verdict::Conditional => "conditional",
        Verdict::NoGo => "no_go",
        Verdict::NotAssessed => "not_assessed",
    }
}

fn blockers(reasons: &[Reason]) -> usize {
    reasons
        .iter()
        .filter(|r| matches!(r, Reason::Blocker { .. } | Reason::AcceptedBlocker { .. }))
        .count()
}

fn opt<T: ToString>(v: Option<T>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

fn rule<'a>(eng: &'a EngineHandle, id: &str) -> Option<&'a Value> {
    eng.rules.iter().find(|r| r["id"] == id)
}

fn rule_text(eng: &EngineHandle, id: &str, field: &str) -> String {
    rule(eng, id)
        .and_then(|r| r[field].as_str())
        .unwrap_or_default()
        .to_owned()
}

fn email(l: &Loaded, id: Option<Uuid>) -> String {
    id.and_then(|i| l.emails.get(&i).cloned())
        .unwrap_or_default()
}

/// One row per live asset (P2 `assets`), highest score first.
fn asset_rows(l: &Loaded) -> ApiResult<Vec<Vec<String>>> {
    let mut rows = Vec::new();
    for inp in l.inputs.values() {
        let r = review_one(inp, None)?;
        let a = inp.db.assessment.as_ref();
        rows.push((
            a.map_or(-1, |a| a.score),
            vec![
                inp.db.asset.id.to_string(),
                inp.db.asset.name.clone(),
                inp.db.asset.asset_type.clone(),
                verdict(r.decision.verdict).into(),
                opt(a.map(|a| a.score)),
                opt(a.map(|a| &a.rating)),
                opt(a.map(|a| a.potential_score)),
                opt(a.map(|a| &a.potential_rating)),
                blockers(&r.decision.reasons).to_string(),
                inp.ctx.stale_facts.to_string(),
                opt(a.map(|a| a.created_at.to_rfc3339())),
            ],
        ));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1[0].cmp(&b.1[0])));
    Ok(rows.into_iter().map(|r| r.1).collect())
}

fn control_rows(l: &Loaded) -> Vec<Vec<String>> {
    l.controls
        .iter()
        .map(|c| {
            vec![
                c.id.to_string(),
                c.asset.id.to_string(),
                c.asset.name.clone(),
                c.mitigation.id.clone(),
                c.mitigation.name.clone().unwrap_or_default(),
                c.status.as_str().into(),
                c.engine_state.into(),
                c.relevant.to_string(),
                email(l, c.owner.as_ref().map(|o| o.id)),
                opt(c.due_on),
                opt(c.implemented_at.map(|t| t.to_rfc3339())),
                opt(c.verified_at.map(|t| t.to_rfc3339())),
                email(l, c.verified_by_user_id),
                c.evidence_count.to_string(),
            ]
        })
        .collect()
}

fn acceptance_rows(l: &Loaded) -> Vec<Vec<String>> {
    l.acceptances
        .iter()
        .map(|r| {
            vec![
                r.id.to_string(),
                r.asset.id.to_string(),
                r.asset.name.clone(),
                r.technique_id.clone(),
                r.status.clone(),
                r.reason.clone(),
                r.expires_on.to_string(),
                email(l, Some(r.requested_by.id)),
                r.requested_at.to_rfc3339(),
                email(l, r.decided_by.as_ref().map(|p| p.id)),
                opt(r.decided_at.map(|t| t.to_rfc3339())),
            ]
        })
        .collect()
}

fn coverage_rows(st: &AppState, l: &Loaded) -> ApiResult<Vec<Vec<String>>> {
    let relevant: Vec<Control> = l.controls.iter().filter(|c| c.relevant).cloned().collect();
    let inp = data::coverage_from(&l.inputs, &relevant);
    let mut rows = Vec::new();
    for c in visible_crosswalks(st.cfg.allow_unsigned_rules)? {
        for i in coverage_items(c, &inp) {
            let s = |k: &str| match &i[k] {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                v => v.to_string(),
            };
            rows.push(vec![
                c.id.clone(),
                c.version.clone(),
                s("item_id"),
                s("title"),
                s("status"),
                s("exposures"),
                s("defended"),
                s("controls_relevant"),
                s("controls_in_place"),
            ]);
        }
    }
    Ok(rows)
}

/// Rows of a CSV export (P2 column order); `kind` is already checked.
pub async fn export_rows(
    st: &AppState,
    tx: &mut TenantTx<'_>,
    kind: &str,
) -> ApiResult<Vec<Vec<String>>> {
    let l = load(st, tx, None).await?;
    match kind {
        "assets" => asset_rows(&l),
        "controls" => Ok(control_rows(&l)),
        "risk_acceptances" => Ok(acceptance_rows(&l)),
        "framework_coverage" => coverage_rows(st, &l),
        "findings" => {
            let f = data::all_findings(tx, None).await?;
            Ok(f.iter()
                .map(|f| {
                    let residual = l
                        .inputs
                        .get(&f.asset.id)
                        .and_then(|i| {
                            i.db.techniques
                                .iter()
                                .find(|t| t.technique_id == f.technique_id)
                        })
                        .map(|t| t.residual.to_string())
                        .unwrap_or_default();
                    vec![
                        f.asset.id.to_string(),
                        f.asset.name.clone(),
                        f.technique_id.clone(),
                        data::technique_name(&f.technique_id),
                        f.status.clone(),
                        f.severity.clone(),
                        residual,
                        f.rule_id.clone(),
                        rule_text(&st.eng, &f.rule_id, "title"),
                        rule_text(&st.eng, &f.rule_id, "rationale"),
                    ]
                })
                .collect())
        }
        _ => Err(ApiError::not_found()),
    }
}

/// Navigator entries (P4): organisation scores count the assets where the technique applies;
/// an asset's score is its residual, with the rule IDs in the comment.
pub async fn navigator_entries(
    st: &AppState,
    tx: &mut TenantTx<'_>,
    asset: Option<Uuid>,
) -> ApiResult<Vec<LayerEntry>> {
    let inputs = data::review_inputs(tx, st.eng.engine.as_ref(), asset).await?;
    let rows = inputs
        .values()
        .flat_map(|i| i.db.techniques.iter())
        .filter(|t| t.status == "applies");
    if asset.is_none() {
        let mut n: BTreeMap<String, i64> = BTreeMap::new();
        for t in rows {
            *n.entry(t.technique_id.clone()).or_default() += 1;
        }
        return Ok(n
            .into_iter()
            .map(|(id, c)| (id, c, format!("applies on {c} assets")))
            .collect());
    }
    let findings = data::all_findings(tx, asset).await?;
    Ok(rows
        .map(|t| {
            let mut rules: Vec<&str> = findings
                .iter()
                .filter(|f| f.technique_id == t.technique_id && f.status == "applies")
                .map(|f| f.rule_id.as_str())
                .collect();
            rules.sort_unstable();
            rules.dedup();
            let comment = format!("{}; residual {}", rules.join(", "), t.residual);
            (t.technique_id.clone(), i64::from(t.residual), comment)
        })
        .collect())
}

fn table(header: &[&str], rows: Vec<Vec<String>>) -> Block {
    Block::Table(Table {
        header: header.iter().map(|h| (*h).to_owned()).collect(),
        rows,
    })
}

const METHOD: &[&str] = &[
    "Score. Each technique that applies gets an inherent score from its severity and the asset's data sensitivity, divided by the control factor F of its best linked mitigation (F = 4 with no control, 2 when implemented, 1 when verified), rounded up. A technique family is counted once, by its highest residual (ADR 0017, ADR 0022).",
    "Verdict. No-go when any technique that applies has a residual of 40 or more (the critical band) and no active risk acceptance; go with conditions for accepted blockers, possible blockers among undetermined techniques, assumed sensitivity, a stale profile, unsigned rules or facts due for re-checking; otherwise go (ADR 0026).",
    "Fix first. Mitigations are ranked by blockers cleared, then total residual removed, then techniques covered, then ID (ADR 0026).",
    "Clearing facts. An answer that keeps a technique off the profile is listed so it can be re-checked; facts older than the tenant's review period are stale (ADR 0027).",
    "Limits. Results rest on the facts recorded and the signed rule set; techniques the rules cannot decide are listed as undetermined. Mapped by signed rules, not by AI. Not a guarantee of security.",
];

/// The P1 report for the organisation (`None`) or one asset.
pub async fn report(
    st: &AppState,
    tx: &mut TenantTx<'_>,
    asset: Option<Uuid>,
    by: Uuid,
) -> ApiResult<Report> {
    let l = load(st, tx, asset).await?;
    let tenant = aegis_db::tenancy::get_tenant(tx).await?;
    let members = data::member_names(tx).await?;
    let atlas = aegis_data::pinned().map_err(|e| ApiError::internal(e))?;
    let rs = st.eng.engine.rule_set();
    let now = Utc::now();
    let today = now.date_naive();
    let kind = if asset.is_some() {
        "Asset report"
    } else {
        "Organisation report"
    };
    let cws = visible_crosswalks(false)?;
    let mut b = vec![
        Block::Heading(format!("AEGIS {kind}: {}", tenant.name)),
        Block::Heading("1. Cover and versions".into()),
        Block::Para("Mapped by signed rules, not by AI. Not a guarantee of security.".into()),
        table(
            &["Item", "Value"],
            [
                (
                    "Generated at (UTC)",
                    now.format("%Y-%m-%d %H:%M").to_string(),
                ),
                (
                    "Generated by",
                    members.get(&by).cloned().unwrap_or_default(),
                ),
                ("AEGIS version", env!("CARGO_PKG_VERSION").to_owned()),
                ("Engine version", rs.engine_version.clone()),
                ("Scoring version", rs.scoring_version.to_string()),
                ("Review version", review::REVIEW_VERSION.to_string()),
                ("Rule set", format!("{} {}", rs.id, rs.version)),
                ("Rule set fingerprint", aegis_db::hex(&rs.bundle_sha256)),
                ("Rule set signed", rs.signed.to_string()),
                ("ATLAS release", atlas.release().to_owned()),
            ]
            .into_iter()
            .chain(cws.iter().map(|c| {
                (
                    "Crosswalk",
                    format!("{} {} (signed: {})", c.id, c.version, c.signoff.is_some()),
                )
            }))
            .map(|(k, v)| vec![k.to_owned(), v])
            .collect(),
        ),
    ];

    // 2. Summary.
    let mut verdicts: BTreeMap<&str, u32> = BTreeMap::new();
    let mut per_asset = Vec::new();
    let mut all_fixes = Vec::new();
    for inp in l.inputs.values() {
        let r = review_one(inp, None)?;
        *verdicts.entry(verdict(r.decision.verdict)).or_default() += 1;
        all_fixes.push(r.fixes.clone());
        per_asset.push((inp, r));
    }
    let assessed: Vec<_> = l
        .inputs
        .values()
        .filter_map(|i| i.db.assessment.as_ref())
        .collect();
    let mut ratings: BTreeMap<&str, u32> = BTreeMap::new();
    for a in &assessed {
        *ratings.entry(a.rating.as_str()).or_default() += 1;
    }
    let relevant: Vec<&Control> = l.controls.iter().filter(|c| c.relevant).collect();
    let by_status = |s: &str| relevant.iter().filter(|c| c.status.as_str() == s).count();
    let active = l.acceptances.iter().filter(|r| r.status == "active");
    let expired_30 = l
        .acceptances
        .iter()
        .filter(|r| r.status == "expired" && (today - r.expires_on).num_days() <= 30);
    let fmt = |m: &BTreeMap<&str, u32>| {
        m.iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    b.push(Block::Heading("2. Summary".into()));
    b.push(table(
        &["Measure", "Value"],
        [
            ("Verdicts", fmt(&verdicts)),
            ("Assets total", l.inputs.len().to_string()),
            ("Assets assessed", assessed.len().to_string()),
            (
                "Score total",
                assessed
                    .iter()
                    .map(|a| i64::from(a.score))
                    .sum::<i64>()
                    .to_string(),
            ),
            ("Ratings", fmt(&ratings)),
            (
                "Blockers",
                per_asset
                    .iter()
                    .map(|(_, r)| blockers(&r.decision.reasons))
                    .sum::<usize>()
                    .to_string(),
            ),
            ("Controls relevant", relevant.len().to_string()),
            ("Controls implemented", by_status("implemented").to_string()),
            ("Controls verified", by_status("verified").to_string()),
            (
                "Controls not applicable",
                by_status("not_applicable").to_string(),
            ),
            ("Controls open", by_status("open").to_string()),
            ("Controls in progress", by_status("in_progress").to_string()),
            (
                "Controls overdue",
                relevant.iter().filter(|c| c.overdue).count().to_string(),
            ),
            ("Acceptances active", active.clone().count().to_string()),
            (
                "Acceptances expiring within 14 days",
                active.filter(|r| r.expiring_soon).count().to_string(),
            ),
            (
                "Acceptances expired in the last 30 days",
                expired_30.count().to_string(),
            ),
        ]
        .into_iter()
        .map(|(k, v)| vec![k.to_owned(), v])
        .collect(),
    ));

    // 3. Fix first.
    b.push(Block::Heading("3. Fix first".into()));
    let fix_rows: Vec<Vec<String>> = if asset.is_some() {
        all_fixes
            .first()
            .into_iter()
            .flatten()
            .take(10)
            .map(|f| {
                vec![
                    f.mitigation_id.clone(),
                    f.name.clone(),
                    f.blockers_cleared.to_string(),
                    f.gain.to_string(),
                    f.covers.to_string(),
                ]
            })
            .collect()
    } else {
        review::sum_fixes(&all_fixes)
            .into_iter()
            .take(10)
            .map(|f| {
                vec![
                    format!("{} ({} assets)", f.mitigation_id, f.assets),
                    f.name,
                    f.blockers_cleared.to_string(),
                    f.gain.to_string(),
                    f.covers.to_string(),
                ]
            })
            .collect()
    };
    b.push(table(
        &["Mitigation", "Name", "Blockers cleared", "Gain", "Covers"],
        fix_rows,
    ));

    // 4. Assets.
    b.push(Block::Heading("4. Assets".into()));
    b.push(table(
        &[
            "Name",
            "Type",
            "Verdict",
            "Score",
            "Rating",
            "Potential",
            "Potential rating",
            "Assessed at",
            "Stale",
        ],
        per_asset
            .iter()
            .map(|(i, r)| {
                let a = i.db.assessment.as_ref();
                vec![
                    i.db.asset.name.clone(),
                    i.db.asset.asset_type.clone(),
                    verdict(r.decision.verdict).into(),
                    opt(a.map(|a| a.score)),
                    opt(a.map(|a| &a.rating)),
                    opt(a.map(|a| a.potential_score)),
                    opt(a.map(|a| &a.potential_rating)),
                    opt(a.map(|a| a.created_at.format("%Y-%m-%d").to_string())),
                    (!i.db.stale_reasons.is_empty()).to_string(),
                ]
            })
            .collect(),
    ));

    // 5. Open controls, in each asset's fix-first order.
    let order: BTreeMap<Uuid, Vec<String>> = per_asset
        .iter()
        .map(|(i, r)| {
            (
                i.db.asset.id,
                r.fixes.iter().map(|f| f.mitigation_id.clone()).collect(),
            )
        })
        .collect();
    let mut open: Vec<&&Control> = relevant
        .iter()
        .filter(|c| {
            !matches!(
                c.status.as_str(),
                "implemented" | "verified" | "not_applicable"
            )
        })
        .collect();
    let pos = |c: &Control| {
        order
            .get(&c.asset.id)
            .and_then(|o| o.iter().position(|m| *m == c.mitigation.id))
            .unwrap_or(usize::MAX)
    };
    open.sort_by(|a, b| {
        (&a.asset.name, a.asset.id, pos(a), &a.mitigation.id).cmp(&(
            &b.asset.name,
            b.asset.id,
            pos(b),
            &b.mitigation.id,
        ))
    });
    b.push(Block::Heading("5. Open controls".into()));
    b.push(table(
        &["Asset", "Mitigation", "Status", "Owner", "Due", "Overdue"],
        open.iter()
            .map(|c| {
                vec![
                    c.asset.name.clone(),
                    format!(
                        "{} {}",
                        c.mitigation.id,
                        c.mitigation.name.clone().unwrap_or_default()
                    ),
                    c.status.as_str().into(),
                    c.owner
                        .as_ref()
                        .and_then(|o| o.display_name.clone())
                        .unwrap_or_default(),
                    opt(c.due_on),
                    c.overdue.to_string(),
                ]
            })
            .collect(),
    ));

    // 6. Exceptions register (period: the last 365 days).
    let start: NaiveDate = today - chrono::Duration::days(365);
    let name = |p: Option<&aegis_db::controls::PersonRef>| {
        p.map(|p| {
            p.display_name
                .clone()
                .unwrap_or_else(|| "former member".into())
        })
        .unwrap_or_default()
    };
    b.push(Block::Heading("6. Exceptions register".into()));
    b.push(table(
        &[
            "Asset",
            "Technique",
            "Status",
            "Reason",
            "Requester",
            "Approver",
            "Requested",
            "Expires",
        ],
        l.acceptances
            .iter()
            .filter(|r| {
                matches!(r.status.as_str(), "requested" | "active")
                    || r.decided_at.is_some_and(|d| d.date_naive() >= start)
                    || r.revoked_at.is_some_and(|d| d.date_naive() >= start)
                    || r.expires_on >= start
            })
            .map(|r| {
                vec![
                    r.asset.name.clone(),
                    r.technique_id.clone(),
                    r.status.clone(),
                    r.reason.clone(),
                    name(Some(&r.requested_by)),
                    name(r.decided_by.as_ref()),
                    r.requested_at.format("%Y-%m-%d").to_string(),
                    r.expires_on.to_string(),
                ]
            })
            .collect(),
    ));

    // 7. Framework coverage (signed crosswalks only).
    b.push(Block::Heading("7. Framework coverage".into()));
    let cov_in = data::coverage_from(
        &l.inputs,
        &relevant.iter().map(|c| (*c).clone()).collect::<Vec<_>>(),
    );
    for c in &cws {
        b.push(Block::Para(format!("{} {}: {}", c.id, c.version, c.title)));
        b.push(table(
            &[
                "Item",
                "Title",
                "Status",
                "Exposures",
                "Defended",
                "Controls relevant",
                "In place",
            ],
            coverage_items(c, &cov_in)
                .iter()
                .map(|i| {
                    [
                        "item_id",
                        "title",
                        "status",
                        "exposures",
                        "defended",
                        "controls_relevant",
                        "controls_in_place",
                    ]
                    .iter()
                    .map(|k| match &i[*k] {
                        Value::String(s) => s.clone(),
                        v => v.to_string(),
                    })
                    .collect()
                })
                .collect(),
        ));
    }
    if cws.is_empty() {
        b.push(Block::Para("No signed crosswalk.".into()));
    }

    // 8. Facts, counted once per (asset, attribute).
    let facts = data::dedup_facts(l.inputs.values());
    let mut sources: BTreeMap<&str, u32> = BTreeMap::new();
    for f in &facts {
        *sources.entry(f.source.as_str()).or_default() += 1;
    }
    b.push(Block::Heading("8. Facts".into()));
    b.push(Block::Para(format!("Facts by source: {}", fmt(&sources))));
    b.push(table(
        &["Asset", "Attribute", "Source", "Age (days)"],
        facts
            .iter()
            .filter(|f| f.stale)
            .map(|f| {
                vec![
                    f.asset_name.clone(),
                    f.attribute.clone(),
                    f.source.clone(),
                    f.age_days.to_string(),
                ]
            })
            .collect(),
    ));

    // 9. Method.
    b.push(Block::Heading("9. Method".into()));
    b.extend(METHOD.iter().map(|m| Block::Para((*m).into())));

    // Appendix: the 100 highest scores (organisation) or the one asset.
    per_asset.sort_by(|a, b| {
        let s = |i: &ReviewInputs| i.db.assessment.as_ref().map_or(-1, |a| a.score);
        s(b.0)
            .cmp(&s(a.0))
            .then_with(|| a.0.db.asset.id.cmp(&b.0.db.asset.id))
    });
    b.push(Block::Heading("Appendix: assets in detail".into()));
    if per_asset.len() > 100 {
        b.push(Block::Para(format!(
            "{} more assets are left out; the CSV exports list every asset.",
            per_asset.len() - 100
        )));
    }
    let findings = data::all_findings(tx, asset).await?;
    for (inp, r) in per_asset.iter().take(100) {
        b.push(Block::Heading(format!(
            "{} ({})",
            inp.db.asset.name, inp.db.asset.asset_type
        )));
        b.push(Block::Para(format!(
            "Verdict: {}. Reasons: {}",
            verdict(r.decision.verdict),
            serde_json::to_string(&r.decision.reasons).unwrap_or_default()
        )));
        let mut rows = inp.rows.clone();
        rows.sort_by(review::technique_order);
        b.push(table(
            &[
                "Technique",
                "Name",
                "Status",
                "Residual",
                "Calculation",
                "Rules",
            ],
            rows.iter()
                .map(|t| {
                    let rules: Vec<String> = findings
                        .iter()
                        .filter(|f| {
                            f.asset.id == inp.db.asset.id && f.technique_id == t.technique_id
                        })
                        .map(|f| {
                            format!(
                                "{} {}: {}",
                                f.rule_id,
                                rule_text(&st.eng, &f.rule_id, "title"),
                                rule_text(&st.eng, &f.rule_id, "rationale")
                            )
                        })
                        .collect();
                    vec![
                        t.technique_id.clone(),
                        data::technique_name(&t.technique_id),
                        serde_json::to_value(t.status)
                            .ok()
                            .and_then(|v| v.as_str().map(str::to_owned))
                            .unwrap_or_default(),
                        t.residual.to_string(),
                        format!("{} / F {}", t.inherent, t.f),
                        rules.join("; "),
                    ]
                })
                .collect(),
        ));
        b.push(table(
            &["Control", "Status", "Verified by", "Verified at"],
            l.controls
                .iter()
                .filter(|c| c.asset.id == inp.db.asset.id && c.relevant)
                .map(|c| {
                    vec![
                        format!(
                            "{} {}",
                            c.mitigation.id,
                            c.mitigation.name.clone().unwrap_or_default()
                        ),
                        c.status.as_str().into(),
                        c.verified_by_user_id
                            .and_then(|u| members.get(&u).cloned())
                            .unwrap_or_default(),
                        opt(c.verified_at.map(|t| t.format("%Y-%m-%d").to_string())),
                    ]
                })
                .collect(),
        ));
    }
    Ok(Report {
        kind: kind.into(),
        generated_at: now.format("%Y-%m-%d %H:%M UTC").to_string(),
        blocks: b,
    })
}
