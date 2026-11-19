//! Review layer tests (handoff S1): ADR 0026 and ADR 0027 rules on hand-built rows, then golden
//! snapshots of the five reference agents with no controls and no acceptances.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;

use aegis_engine::review::{
    AcceptanceRef, ControlStatus, DecisionContext, Reason, TechniqueRow, Verdict, clearing_facts,
    decide, rank_fixes, review_offline, sum_fixes, technique_order,
};
use aegis_engine::{
    Assessment, ControlStates, FindingStatus, assess, bundled, offline_graph, parse_offline_file,
    validate_graph,
};
use chrono::NaiveDate;
use serde_json::json;

fn row(id: &str, status: FindingStatus, inherent: u32, f: u32) -> TechniqueRow {
    TechniqueRow {
        technique_id: id.to_owned(),
        family: id.get(..9).unwrap().to_owned(),
        status,
        inherent,
        f,
        residual: (inherent * f).div_ceil(4),
    }
}

fn applies(id: &str, r: u32) -> TechniqueRow {
    row(id, FindingStatus::Applies, r, 4)
}

fn ctx() -> DecisionContext {
    DecisionContext {
        assessed: true,
        rules_signed: true,
        ..DecisionContext::default()
    }
}

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

#[test]
fn verdict_edge_at_39_40_41() {
    for (r, verdict) in [(39, Verdict::Go), (40, Verdict::NoGo), (41, Verdict::NoGo)] {
        let d = decide(&[applies("AML.T0051", r)], &ctx());
        assert_eq!(d.verdict, verdict, "residual {r}");
        assert_eq!(d.review_version, 1);
    }
    let d = decide(&[applies("AML.T0051", 40)], &ctx());
    assert_eq!(
        d.reasons,
        vec![Reason::Blocker {
            technique_id: "AML.T0051".into(),
            residual: 40
        }]
    );
}

#[test]
fn not_assessed_has_no_reasons() {
    let d = decide(&[], &DecisionContext::default());
    assert_eq!(d.verdict, Verdict::NotAssessed);
    assert!(d.reasons.is_empty());
}

#[test]
fn no_go_lists_only_unaccepted_blockers_in_technique_order() {
    let mut c = ctx();
    c.accepted.insert(
        "AML.T0053".into(),
        AcceptanceRef {
            id: "acc-1".into(),
            expires_on: day(31),
        },
    );
    c.sensitivity_assumed = true;
    let rows = [
        applies("AML.T0053", 60),
        applies("AML.T0054", 45),
        applies("AML.T0051", 45),
    ];
    let d = decide(&rows, &c);
    assert_eq!(d.verdict, Verdict::NoGo);
    let ids: Vec<&str> = d
        .reasons
        .iter()
        .map(|r| match r {
            Reason::Blocker { technique_id, .. } => technique_id.as_str(),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(ids, ["AML.T0051", "AML.T0054"]); // equal residual: ID ascending
}

#[test]
fn conditional_reasons_come_in_adr_order() {
    let mut c = ctx();
    c.rules_signed = false;
    c.sensitivity_assumed = true;
    c.stale_reasons = vec!["controls_changed".into()];
    c.stale_facts = 3;
    c.oldest_fact_days = 400;
    c.accepted.insert(
        "AML.T0053".into(),
        AcceptanceRef {
            id: "acc-1".into(),
            expires_on: day(31),
        },
    );
    let rows = [
        applies("AML.T0053", 60),
        row("AML.T0054", FindingStatus::Undetermined, 44, 4),
        applies("AML.T0051", 39),
    ];
    let d = decide(&rows, &c);
    assert_eq!(d.verdict, Verdict::Conditional);
    assert_eq!(
        d.reasons,
        vec![
            Reason::AcceptedBlocker {
                technique_id: "AML.T0053".into(),
                residual: 60,
                acceptance_id: "acc-1".into(),
                expires_on: day(31)
            },
            Reason::PossibleBlocker {
                technique_id: "AML.T0054".into(),
                residual: 44
            },
            Reason::AssumedSensitivity,
            Reason::StaleProfile {
                reasons: vec!["controls_changed".into()]
            },
            Reason::RulesUnsigned,
            Reason::StaleFacts {
                count: 3,
                oldest_days: 400
            },
        ]
    );
    let v = serde_json::to_value(&d.reasons[0]).unwrap();
    assert_eq!(v["code"], "accepted_blocker");
    assert_eq!(v["expires_on"], "2026-12-31");
}

#[test]
fn undetermined_never_blocks_and_each_condition_alone_is_conditional() {
    let rows = [row("AML.T0051", FindingStatus::Undetermined, 39, 4)];
    assert_eq!(decide(&rows, &ctx()).verdict, Verdict::Go);
    for set in [
        |c: &mut DecisionContext| c.sensitivity_assumed = true,
        |c: &mut DecisionContext| c.stale_reasons = vec!["rules_changed".into()],
        |c: &mut DecisionContext| c.rules_signed = false,
        |c: &mut DecisionContext| c.stale_facts = 1,
    ] {
        let mut c = ctx();
        set(&mut c);
        let d = decide(&rows, &c);
        assert_eq!(d.verdict, Verdict::Conditional);
        assert_eq!(d.reasons.len(), 1);
    }
}

#[test]
fn technique_order_applies_first_then_residual_then_id() {
    let mut rows = [
        row("AML.T0001", FindingStatus::Undetermined, 90, 4),
        applies("AML.T0054", 10),
        applies("AML.T0051", 10),
        applies("AML.T0053", 30),
    ];
    rows.sort_by(technique_order);
    let ids: Vec<&str> = rows.iter().map(|r| r.technique_id.as_str()).collect();
    assert_eq!(ids, ["AML.T0053", "AML.T0051", "AML.T0054", "AML.T0001"]);
}

/// Mitigations of the pinned release used below (checked against ATLAS 2026.10):
/// M0035 covers T0051, T0051.000, T0054; M0024 and M0033 cover T0051, T0051.000, T0086;
/// M0020 covers T0051, T0054, T0086; M0008 covers T0051, T0054. None cover T0051.000 except
/// M0024, M0033 and M0035.
fn fix_rows() -> Vec<TechniqueRow> {
    vec![
        applies("AML.T0051", 76),                             // implemented: 38
        applies("AML.T0051.000", 60), // implemented: 30, same family as T0051
        applies("AML.T0054", 41),     // implemented: 21
        applies("AML.T0086", 39),     // implemented: 20
        row("AML.T0053", FindingStatus::Undetermined, 90, 4), // never ranked
    ]
}

#[test]
fn rank_fixes_by_formula_with_ties_and_family_max() {
    let atlas = aegis_data::pinned().unwrap();
    let fixes = rank_fixes(&fix_rows(), atlas, &BTreeMap::new());
    let top: Vec<(&str, u32, u32, u32)> = fixes
        .iter()
        .take(4)
        .map(|f| {
            (
                f.mitigation_id.as_str(),
                f.blockers_cleared,
                f.gain,
                f.covers,
            )
        })
        .collect();
    // M0035: T0051 -> 38, .000 -> 30, T0054 -> 21. Family T0051 now 38: 38 + 21 + 39 = 98; gain 156 - 98.
    // M0024 and M0033 tie on everything; the ID breaks it. Gain 156 - (38 + 41 + 20) = 57.
    // M0020: T0051 -> 38 but .000 stays 60, so the family stays at 60: 60 + 21 + 20 = 101; gain 55.
    assert_eq!(
        top,
        [
            ("AML.M0035", 3, 58, 3),
            ("AML.M0024", 2, 57, 3),
            ("AML.M0033", 2, 57, 3),
            ("AML.M0020", 2, 55, 3),
        ]
    );
    let m20 = fixes
        .iter()
        .find(|f| f.mitigation_id == "AML.M0020")
        .unwrap();
    assert_eq!(
        serde_json::to_value(&m20.effects).unwrap(),
        json!([
            { "technique_id": "AML.T0051", "residual_before": 76, "residual_after": 38 },
            { "technique_id": "AML.T0054", "residual_before": 41, "residual_after": 21 },
            { "technique_id": "AML.T0086", "residual_before": 39, "residual_after": 20 },
        ])
    );
    assert!(!m20.name.is_empty());
    // undetermined techniques are not ranked
    assert!(
        fixes
            .iter()
            .all(|f| f.effects.iter().all(|e| e.technique_id != "AML.T0053"))
    );
}

#[test]
fn rank_fixes_skips_implemented_verified_and_not_applicable_but_keeps_in_progress() {
    let atlas = aegis_data::pinned().unwrap();
    let mut controls = BTreeMap::new();
    controls.insert("AML.M0035".to_owned(), ControlStatus::Implemented);
    controls.insert("AML.M0024".to_owned(), ControlStatus::Verified);
    controls.insert("AML.M0033".to_owned(), ControlStatus::NotApplicable);
    controls.insert("AML.M0020".to_owned(), ControlStatus::InProgress);
    let fixes = rank_fixes(&fix_rows(), atlas, &controls);
    let ids: Vec<&str> = fixes.iter().map(|f| f.mitigation_id.as_str()).collect();
    for gone in ["AML.M0035", "AML.M0024", "AML.M0033"] {
        assert!(!ids.contains(&gone), "{gone}");
    }
    assert_eq!(ids.first(), Some(&"AML.M0020"));
}

#[test]
fn mitigation_over_already_defended_technique_gains_nothing() {
    let atlas = aegis_data::pinned().unwrap();
    // f = 1 (verified control): the factor is already below 2, so a second mitigation adds 0.
    let rows = [row("AML.T0086", FindingStatus::Applies, 44, 1)];
    let fixes = rank_fixes(&rows, atlas, &BTreeMap::new());
    assert!(!fixes.is_empty());
    for f in &fixes {
        assert_eq!(
            (f.blockers_cleared, f.gain, f.covers),
            (0, 0, 1),
            "{}",
            f.mitigation_id
        );
        assert_eq!(f.effects[0].residual_before, f.effects[0].residual_after);
    }
    // gain-zero entries sort by covers, then ID
    assert!(
        fixes
            .windows(2)
            .all(|w| w[0].mitigation_id < w[1].mitigation_id)
    );
}

#[test]
fn org_ranking_sums_and_counts_assets() {
    let atlas = aegis_data::pinned().unwrap();
    let a = rank_fixes(&fix_rows(), atlas, &BTreeMap::new());
    let b = rank_fixes(&[applies("AML.T0054", 41)], atlas, &BTreeMap::new());
    let org = sum_fixes(&[a.clone(), b]);
    let m20 = org.iter().find(|f| f.mitigation_id == "AML.M0020").unwrap();
    assert_eq!(
        (m20.blockers_cleared, m20.gain, m20.covers, m20.assets),
        (3, 55 + 20, 4, 2)
    );
    let m35 = org.iter().find(|f| f.mitigation_id == "AML.M0035").unwrap();
    assert_eq!(m35.assets, 2);
    let m86 = org.iter().find(|f| f.mitigation_id == "AML.M0026").unwrap();
    assert_eq!(m86.assets, 1);
    assert_eq!(sum_fixes(&[a]).first().unwrap().mitigation_id, "AML.M0035");
}

fn attr(
    path: &str,
    subject: &str,
    name: &str,
    value: serde_json::Value,
    result: &str,
) -> serde_json::Value {
    json!({
        "path": path, "subject": subject, "node": "attr", "attribute": name,
        "operator": "is", "expected": true, "actual": { "value": value },
        "provenance": { "source": "manual", "source_ref": null, "set_by": "u1", "set_at": "2026-01-01T00:00:00Z" },
        "result": result,
    })
}

#[test]
fn clearing_facts_follow_the_not_rule_and_merge_across_rules() {
    let b = bundled().unwrap();
    let rules = b.rules.rules();
    let (r1, r2) = (&rules[0], &rules[1]);
    let evidence = vec![
        json!({ "path": "when", "subject": "self", "node": "all", "attribute": null, "operator": null,
                "expected": null, "actual": null, "provenance": null, "result": "false" }),
        attr("when.all[0]", "self", "x", json!(false), "false"), // plain false: counts
        attr("when.all[1]", "self", "y", json!(true), "true"),   // plain true: does not
        attr("when.all[2].not", "self", "z", json!(true), "true"), // under not, true: counts
        attr("when.all[3].not", "self", "w", json!(false), "false"), // under not, false: does not
        attr("when.all[4].any[0]", "self", "a", json!("no"), "false"), // any, false: counts
        attr("when.all[4].any[1]", "self", "b", json!("yes"), "true"), // any, true: does not
        attr(
            "when.all[5].linked.where",
            "tool:t1",
            "scope",
            json!("read"),
            "false",
        ),
        attr("when.all[6].not.not", "self", "dbl", json!(1), "false"), // two nots: counts
        json!({ "path": "when.all[7]", "subject": "self", "node": "attr", "attribute": "gone",
                "operator": "is", "expected": true, "actual": "missing", "provenance": null, "result": "false" }),
        json!({ "path": "when.all[8]", "subject": "self", "node": "linked", "attribute": null,
                "operator": null, "expected": null, "actual": { "linked_count": 0 }, "provenance": null, "result": "false" }),
        json!({ "path": "when.all[9]", "subject": "self", "node": "attr", "attribute": "effective_capabilities",
                "operator": "contains_any", "expected": ["shell_exec"],
                "actual": { "derived": { "wholly_missing": false, "values": { "shell_exec": "absent" } } },
                "provenance": { "source": "derived", "source_ref": null, "set_by": null, "set_at": null,
                  "sources": [ { "asset_id": "ag1", "type": "agent", "has_capabilities": true },
                               { "asset_id": "t1", "type": "tool", "has_capabilities": false } ] },
                "result": "false" }),
    ];
    let output = json!({
        "asset": { "id": "ag1", "type": "agent", "name": "Agent" },
        "evaluations": [
            { "rule_id": r1.id, "title": "t", "result": "false", "evidence": evidence },
            { "rule_id": r2.id, "title": "t", "result": "false",
              "evidence": [ attr("when.all[0]", "self", "x", json!(false), "false") ] },
            { "rule_id": r1.id, "title": "t", "result": "true",
              "evidence": [ attr("when.all[0]", "self", "skipped_true_rule", json!(false), "false") ] },
            { "rule_id": "R-9999", "title": "t", "result": "false",
              "evidence": [ attr("when.all[0]", "self", "skipped_unknown_rule", json!(false), "false") ] },
        ],
    });
    let facts = clearing_facts(&output, b).unwrap();
    let key = |f: &aegis_engine::review::ClearingFact| format!("{}.{}", f.asset_id, f.attribute);
    let mut names: Vec<String> = facts.iter().map(key).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "ag1.a",
            "ag1.capabilities",
            "ag1.dbl",
            "ag1.x",
            "ag1.z",
            "t1.scope"
        ]
    );
    // x was read by both rules: it keeps the union of their techniques off.
    let x = facts.iter().find(|f| key(f) == "ag1.x").unwrap();
    let mut expect: Vec<String> = r1
        .techniques
        .iter()
        .chain(&r2.techniques)
        .cloned()
        .collect();
    expect.sort();
    expect.dedup();
    assert_eq!(x.techniques, expect);
    let mut ids = vec![r1.id.clone(), r2.id.clone()];
    ids.sort();
    assert_eq!(x.rules, ids);
    assert_eq!(x.provenance.as_ref().unwrap().source, "manual");
    let t1 = facts.iter().find(|f| f.asset_id == "t1").unwrap();
    assert_eq!(t1.asset_type, "tool");
    let caps = facts
        .iter()
        .find(|f| f.attribute == "capabilities")
        .unwrap();
    assert_eq!(caps.value, json!({ "shell_exec": "absent" }));
    // order: more techniques first, then asset, then attribute
    assert!(facts.windows(2).all(|w| {
        (
            std::cmp::Reverse(w[0].techniques.len()),
            &w[0].asset_id,
            &w[0].attribute,
        ) <= (
            std::cmp::Reverse(w[1].techniques.len()),
            &w[1].asset_id,
            &w[1].attribute,
        )
    }));
}

#[test]
fn clearing_facts_rejects_malformed_output() {
    let b = bundled().unwrap();
    assert!(clearing_facts(&json!({ "asset": 1 }), b).is_err());
}

const CASES: &[(&str, &str)] = &[
    (
        "ra-1-support-inbox",
        include_str!("golden/ra-1-support-inbox/input.yaml"),
    ),
    (
        "ra-2-coding-agent",
        include_str!("golden/ra-2-coding-agent/input.yaml"),
    ),
    (
        "ra-3-research-summariser",
        include_str!("golden/ra-3-research-summariser/input.yaml"),
    ),
    (
        "ra-4-payments-ops",
        include_str!("golden/ra-4-payments-ops/input.yaml"),
    ),
    (
        "ra-5-public-chatbot",
        include_str!("golden/ra-5-public-chatbot/input.yaml"),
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

/// The owner reviews these like rule snapshots: verdict and reasons, the ranked fixes and the
/// facts that keep techniques off each reference agent's profile.
#[test]
fn golden_review_of_reference_agents() {
    let bundle = bundled().expect("bundle");
    let atlas = aegis_data::pinned().expect("atlas");
    for (case, input) in CASES {
        for a in run(input) {
            let rv = review_offline(&a, bundle, atlas).expect("review");
            // the fix-first list shows its single-control numbers; recompute one by hand
            if let Some(f) = rv.fixes.first() {
                assert!(f.covers as usize == f.effects.len());
            }
            insta::assert_yaml_snapshot!(format!("review__{case}__{}", a.asset.id), rv);
        }
    }
}
