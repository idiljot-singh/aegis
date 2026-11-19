//! Review layer (ADR 0026, ADR 0027; handoff Part S1): go/no-go decision, fix-first ranking and the
//! facts that keep techniques off a profile. Pure: integers only, every list sorted, ties end on
//! an ID. Nothing here changes a stored assessment.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use aegis_data::{Atlas, TechniqueId};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bundle::Bundle;
use crate::output::{Actual, Assessment, FindingStatus, NodeKind, Provenance, Tri};

/// Version of every threshold, order and formula in this module (ADR 0026).
pub const REVIEW_VERSION: u32 = 1;
/// Lower edge of the critical band (ADR 0017): a residual at or above this blocks.
pub const BLOCKER_MIN_RESIDUAL: u32 = 40;

/// One technique of a stored profile; built from `assessment_techniques` rows or an `Assessment`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechniqueRow {
    /// Technique ID.
    pub technique_id: String,
    /// Family (ADR 0022).
    pub family: String,
    /// Applies or undetermined.
    pub status: FindingStatus,
    /// Inherent score.
    pub inherent: u32,
    /// Defence factor in quarters.
    pub f: u32,
    /// Residual score.
    pub residual: u32,
}

impl TechniqueRow {
    /// The rows of one assessment, in its order (technique ID).
    pub fn from_assessment(a: &Assessment) -> Vec<TechniqueRow> {
        a.techniques
            .iter()
            .map(|t| TechniqueRow {
                technique_id: t.technique_id.clone(),
                family: t.score.family.clone(),
                status: t.status,
                inherent: t.score.inherent,
                f: t.score.f,
                residual: t.score.residual,
            })
            .collect()
    }
}

/// State of a control (ADR 0023). Only `implemented`, `verified` and `not_applicable` matter here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum ControlStatus {
    Open,
    InProgress,
    Implemented,
    Verified,
    NotApplicable,
}

/// An active risk acceptance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptanceRef {
    /// Acceptance ID.
    pub id: String,
    /// Last day it is active.
    pub expires_on: NaiveDate,
}

/// What `decide` needs besides the technique rows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecisionContext {
    /// An assessment exists.
    pub assessed: bool,
    /// The assessment used a signed rule set.
    pub rules_signed: bool,
    /// Any technique used an assumed data sensitivity.
    pub sensitivity_assumed: bool,
    /// `rules_changed`, `inputs_changed`, `controls_changed`.
    pub stale_reasons: Vec<String>,
    /// Technique ID to its active acceptance.
    pub accepted: BTreeMap<String, AcceptanceRef>,
    /// Facts older than the tenant's review period.
    pub stale_facts: u32,
    /// Age of the oldest fact, days.
    pub oldest_fact_days: u32,
}

/// Verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Verdict {
    Go,
    Conditional,
    NoGo,
    NotAssessed,
}

/// One reason for a verdict; serialised as `{ "code": "<snake_case>", ...fields }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Reason {
    Blocker {
        technique_id: String,
        residual: u32,
    },
    AcceptedBlocker {
        technique_id: String,
        residual: u32,
        acceptance_id: String,
        expires_on: NaiveDate,
    },
    PossibleBlocker {
        technique_id: String,
        residual: u32,
    },
    AssumedSensitivity,
    StaleProfile {
        reasons: Vec<String>,
    },
    RulesUnsigned,
    StaleFacts {
        count: u32,
        oldest_days: u32,
    },
}

/// The go/no-go answer with its reasons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    /// [`REVIEW_VERSION`].
    pub review_version: u32,
    /// Verdict.
    pub verdict: Verdict,
    /// Reasons in the order of ADR 0026.
    pub reasons: Vec<Reason>,
}

/// Technique order for every long list (ADR 0026): applies before undetermined, residual
/// descending, technique ID ascending.
pub fn technique_order(a: &TechniqueRow, b: &TechniqueRow) -> Ordering {
    a.status
        .cmp(&b.status)
        .then(b.residual.cmp(&a.residual))
        .then_with(|| a.technique_id.cmp(&b.technique_id))
}

/// The go/no-go verdict (ADR 0026, "Verdict").
pub fn decide(rows: &[TechniqueRow], ctx: &DecisionContext) -> Decision {
    let done = |verdict, reasons| Decision {
        review_version: REVIEW_VERSION,
        verdict,
        reasons,
    };
    if !ctx.assessed {
        return done(Verdict::NotAssessed, Vec::new());
    }
    let mut sorted: Vec<&TechniqueRow> = rows.iter().collect();
    sorted.sort_by(|a, b| technique_order(a, b));
    let blockers: Vec<&TechniqueRow> = sorted
        .iter()
        .copied()
        .filter(|r| r.status == FindingStatus::Applies && r.residual >= BLOCKER_MIN_RESIDUAL)
        .collect();
    let unaccepted: Vec<Reason> = blockers
        .iter()
        .filter(|r| !ctx.accepted.contains_key(&r.technique_id))
        .map(|r| Reason::Blocker {
            technique_id: r.technique_id.clone(),
            residual: r.residual,
        })
        .collect();
    if !unaccepted.is_empty() {
        return done(Verdict::NoGo, unaccepted);
    }
    let mut reasons = Vec::new();
    for r in &blockers {
        if let Some(a) = ctx.accepted.get(&r.technique_id) {
            reasons.push(Reason::AcceptedBlocker {
                technique_id: r.technique_id.clone(),
                residual: r.residual,
                acceptance_id: a.id.clone(),
                expires_on: a.expires_on,
            });
        }
    }
    for r in sorted
        .iter()
        .filter(|r| r.status == FindingStatus::Undetermined && r.residual >= BLOCKER_MIN_RESIDUAL)
    {
        reasons.push(Reason::PossibleBlocker {
            technique_id: r.technique_id.clone(),
            residual: r.residual,
        });
    }
    if ctx.sensitivity_assumed {
        reasons.push(Reason::AssumedSensitivity);
    }
    if !ctx.stale_reasons.is_empty() {
        reasons.push(Reason::StaleProfile {
            reasons: ctx.stale_reasons.clone(),
        });
    }
    if !ctx.rules_signed {
        reasons.push(Reason::RulesUnsigned);
    }
    if ctx.stale_facts > 0 {
        reasons.push(Reason::StaleFacts {
            count: ctx.stale_facts,
            oldest_days: ctx.oldest_fact_days,
        });
    }
    let verdict = if reasons.is_empty() {
        Verdict::Go
    } else {
        Verdict::Conditional
    };
    done(verdict, reasons)
}

/// What one control would do to one technique.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixEffect {
    /// Technique ID.
    pub technique_id: String,
    /// Stored residual.
    pub residual_before: u32,
    /// Residual with this control implemented.
    pub residual_after: u32,
}

/// A control to fix, with what it would change on one asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fix {
    /// Mitigation ID.
    pub mitigation_id: String,
    /// Name in the pinned release.
    pub name: String,
    /// Blockers (residual of 40 or more) that would drop below 40.
    pub blockers_cleared: u32,
    /// Drop of the asset score if this control alone were implemented.
    pub gain: u32,
    /// Applying techniques the mitigation covers.
    pub covers: u32,
    /// Per covered technique, by technique ID.
    pub effects: Vec<FixEffect>,
}

/// ADR 0022 total over the applying techniques, with some residuals overridden.
fn family_total(rows: &[&TechniqueRow], residual: impl Fn(usize) -> u32) -> u32 {
    let mut fam: BTreeMap<&str, u32> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        let e = fam.entry(r.family.as_str()).or_default();
        *e = (*e).max(residual(i));
    }
    fam.values().sum()
}

/// Fix-first ranking for one asset (ADR 0026). A mitigation missing from `controls` is `open`.
pub fn rank_fixes(
    rows: &[TechniqueRow],
    atlas: &Atlas,
    controls: &BTreeMap<String, ControlStatus>,
) -> Vec<Fix> {
    let mut applying: Vec<&TechniqueRow> = rows
        .iter()
        .filter(|r| r.status == FindingStatus::Applies)
        .collect();
    applying.sort_by(|a, b| a.technique_id.cmp(&b.technique_id));
    // mitigation ID -> indexes into `applying`
    let mut covered: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, r) in applying.iter().enumerate() {
        let Ok(tid) = TechniqueId::from_str(&r.technique_id) else {
            continue;
        };
        for link in atlas.mitigations_for(&tid) {
            let m = link.mitigation.as_str();
            if matches!(
                controls.get(m),
                Some(
                    ControlStatus::Implemented
                        | ControlStatus::Verified
                        | ControlStatus::NotApplicable
                )
            ) {
                continue;
            }
            let e = covered.entry(m).or_default();
            if e.last() != Some(&i) {
                e.push(i);
            }
        }
    }
    let before = family_total(&applying, |i| applying.get(i).map_or(0, |r| r.residual));
    let mut fixes: Vec<Fix> = covered
        .into_iter()
        .map(|(m, idx)| {
            let after_of = |i: usize| {
                applying.get(i).map_or(0, |r| {
                    if idx.contains(&i) {
                        (r.inherent * r.f.min(2)).div_ceil(4)
                    } else {
                        r.residual
                    }
                })
            };
            let after = family_total(&applying, after_of);
            let effects: Vec<FixEffect> = idx
                .iter()
                .filter_map(|i| applying.get(*i).map(|r| (*i, r)))
                .map(|(i, r)| FixEffect {
                    technique_id: r.technique_id.clone(),
                    residual_before: r.residual,
                    residual_after: after_of(i),
                })
                .collect();
            let cleared = effects
                .iter()
                .filter(|e| {
                    e.residual_before >= BLOCKER_MIN_RESIDUAL
                        && e.residual_after < BLOCKER_MIN_RESIDUAL
                })
                .count();
            let id = aegis_data::MitigationId::from_str(m).ok();
            Fix {
                mitigation_id: m.to_owned(),
                name: id
                    .and_then(|i| atlas.mitigation(&i).map(|x| x.name.clone()))
                    .unwrap_or_default(),
                blockers_cleared: u32::try_from(cleared).unwrap_or(u32::MAX),
                gain: before.saturating_sub(after),
                covers: u32::try_from(effects.len()).unwrap_or(u32::MAX),
                effects,
            }
        })
        .collect();
    fixes.sort_by(|a, b| {
        b.blockers_cleared
            .cmp(&a.blockers_cleared)
            .then(b.gain.cmp(&a.gain))
            .then(b.covers.cmp(&a.covers))
            .then_with(|| a.mitigation_id.cmp(&b.mitigation_id))
    });
    fixes
}

/// A control's effect summed over assets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrgFix {
    /// Mitigation ID.
    pub mitigation_id: String,
    /// Name.
    pub name: String,
    /// Sum of `blockers_cleared`.
    pub blockers_cleared: u32,
    /// Sum of `gain`.
    pub gain: u32,
    /// Sum of `covers`.
    pub covers: u32,
    /// Assets where the mitigation is a candidate.
    pub assets: u32,
}

/// Organisation ranking (ADR 0026): same order, asset count before the ID.
pub fn sum_fixes(per_asset: &[Vec<Fix>]) -> Vec<OrgFix> {
    let mut by: BTreeMap<&str, OrgFix> = BTreeMap::new();
    for f in per_asset.iter().flatten() {
        let e = by
            .entry(f.mitigation_id.as_str())
            .or_insert_with(|| OrgFix {
                mitigation_id: f.mitigation_id.clone(),
                name: f.name.clone(),
                blockers_cleared: 0,
                gain: 0,
                covers: 0,
                assets: 0,
            });
        e.blockers_cleared += f.blockers_cleared;
        e.gain += f.gain;
        e.covers += f.covers;
        e.assets += 1;
    }
    let mut v: Vec<OrgFix> = by.into_values().collect();
    v.sort_by(|a, b| {
        b.blockers_cleared
            .cmp(&a.blockers_cleared)
            .then(b.gain.cmp(&a.gain))
            .then(b.covers.cmp(&a.covers))
            .then(b.assets.cmp(&a.assets))
            .then_with(|| a.mitigation_id.cmp(&b.mitigation_id))
    });
    v
}

/// The stored output could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("stored assessment output is malformed: {0}")]
pub struct ReviewError(pub String);

/// An answer that keeps techniques off a profile (ADR 0027).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClearingFact {
    /// Asset the fact belongs to (`self` resolved to the focus asset).
    pub asset_id: String,
    /// Its type.
    pub asset_type: String,
    /// Attribute.
    pub attribute: String,
    /// Value found (for `effective_capabilities`: the presence of the tested values).
    pub value: Value,
    /// Provenance, when the output has one.
    pub provenance: Option<Provenance>,
    /// Rules the fact pushed towards false, sorted.
    pub rules: Vec<String>,
    /// Their techniques, sorted.
    pub techniques: Vec<String>,
}

#[derive(Deserialize)]
struct OutDoc {
    asset: OutAsset,
    evaluations: Vec<EvalDoc>,
}
#[derive(Deserialize)]
struct OutAsset {
    id: String,
    #[serde(rename = "type")]
    asset_type: String,
}
#[derive(Deserialize)]
struct EvalDoc {
    rule_id: String,
    result: Tri,
    evidence: Vec<EvDoc>,
}
#[derive(Deserialize)]
struct EvDoc {
    path: String,
    subject: String,
    node: NodeKind,
    attribute: Option<String>,
    actual: Option<Actual>,
    provenance: Option<Provenance>,
    result: Tri,
}

/// Facts that pushed a false rule towards "does not apply" (ADR 0027). Rules missing from the
/// bundle (rules changed) are skipped.
pub fn clearing_facts(output: &Value, bundle: &Bundle) -> Result<Vec<ClearingFact>, ReviewError> {
    let doc: OutDoc =
        serde_json::from_value(output.clone()).map_err(|e| ReviewError(e.to_string()))?;
    let mut facts: BTreeMap<(String, String), ClearingFact> = BTreeMap::new();
    for ev in doc.evaluations.iter().filter(|e| e.result == Tri::False) {
        let Some(rule) = bundle.rules.rules().iter().find(|r| r.id == ev.rule_id) else {
            continue;
        };
        for e in ev.evidence.iter().filter(|e| e.node == NodeKind::Attr) {
            let nots = e.path.split('.').filter(|s| *s == "not").count();
            let pushes = match e.result {
                Tri::False => nots % 2 == 0,
                Tri::True => nots % 2 == 1,
                Tri::Unknown => false,
            };
            if !pushes {
                continue;
            }
            let (asset_id, asset_type) = match e.subject.split_once(':') {
                Some((t, i)) => (i.to_owned(), t.to_owned()),
                None => (doc.asset.id.clone(), doc.asset.asset_type.clone()),
            };
            let mut found: Vec<(String, String, String, Value, Option<Provenance>)> = Vec::new();
            match (&e.actual, &e.attribute) {
                (Some(Actual::Value(v)), Some(attr)) => found.push((
                    asset_id,
                    asset_type,
                    attr.clone(),
                    v.clone(),
                    e.provenance.clone(),
                )),
                (Some(Actual::Derived(d)), _) => {
                    let value =
                        serde_json::to_value(&d.values).map_err(|x| ReviewError(x.to_string()))?;
                    let sources = e
                        .provenance
                        .as_ref()
                        .and_then(|p| p.sources.as_ref())
                        .map_or(&[][..], Vec::as_slice);
                    for s in sources.iter().filter(|s| s.has_capabilities) {
                        found.push((
                            s.asset_id.clone(),
                            s.asset_type.clone(),
                            "capabilities".to_owned(),
                            value.clone(),
                            None,
                        ));
                    }
                }
                _ => {}
            }
            for (a, t, attr, value, provenance) in found {
                let f = facts
                    .entry((a.clone(), attr.clone()))
                    .or_insert_with(|| ClearingFact {
                        asset_id: a,
                        asset_type: t,
                        attribute: attr,
                        value,
                        provenance,
                        rules: Vec::new(),
                        techniques: Vec::new(),
                    });
                f.rules.push(rule.id.clone());
                f.techniques.extend(rule.techniques.iter().cloned());
            }
        }
    }
    let mut out: Vec<ClearingFact> = facts.into_values().collect();
    for f in &mut out {
        f.rules = f
            .rules
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        f.techniques = f
            .techniques
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
    }
    out.sort_by(|a, b| {
        b.techniques
            .len()
            .cmp(&a.techniques.len())
            .then_with(|| a.asset_id.cmp(&b.asset_id))
            .then_with(|| a.attribute.cmp(&b.attribute))
    });
    Ok(out)
}

/// The three parts of an offline review (`aegis-cli assess`): no controls, no acceptances and no
/// fact ages, so `stale_facts` is never a reason here.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Review {
    /// Verdict and reasons.
    pub decision: Decision,
    /// Fix-first list, ranked.
    pub fixes: Vec<Fix>,
    /// Answers that keep techniques off the profile.
    pub clearing_facts: Vec<ClearingFact>,
}

/// Review one fresh assessment with no stored controls, acceptances or fact ages.
pub fn review_offline(
    a: &Assessment,
    bundle: &Bundle,
    atlas: &Atlas,
) -> Result<Review, ReviewError> {
    let rows = TechniqueRow::from_assessment(a);
    let ctx = DecisionContext {
        assessed: true,
        rules_signed: a.rule_set.signed,
        sensitivity_assumed: a.techniques.iter().any(|t| t.score.d_assumed),
        ..DecisionContext::default()
    };
    let output = serde_json::to_value(a).map_err(|e| ReviewError(e.to_string()))?;
    Ok(Review {
        decision: decide(&rows, &ctx),
        fixes: rank_fixes(&rows, atlas, &BTreeMap::new()),
        clearing_facts: clearing_facts(&output, bundle)?,
    })
}
