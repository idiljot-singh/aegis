//! Evaluation semantics (A6, A7, A9) against the fixture rules in `tests/fixtures/semantics.yaml`.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use aegis_engine::{
    Assessment, Bundle, ControlState, ControlStates, FindingStatus, Rating, Tri, assess,
    bundled_files, offline_graph, parse_offline_file, validate_bundle, validate_graph,
};

const RULES: &str = include_str!("fixtures/semantics.yaml");
const USED: &[&str] = &[
    "AML.T0010",
    "AML.T0050",
    "AML.T0051",
    "AML.T0051.000",
    "AML.T0051.001",
    "AML.T0053",
];

fn fixture_bundle() -> Bundle {
    let atlas = aegis_data::pinned().expect("atlas");
    let idc = aegis_data::pinned_id_changes().expect("idc");
    let mut coverage = String::from("atlas_release: \"2026.10\"\nnot_decidable:\n");
    for t in atlas.techniques() {
        if !USED.contains(&t.id.as_str()) {
            coverage.push_str(&format!(
                "  {}: \"not used by the fixture rules\"\n",
                t.id.as_str()
            ));
        }
    }
    let mut fs: Vec<(String, Vec<u8>)> = bundled_files()
        .into_iter()
        .filter(|(p, _)| !p.starts_with("rules/mapping/") && p != "rules/coverage.yaml")
        .collect();
    fs.push(("rules/coverage.yaml".into(), coverage.into_bytes()));
    fs.push((
        "rules/mapping/fixture.yaml".into(),
        RULES.as_bytes().to_vec(),
    ));
    validate_bundle(&fs, atlas, idc).unwrap_or_else(|e| panic!("{e}"))
}

const BASE: &str = r#"
format: 1
assets:
  - id: a1
    type: agent
    name: Agent
    attributes:
      autonomy: autonomous
      credential_access: scoped
      input_channels: [web_content, email]
      data_sensitivity: confidential
      capabilities: [file_read]
  - { id: t1, type: tool, name: Shell, attributes: { capabilities: [shell_exec] } }
  - { id: m1, type: mcp_server, name: Server }
  - { id: t2, type: tool, name: Mail, attributes: { capabilities: [send_message] } }
  - { id: mod1, type: model, name: Model }
links:
  - { from: a1, rel: uses, to: t1 }
  - { from: a1, rel: uses, to: m1 }
  - { from: m1, rel: provides, to: t2 }
  - { from: a1, rel: uses, to: mod1 }
"#;

fn run(yaml: &str, focus: &str) -> Assessment {
    run_with(yaml, focus, &ControlStates::new())
}

fn run_with(yaml: &str, focus: &str, controls: &ControlStates) -> Assessment {
    let b = fixture_bundle();
    let f = parse_offline_file(yaml.as_bytes()).expect("parse");
    let g = validate_graph(offline_graph(&f, focus).expect("graph"), &b.vocabulary).expect("valid");
    assess(&g, &b, aegis_data::pinned().expect("atlas"), controls)
}

fn result(a: &Assessment, rule: &str) -> Tri {
    a.evaluations
        .iter()
        .find(|e| e.rule_id == rule)
        .map(|e| e.result)
        .unwrap_or_else(|| panic!("{rule} not evaluated"))
}

fn missing(a: &Assessment, rule: &str) -> Vec<String> {
    a.findings
        .iter()
        .find(|f| f.rule_id == rule)
        .map(|f| f.missing_attributes.clone())
        .unwrap_or_default()
}

#[test]
fn truth_tables() {
    let a = run(BASE, "a1");
    let want = [
        ("R-0001", Tri::Unknown),
        ("R-0002", Tri::False),
        ("R-0003", Tri::True),
        ("R-0004", Tri::Unknown),
        ("R-0005", Tri::Unknown),
        ("R-0006", Tri::True),
        ("R-0007", Tri::Unknown),
        ("R-0008", Tri::False),
        ("R-0009", Tri::True),
        ("R-0010", Tri::Unknown),
        ("R-0011", Tri::True),
        ("R-0012", Tri::True),
        ("R-0013", Tri::True),
    ];
    for (r, t) in want {
        assert_eq!(result(&a, r), t, "{r}");
    }
    assert!(!a.evaluations.iter().any(|e| e.rule_id == "R-0014"));
    assert_eq!(missing(&a, "R-0001"), ["has_persistent_memory"]);
    assert_eq!(missing(&a, "R-0007"), ["model:mod1.weights_source"]);
    assert_eq!(missing(&a, "R-0010"), ["mcp_server:m1.capabilities"]);
    assert!(missing(&a, "R-0003").is_empty());
}

#[test]
fn evidence_order_and_linked_count() {
    let a = run(BASE, "a1");
    let e = &a
        .evaluations
        .iter()
        .find(|e| e.rule_id == "R-0007")
        .expect("R-0007")
        .evidence;
    let paths: Vec<(&str, &str)> = e
        .iter()
        .map(|x| (x.path.as_str(), x.subject.as_str()))
        .collect();
    assert_eq!(
        paths,
        [("when", "self"), ("when.linked.where", "model:mod1")]
    );
    let first = serde_json::to_value(&e[0].actual).expect("json");
    assert_eq!(first, serde_json::json!({ "linked_count": 1 }));
    let second = serde_json::to_value(&e[1].actual).expect("json");
    assert_eq!(second, serde_json::json!("missing"));
}

#[test]
fn effective_capabilities_sources() {
    let a = run(BASE, "a1");
    let eff = a.effective_capabilities.expect("agent");
    let ids: Vec<&str> = eff.sources.iter().map(|s| s.asset_id.as_str()).collect();
    assert_eq!(ids, ["a1", "m1", "t1", "t2"]);
    // the MCP server has no capabilities answer, so undeclared values are unknown
    let all_known = run(
        &BASE.replace(
            "name: Server }",
            "name: Server, attributes: { capabilities: [] } }",
        ),
        "a1",
    );
    assert_eq!(result(&all_known, "R-0010"), Tri::False);
}

#[test]
fn effective_capabilities_wholly_missing_and_tool_missing() {
    let lone = "format: 1\nassets:\n  - { id: a2, type: agent, name: Lone }\n";
    let a = run(lone, "a2");
    assert!(
        a.effective_capabilities
            .as_ref()
            .expect("agent")
            .wholly_missing
    );
    assert_eq!(result(&a, "R-0012"), Tri::False);
    assert_eq!(result(&a, "R-0009"), Tri::Unknown);
    assert_eq!(missing(&a, "R-0009"), ["capabilities"]);

    let tool = "format: 1\nassets:\n  - { id: a3, type: agent, name: A, attributes: { capabilities: [] } }\n  - { id: t9, type: tool, name: T }\nlinks:\n  - { from: a3, rel: uses, to: t9 }\n";
    let a = run(tool, "a3");
    assert!(
        !a.effective_capabilities
            .as_ref()
            .expect("agent")
            .wholly_missing
    );
    assert_eq!(result(&a, "R-0012"), Tri::True);
    assert_eq!(result(&a, "R-0009"), Tri::Unknown);
    assert_eq!(missing(&a, "R-0009"), ["tool:t9.capabilities"]);
}

#[test]
fn technique_combination_and_scoring() {
    let a = run(BASE, "a1");
    let t = |id: &str| {
        a.techniques
            .iter()
            .find(|t| t.technique_id == id)
            .expect(id)
    };
    // AML.T0050: applies through R-0003 (medium) and info rules; R-0004 (critical) is only undetermined
    let t50 = t("AML.T0050");
    assert_eq!(t50.status, FindingStatus::Applies);
    assert_eq!(t50.severity.as_str(), "medium");
    assert_eq!(t50.rule_ids, ["R-0003", "R-0009", "R-0011", "R-0012"]);
    assert_eq!(
        (t50.score.s, t50.score.l, t50.score.d, t50.score.residual),
        (3, 3, 3, 27)
    );
    assert_eq!(t("AML.T0053").status, FindingStatus::Undetermined);
    assert_eq!(t("AML.T0053").score.residual, 24); // 4 x 2 x 3
    // family AML.T0051: .000 and .001 apply at 36, the parent is undetermined at 18
    assert!(t("AML.T0051.000").score.counted);
    assert!(!t("AML.T0051.001").score.counted);
    assert!(!t("AML.T0051").score.counted);
    assert_eq!(a.score.total, 27 + 36);
    assert_eq!(a.score.potential, 24 + 27);
    assert_eq!(a.score.rating, Rating::High);
    assert_eq!(a.score.potential_rating, Rating::High);
    assert!(a.score.assumptions.is_empty());
}

#[test]
fn questions_list() {
    let a = run(BASE, "a1");
    let qs: Vec<(&str, &str)> = a
        .questions
        .iter()
        .map(|q| (q.subject.asset_id.as_str(), q.attribute.as_str()))
        .collect();
    assert_eq!(
        qs,
        [
            ("a1", "has_persistent_memory"),
            ("m1", "capabilities"),
            ("mod1", "weights_source")
        ]
    );
    let q = &a.questions[0];
    assert_eq!(q.rules, ["R-0001", "R-0004", "R-0005"]);
    assert_eq!(q.techniques, ["AML.T0050", "AML.T0051", "AML.T0053"]);
    assert!(!q.used_by_score);
}

#[test]
fn unanswered_sensitivity_is_assumed_restricted() {
    let a = run(
        &BASE.replace("      data_sensitivity: confidential\n", ""),
        "a1",
    );
    assert_eq!(a.score.total, 36 + 48); // D = 4
    assert_eq!(a.score.rating, Rating::Critical);
    assert_eq!(a.score.assumptions.len(), 1);
    let q = &a.questions[0];
    assert_eq!(
        (q.attribute.as_str(), q.used_by_score),
        ("data_sensitivity", true)
    );
}

#[test]
fn controls_lower_the_residual() {
    let atlas = aegis_data::pinned().expect("atlas");
    let id = "AML.T0051.000".parse().expect("id");
    let m = atlas
        .mitigations_for(&id)
        .first()
        .expect("mitigation")
        .mitigation
        .as_str()
        .to_owned();
    let controls: ControlStates = [(m, ControlState::Verified)].into_iter().collect();
    let a = run_with(BASE, "a1", &controls);
    let t = a
        .techniques
        .iter()
        .find(|t| t.technique_id == "AML.T0051.000")
        .expect("t");
    assert_eq!((t.score.f, t.score.residual), (1, 9)); // ceil(36 x 1 / 4)
}

#[test]
fn rules_for_other_types_are_not_evaluated() {
    let a = run(BASE, "mod1");
    assert!(a.evaluations.is_empty());
    assert!(a.effective_capabilities.is_none());
    assert_eq!(a.score.rating, Rating::None);
}
