//! Golden tests (A13): the five reference agents (Part D5), every asset, one insta snapshot each,
//! cross-checked against the Curator's reference results in `rules/reference-agents/*/expected.yaml`.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use aegis_engine::{
    Assessment, ControlStates, assess, bundled, offline_graph, parse_offline_file, validate_graph,
};
use serde_json::{Value, json};

const CASES: &[(&str, &str, &str)] = &[
    (
        "ra-1-support-inbox",
        include_str!("golden/ra-1-support-inbox/input.yaml"),
        include_str!("../../../rules/reference-agents/ra-1-support-inbox/expected.yaml"),
    ),
    (
        "ra-2-coding-agent",
        include_str!("golden/ra-2-coding-agent/input.yaml"),
        include_str!("../../../rules/reference-agents/ra-2-coding-agent/expected.yaml"),
    ),
    (
        "ra-3-research-summariser",
        include_str!("golden/ra-3-research-summariser/input.yaml"),
        include_str!("../../../rules/reference-agents/ra-3-research-summariser/expected.yaml"),
    ),
    (
        "ra-4-payments-ops",
        include_str!("golden/ra-4-payments-ops/input.yaml"),
        include_str!("../../../rules/reference-agents/ra-4-payments-ops/expected.yaml"),
    ),
    (
        "ra-5-public-chatbot",
        include_str!("golden/ra-5-public-chatbot/input.yaml"),
        include_str!("../../../rules/reference-agents/ra-5-public-chatbot/expected.yaml"),
    ),
];

fn run(input: &str) -> Vec<Assessment> {
    let bundle = bundled().expect("bundle");
    let atlas = aegis_data::pinned().expect("atlas");
    let file = parse_offline_file(input.as_bytes()).expect("parse");
    let mut ids: Vec<&str> = file.assets.iter().map(|a| a.id.as_str()).collect();
    ids.sort();
    ids.iter()
        .map(|id| {
            let g = offline_graph(&file, id).expect("graph");
            let g = validate_graph(g, &bundle.vocabulary).expect("valid");
            assess(&g, bundle, atlas, &ControlStates::new())
        })
        .collect()
}

/// The fields the reference script computes, in its shape.
fn summary(a: &Assessment) -> Value {
    let ds = a
        .techniques
        .first()
        .map(|t| (t.score.data_sensitivity.clone(), t.score.d_assumed));
    let mut qs: Vec<String> = a
        .questions
        .iter()
        .map(|q| {
            if q.subject.asset_id == a.asset.id {
                q.attribute.clone()
            } else {
                format!(
                    "{}:{}.{}",
                    q.subject.asset_type, q.subject.asset_id, q.attribute
                )
            }
        })
        .collect();
    qs.sort();
    json!({
        "asset": a.asset.id,
        "type": a.asset.asset_type,
        "data_sensitivity_assumed": ds.map(|d| d.1),
        "score": a.score.total,
        "rating": a.score.rating.as_str(),
        "potential": a.score.potential,
        "potential_rating": a.score.potential_rating.as_str(),
        "techniques": a.techniques.iter().map(|t| json!({
            "technique": t.technique_id,
            "status": t.status,
            "severity": t.severity,
            "rules": t.rule_ids,
            "score": t.score.residual,
        })).collect::<Vec<_>>(),
        "questions": qs,
        "effective_capabilities": a.effective_capabilities.as_ref().map(|e| {
            if e.wholly_missing { json!("missing") } else { json!(e.values) }
        }),
    })
}

fn expected(yaml: &str) -> Vec<Value> {
    let v: Vec<Value> = serde_saphyr::from_str(yaml).expect("expected.yaml");
    v.into_iter()
        .map(|mut x| {
            let ds = x["data_sensitivity"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            if let Some(o) = x.as_object_mut() {
                o.remove("data_sensitivity");
                // only meaningful when the asset has techniques
                o.insert("data_sensitivity_assumed".into(), Value::Null);
                let mut qs: Vec<String> = o["questions"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|s| s.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                qs.sort();
                o.insert("questions".into(), json!(qs));
                o.insert("_ds".into(), json!(ds));
            }
            x
        })
        .collect()
}

#[test]
fn golden_cases_match_reference_results() {
    for (case, input, exp) in CASES {
        let got = run(input);
        let exp = expected(exp);
        assert_eq!(got.len(), exp.len(), "{case}");
        for (a, mut e) in got.iter().zip(exp) {
            let mut s = summary(a);
            let ds = e
                .as_object_mut()
                .and_then(|o| o.remove("_ds"))
                .unwrap_or_default();
            let assumed = s["data_sensitivity_assumed"].clone();
            if let Some(b) = assumed.as_bool() {
                assert_eq!(
                    b,
                    ds.as_str().is_some_and(|d| d.starts_with("not answered")),
                    "{case}"
                );
            }
            s["data_sensitivity_assumed"] = Value::Null;
            assert_eq!(s, e, "{case} {}", a.asset.id);
        }
    }
}

#[test]
fn golden_snapshots() {
    for (case, input, _) in CASES {
        for a in run(input) {
            insta::assert_yaml_snapshot!(format!("{case}__{}", a.asset.id), a);
        }
    }
}
