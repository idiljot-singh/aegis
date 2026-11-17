//! Derived attribute, three-valued evaluation, findings, questions and scoring (A6, A7, A9).

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use aegis_data::{Atlas, Maturity, TechniqueId};
use serde_json::Value;

use crate::bundle::Bundle;
use crate::graph::{AssetInput, ValidatedAssetGraph};
use crate::output::*;
use crate::rules::{Condition, Operator, Rule, Severity};
use crate::vocabulary::{CAPABILITIES, DATA_SENSITIVITY, EFFECTIVE_CAPABILITIES};

/// A missing fact: (asset ID, attribute), keyed by its written name.
type Missing = BTreeMap<String, (String, String)>;

struct Eff {
    out: DerivedSet,
    /// Written names of sources missing `capabilities`.
    missing: Vec<(String, (String, String))>,
}

impl Eff {
    fn presence(&self, v: &str) -> Presence {
        self.out.values.get(v).copied().unwrap_or(Presence::Unknown)
    }
}

fn derive(graph: &ValidatedAssetGraph, bundle: &Bundle, focus: &AssetInput) -> Eff {
    let mut sources: BTreeMap<&str, &AssetInput> = BTreeMap::new();
    sources.insert(&focus.id, focus);
    let mut linked = false;
    for t in graph.targets(&focus.id, "uses") {
        match t.asset_type.as_str() {
            "tool" => {
                linked = true;
                sources.insert(&t.id, t);
            }
            "mcp_server" => {
                linked = true;
                sources.insert(&t.id, t);
                for p in graph.targets(&t.id, "provides") {
                    if p.asset_type == "tool" {
                        sources.insert(&p.id, p);
                    }
                }
            }
            _ => {}
        }
    }
    let caps = |a: &AssetInput| {
        a.attributes
            .get(CAPABILITIES)
            .and_then(|v| v.value.as_array().cloned())
    };
    let present: BTreeSet<String> = sources
        .values()
        .filter_map(|a| caps(a))
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let mut missing = Vec::new();
    for a in sources.values() {
        if caps(a).is_none() {
            let (name, key) = fact_name(focus, a, CAPABILITIES);
            missing.push((name, key));
        }
    }
    let any_missing = !missing.is_empty();
    let values = bundle
        .vocabulary
        .attribute(CAPABILITIES)
        .map(|a| {
            a.values
                .keys()
                .map(|v| {
                    let p = if present.contains(v) {
                        Presence::Present
                    } else if any_missing {
                        Presence::Unknown
                    } else {
                        Presence::Absent
                    };
                    (v.clone(), p)
                })
                .collect()
        })
        .unwrap_or_default();
    Eff {
        out: DerivedSet {
            wholly_missing: caps(focus).is_none() && !linked,
            values,
            sources: sources
                .values()
                .map(|a| DerivedSource {
                    asset_id: a.id.clone(),
                    asset_type: a.asset_type.clone(),
                    has_capabilities: caps(a).is_some(),
                })
                .collect(),
        },
        missing,
    }
}

/// `<attribute>` for the focus asset, `<type>:<asset id>.<attribute>` for another (ADR 0008).
fn fact_name(focus: &AssetInput, a: &AssetInput, attr: &str) -> (String, (String, String)) {
    let name = if a.id == focus.id {
        attr.to_owned()
    } else {
        format!("{}:{}.{attr}", a.asset_type, a.id)
    };
    (name, (a.id.clone(), attr.to_owned()))
}

struct Evaluator<'a> {
    graph: &'a ValidatedAssetGraph,
    focus: &'a AssetInput,
    eff: Option<&'a Eff>,
}

fn and(rs: &[Tri]) -> Tri {
    if rs.contains(&Tri::False) {
        Tri::False
    } else if rs.contains(&Tri::Unknown) {
        Tri::Unknown
    } else {
        Tri::True
    }
}

fn or(rs: &[Tri]) -> Tri {
    if rs.contains(&Tri::True) {
        Tri::True
    } else if rs.contains(&Tri::Unknown) {
        Tri::Unknown
    } else {
        Tri::False
    }
}

fn tri(b: bool) -> Tri {
    if b { Tri::True } else { Tri::False }
}

impl Evaluator<'_> {
    fn eval(
        &self,
        c: &Condition,
        subject: &AssetInput,
        path: &str,
        ev: &mut Vec<Evidence>,
        miss: &mut Missing,
    ) -> Tri {
        let label = if subject.id == self.focus.id {
            "self".to_owned()
        } else {
            format!("{}:{}", subject.asset_type, subject.id)
        };
        let at = ev.len();
        let node = match c {
            Condition::All(_) => NodeKind::All,
            Condition::Any(_) => NodeKind::Any,
            Condition::Not(_) => NodeKind::Not,
            Condition::Attr { .. } => NodeKind::Attr,
            Condition::Linked { .. } => NodeKind::Linked,
        };
        ev.push(Evidence {
            path: path.to_owned(),
            subject: label,
            node,
            attribute: None,
            operator: None,
            expected: None,
            actual: None,
            provenance: None,
            result: Tri::Unknown,
        });
        let result = match c {
            Condition::All(xs) | Condition::Any(xs) => {
                let key = if matches!(c, Condition::All(_)) {
                    "all"
                } else {
                    "any"
                };
                let rs: Vec<Tri> = xs
                    .iter()
                    .enumerate()
                    .map(|(i, x)| self.eval(x, subject, &format!("{path}.{key}[{i}]"), ev, miss))
                    .collect();
                if key == "all" { and(&rs) } else { or(&rs) }
            }
            Condition::Not(x) => match self.eval(x, subject, &format!("{path}.not"), ev, miss) {
                Tri::True => Tri::False,
                Tri::False => Tri::True,
                Tri::Unknown => Tri::Unknown,
            },
            Condition::Linked {
                rel,
                asset_type,
                filter,
            } => {
                let targets: Vec<&AssetInput> = self
                    .graph
                    .targets(&subject.id, rel)
                    .filter(|t| &t.asset_type == asset_type)
                    .collect();
                if let Some(e) = ev.get_mut(at) {
                    e.actual = Some(Actual::LinkedCount(
                        u32::try_from(targets.len()).unwrap_or(u32::MAX),
                    ));
                }
                match filter {
                    None => tri(!targets.is_empty()),
                    Some(w) => {
                        let rs: Vec<Tri> = targets
                            .iter()
                            .map(|t| self.eval(w, t, &format!("{path}.linked.where"), ev, miss))
                            .collect();
                        or(&rs)
                    }
                }
            }
            Condition::Attr { attr, op } => {
                let (actual, provenance, r) = self.attr(attr, op, subject, miss);
                if let Some(e) = ev.get_mut(at) {
                    e.attribute = Some(attr.clone());
                    e.operator = Some(op.name().to_owned());
                    e.expected = Some(op.expected());
                    e.actual = Some(actual);
                    e.provenance = provenance;
                }
                r
            }
        };
        if let Some(e) = ev.get_mut(at) {
            e.result = result;
        }
        result
    }

    fn attr(
        &self,
        attr: &str,
        op: &Operator,
        subject: &AssetInput,
        miss: &mut Missing,
    ) -> (Actual, Option<Provenance>, Tri) {
        if attr == EFFECTIVE_CAPABILITIES {
            return self.effective(op, miss);
        }
        let Some(a) = subject.attributes.get(attr) else {
            let r = if let Operator::Known(b) = op {
                tri(!*b)
            } else {
                let (name, key) = fact_name(self.focus, subject, attr);
                miss.insert(name, key);
                Tri::Unknown
            };
            return (Actual::Missing, None, r);
        };
        let v = &a.value;
        let strs = || -> Vec<&str> {
            v.as_array()
                .map(|xs| xs.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default()
        };
        let r = match op {
            Operator::Known(b) => *b,
            Operator::Is(x) => v == x,
            Operator::In(xs) => v.as_str().is_some_and(|s| xs.iter().any(|x| x == s)),
            Operator::Contains(x) => strs().contains(&x.as_str()),
            Operator::ContainsAny(xs) => xs.iter().any(|x| strs().contains(&x.as_str())),
            Operator::ContainsAll(xs) => xs.iter().all(|x| strs().contains(&x.as_str())),
            Operator::AtLeast(n) => v.as_i64().is_some_and(|x| x >= *n),
            Operator::AtMost(n) => v.as_i64().is_some_and(|x| x <= *n),
        };
        let prov = Provenance {
            source: serde_json::to_value(a.source)
                .ok()
                .and_then(|s| s.as_str().map(str::to_owned))
                .unwrap_or_default(),
            source_ref: a.source_ref.clone(),
            set_by: a.set_by.clone(),
            set_at: a.set_at.clone(),
            sources: None,
        };
        (Actual::Value(v.clone()), Some(prov), tri(r))
    }

    /// ADR 0019 truth table.
    fn effective(&self, op: &Operator, miss: &mut Missing) -> (Actual, Option<Provenance>, Tri) {
        let Some(eff) = self.eff else {
            return (Actual::Missing, None, Tri::Unknown);
        };
        let tested: Vec<&str> = match op {
            Operator::Contains(v) => vec![v.as_str()],
            Operator::ContainsAny(v) | Operator::ContainsAll(v) => {
                v.iter().map(String::as_str).collect()
            }
            _ => Vec::new(),
        };
        let ps: Vec<Presence> = tested.iter().map(|v| eff.presence(v)).collect();
        let r = match op {
            Operator::Known(b) => tri(eff.out.wholly_missing != *b),
            Operator::ContainsAll(_) => {
                if ps.contains(&Presence::Absent) {
                    Tri::False
                } else if ps.iter().all(|p| *p == Presence::Present) {
                    Tri::True
                } else {
                    Tri::Unknown
                }
            }
            _ => {
                if ps.contains(&Presence::Present) {
                    Tri::True
                } else if ps.iter().all(|p| *p == Presence::Absent) {
                    Tri::False
                } else {
                    Tri::Unknown
                }
            }
        };
        if r == Tri::Unknown {
            for (name, key) in &eff.missing {
                miss.insert(name.clone(), key.clone());
            }
        }
        let actual = Actual::Derived(DerivedActual {
            wholly_missing: eff.out.wholly_missing,
            values: tested
                .iter()
                .map(|v| ((*v).to_owned(), eff.presence(v)))
                .collect(),
        });
        let prov = Provenance {
            source: "derived".into(),
            source_ref: None,
            set_by: None,
            set_at: None,
            sources: Some(eff.out.sources.clone()),
        };
        (actual, Some(prov), r)
    }
}

fn maturity_weight(m: Maturity) -> (u32, &'static str) {
    match m {
        Maturity::Feasible => (1, "Feasible"),
        Maturity::Demonstrated => (2, "Demonstrated"),
        Maturity::Realized => (3, "Realized"),
    }
}

/// Assess the focus asset of a validated graph. Never panics, never fails (ADR 0006).
pub fn assess(
    graph: &ValidatedAssetGraph,
    bundle: &Bundle,
    atlas: &Atlas,
    controls: &ControlStates,
) -> Assessment {
    let empty = AssetInput {
        id: graph.input.focus.clone(),
        asset_type: String::new(),
        name: String::new(),
        attributes: BTreeMap::new(),
    };
    let focus = graph.focus().unwrap_or(&empty);
    let eff = (focus.asset_type == "agent").then(|| derive(graph, bundle, focus));
    let evaluator = Evaluator {
        graph,
        focus,
        eff: eff.as_ref(),
    };

    // A7: evaluate every applicable active rule, in rule-ID order.
    let mut evaluations = Vec::new();
    let mut findings = Vec::new();
    let mut rule_missing: BTreeMap<&str, Missing> = BTreeMap::new();
    let rules: Vec<&Rule> = bundle
        .rules
        .rules()
        .iter()
        .filter(|r| r.applies_to.contains(&focus.asset_type))
        .collect();
    for r in &rules {
        let mut ev = Vec::new();
        let mut miss = Missing::new();
        let result = evaluator.eval(&r.when, focus, "when", &mut ev, &mut miss);
        let status = match result {
            Tri::True => Some(FindingStatus::Applies),
            Tri::Unknown => Some(FindingStatus::Undetermined),
            Tri::False => None,
        };
        if let Some(status) = status {
            let missing: Vec<String> = if status == FindingStatus::Undetermined {
                miss.keys().cloned().collect()
            } else {
                Vec::new()
            };
            for t in &r.techniques {
                findings.push(Finding {
                    technique_id: t.clone(),
                    rule_id: r.id.clone(),
                    status,
                    severity: r.severity,
                    rationale: r.rationale.clone(),
                    references: r.references.clone(),
                    missing_attributes: missing.clone(),
                });
            }
            if status == FindingStatus::Undetermined {
                rule_missing.insert(&r.id, miss);
            }
        }
        evaluations.push(RuleEvaluation {
            rule_id: r.id.clone(),
            title: r.title.clone(),
            result,
            evidence: ev,
        });
    }
    findings.sort_by(|a, b| (&a.technique_id, &a.rule_id).cmp(&(&b.technique_id, &b.rule_id)));

    // A9: data at stake
    let ds = focus
        .attributes
        .get(DATA_SENSITIVITY)
        .and_then(|a| a.value.as_str())
        .and_then(|s| {
            let d = match s {
                "public" => 1,
                "internal" => 2,
                "confidential" => 3,
                "restricted" => 4,
                _ => return None,
            };
            Some((s.to_owned(), d))
        });
    let d_assumed = ds.is_none();
    let (ds_name, d) = ds.unwrap_or_else(|| ("restricted".to_owned(), 4));

    // per technique
    let mut by_tech: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
    for f in &findings {
        by_tech.entry(&f.technique_id).or_default().push(f);
    }
    let mut techniques = Vec::new();
    for (tid, fs) in &by_tech {
        let status = if fs.iter().any(|f| f.status == FindingStatus::Applies) {
            FindingStatus::Applies
        } else {
            FindingStatus::Undetermined
        };
        let same: Vec<&&Finding> = fs.iter().filter(|f| f.status == status).collect();
        let severity = same
            .iter()
            .map(|f| f.severity)
            .max()
            .unwrap_or(Severity::Info);
        let rule_ids: Vec<String> = same
            .iter()
            .map(|f| f.rule_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let id = TechniqueId::from_str(tid).ok();
        let tech = id.as_ref().and_then(|i| atlas.technique(i));
        let (l, maturity) = tech.map_or((1, ""), |t| maturity_weight(t.maturity));
        let mut mitigations: Vec<MitigationRef> = id
            .as_ref()
            .map(|i| atlas.mitigations_for(i))
            .unwrap_or_default()
            .iter()
            .map(|m| MitigationRef {
                id: m.mitigation.as_str().to_owned(),
                name: atlas
                    .mitigation(&m.mitigation)
                    .map(|x| x.name.clone())
                    .unwrap_or_default(),
                description: m.description.clone(),
                control_state: controls
                    .get(m.mitigation.as_str())
                    .copied()
                    .unwrap_or(ControlState::NotRecorded),
            })
            .collect();
        mitigations.sort_by(|a, b| a.id.cmp(&b.id));
        let defence = mitigations
            .iter()
            .map(|m| m.control_state)
            .max()
            .unwrap_or(ControlState::NotRecorded);
        let f = match defence {
            ControlState::Verified => 1,
            ControlState::Implemented => 2,
            ControlState::NotRecorded => 4,
        };
        let s = severity.weight();
        let inherent = s * l * d;
        techniques.push(TechniqueResult {
            technique_id: (*tid).to_owned(),
            name: tech.map(|t| t.name.clone()).unwrap_or_default(),
            tactic_ids: tech
                .map(|t| t.tactics.iter().map(|x| x.as_str().to_owned()).collect())
                .unwrap_or_default(),
            maturity: maturity.to_owned(),
            status,
            severity,
            rule_ids,
            score: TechniqueScore {
                severity,
                s,
                maturity: maturity.to_owned(),
                l,
                data_sensitivity: ds_name.clone(),
                d,
                d_assumed,
                inherent,
                defence,
                f,
                residual: (inherent * f).div_ceil(4),
                family: tid.get(..9).unwrap_or(tid).to_owned(),
                counted: false,
            },
            mitigations,
        });
    }

    // ADR 0022: each family adds its highest residual once.
    let mut fam: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    for t in &techniques {
        let e = fam.entry(t.score.family.clone()).or_default();
        match t.status {
            FindingStatus::Applies => e.0 = e.0.max(t.score.residual),
            FindingStatus::Undetermined => e.1 = e.1.max(t.score.residual),
        }
    }
    let mut done: BTreeSet<(String, FindingStatus)> = BTreeSet::new();
    for t in &mut techniques {
        let (a, u) = fam.get(&t.score.family).copied().unwrap_or_default();
        let target = match t.status {
            FindingStatus::Applies => a,
            FindingStatus::Undetermined if u > a => u,
            FindingStatus::Undetermined => continue,
        };
        if t.score.residual == target && done.insert((t.score.family.clone(), t.status)) {
            t.score.counted = true;
        }
    }
    let total = fam.values().map(|(a, _)| a).sum();
    let potential = fam.values().map(|(a, u)| u.saturating_sub(*a)).sum();
    let worst = |st: FindingStatus| {
        techniques
            .iter()
            .filter(|t| t.status == st)
            .map(|t| t.score.residual)
            .max()
            .unwrap_or(0)
    };
    let score = AssetScore {
        total,
        potential,
        rating: Rating::of(worst(FindingStatus::Applies)),
        potential_rating: Rating::of(worst(FindingStatus::Undetermined)),
        assumptions: if d_assumed {
            vec![Assumption {
                attribute: DATA_SENSITIVITY.into(),
                assumed: "restricted".into(),
                reason: "data_sensitivity not answered, assumed restricted".into(),
            }]
        } else {
            Vec::new()
        },
    };

    // Questions: one per distinct missing fact across undetermined findings.
    #[allow(clippy::type_complexity)]
    let mut qs: BTreeMap<(bool, String, String), (BTreeSet<String>, BTreeSet<String>)> =
        BTreeMap::new();
    for f in findings
        .iter()
        .filter(|f| f.status == FindingStatus::Undetermined)
    {
        if let Some(m) = rule_missing.get(f.rule_id.as_str()) {
            for (asset, attr) in m.values() {
                let e = qs
                    .entry((asset != &focus.id, asset.clone(), attr.clone()))
                    .or_default();
                e.0.insert(f.technique_id.clone());
                e.1.insert(f.rule_id.clone());
            }
        }
    }
    if d_assumed {
        qs.entry((false, focus.id.clone(), DATA_SENSITIVITY.into()))
            .or_default();
    }
    let questions = qs
        .into_iter()
        .map(|((_, asset, attr), (techniques, rules))| {
            let a = graph.asset(&asset).unwrap_or(focus);
            let v = bundle.vocabulary.attribute(&attr);
            Question {
                subject: QuestionSubject {
                    asset_id: a.id.clone(),
                    asset_type: a.asset_type.clone(),
                    name: a.name.clone(),
                },
                used_by_score: d_assumed && asset == focus.id && attr == DATA_SENSITIVITY,
                label: v.map(|v| v.label.clone()).unwrap_or_default(),
                question: v.and_then(|v| v.question.clone()).unwrap_or_default(),
                attribute: attr,
                techniques: techniques.into_iter().collect(),
                rules: rules.into_iter().collect(),
            }
        })
        .collect();

    Assessment {
        output_format: 1,
        engine_version: crate::ENGINE_VERSION,
        scoring_version: crate::SCORING_VERSION,
        rule_set: crate::output::RuleSetRef {
            id: bundle.rules.id().to_owned(),
            version: bundle.rules.version().to_owned(),
            bundle_sha256: bundle.fingerprint_hex.clone(),
            signed: bundle.signoff.is_some(),
        },
        atlas_release: atlas.release().to_owned(),
        vocabulary_version: bundle.vocabulary.version(),
        asset: AssetRef {
            id: focus.id.clone(),
            asset_type: focus.asset_type.clone(),
            name: focus.name.clone(),
        },
        effective_capabilities: eff.map(|e| e.out),
        evaluations,
        findings,
        techniques,
        questions,
        score,
    }
}
