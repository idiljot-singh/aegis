//! Validation tests (A13): the shipped bundle, and one failing fixture per check.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use aegis_engine::{RuleErrorCode, bundled, bundled_files, validate_bundle};

const FINGERPRINT: &str = "cf0b5f70433df4d2239945470f4e222d0aec3516d3b756deafc4c5a72be0b628";

#[test]
fn shipped_bundle_validates() {
    let b = match bundled() {
        Ok(b) => b,
        Err(e) => panic!("{e}"),
    };
    assert_eq!(b.rules.id(), "aegis-core");
    assert_eq!(b.rules.rules().len(), 97);
    assert_eq!(b.fingerprint_hex, FINGERPRINT);
}

fn files() -> Vec<(String, Vec<u8>)> {
    bundled_files()
}

fn replace(path: &str, from: &str, to: &str) -> Vec<(String, Vec<u8>)> {
    let mut fs = files();
    let f = fs.iter_mut().find(|(p, _)| p == path).expect("file");
    let s = String::from_utf8(f.1.clone())
        .expect("utf8")
        .replace("\r\n", "\n");
    assert!(s.contains(from), "fixture text not found: {from}");
    f.1 = s.replacen(from, to, 1).into_bytes();
    fs
}

fn codes(fs: &[(String, Vec<u8>)]) -> Vec<(RuleErrorCode, String)> {
    let atlas = aegis_data::pinned().expect("atlas");
    let idc = aegis_data::pinned_id_changes().expect("idc");
    match validate_bundle(fs, atlas, idc) {
        Ok(_) => Vec::new(),
        Err(e) => e.errors.into_iter().map(|e| (e.code, e.path)).collect(),
    }
}

fn expect(fs: &[(String, Vec<u8>)], code: RuleErrorCode, path: &str) {
    let got = codes(fs);
    assert!(
        got.iter().any(|(c, p)| *c == code && p == path),
        "expected {code} at {path}, got {got:?}"
    );
}

const AGENTS: &str = "rules/mapping/agents.yaml";

#[test]
fn reordered_and_crlf_files_give_same_bundle() {
    let mut fs = files();
    fs.reverse();
    for f in &mut fs {
        let s = String::from_utf8(f.1.clone())
            .expect("utf8")
            .replace("\r\n", "\n");
        f.1 = s.replace('\n', "\r\n").into_bytes();
    }
    let atlas = aegis_data::pinned().expect("atlas");
    let idc = aegis_data::pinned_id_changes().expect("idc");
    let b = validate_bundle(&fs, atlas, idc).expect("valid");
    assert_eq!(b.fingerprint_hex, FINGERPRINT);
}

#[test]
fn header_checks() {
    expect(
        &replace("rules/ruleset.yaml", "schema: 1", "schema: 2"),
        RuleErrorCode::Header,
        "schema",
    );
    expect(
        &replace("rules/ruleset.yaml", "version: 1.0.0", "version: 1.0"),
        RuleErrorCode::Header,
        "version",
    );
    expect(
        &replace("rules/ruleset.yaml", "\"2026.10\"", "\"2026.07\""),
        RuleErrorCode::Header,
        "atlas_release",
    );
    expect(
        &replace("rules/ruleset.yaml", "vocabulary: 1", "vocabulary: 2"),
        RuleErrorCode::Header,
        "vocabulary",
    );
    expect(
        &replace("rules/ruleset.yaml", "id: aegis-core", "id: AEGIS"),
        RuleErrorCode::Header,
        "id",
    );
}

#[test]
fn yaml_and_unknown_fields() {
    expect(
        &replace(AGENTS, "- id: R-0001\n", "- id: R-0001\n  colour: red\n"),
        RuleErrorCode::UnknownField,
        "",
    );
    expect(
        &replace(AGENTS, "- id: R-0001\n", "- id: [R-0001\n"),
        RuleErrorCode::Yaml,
        "",
    );
    let mut fs = files();
    fs.push(("rules/mapping/big.yaml".into(), vec![b' '; 1024 * 1024 + 1]));
    expect(&fs, RuleErrorCode::TooLarge, "");
}

#[test]
fn rule_field_checks() {
    expect(
        &replace(AGENTS, "id: R-0002", "id: R-0001"),
        RuleErrorCode::DuplicateId,
        "id",
    );
    expect(
        &replace(AGENTS, "id: R-0002", "id: R-2"),
        RuleErrorCode::RuleId,
        "id",
    );
    expect(
        &replace(
            AGENTS,
            "title: Untrusted content can make the agent run commands or code on its own",
            "title: \"\"",
        ),
        RuleErrorCode::Title,
        "title",
    );
    expect(
        &replace(AGENTS, "severity: critical", "severity: severe"),
        RuleErrorCode::Severity,
        "severity",
    );
    expect(
        &replace(AGENTS, "applies_to: [agent]", "applies_to: [robot]"),
        RuleErrorCode::AppliesTo,
        "applies_to[0]",
    );
    expect(
        &replace(AGENTS, "applies_to: [agent]", "applies_to: []"),
        RuleErrorCode::AppliesTo,
        "applies_to",
    );
}

#[test]
fn rationale_check() {
    let s =
        String::from_utf8(files().into_iter().find(|(p, _)| p == AGENTS).expect("f").1).expect("u");
    let s = s.replace("\r\n", "\n");
    let start = s.find("  rationale: >\n").expect("rationale");
    let end = start + s[start..].find("  references:").expect("refs");
    let mut fs = files();
    let f = fs.iter_mut().find(|(p, _)| p == AGENTS).expect("f");
    f.1 = format!("{}  rationale: too short\n{}", &s[..start], &s[end..]).into_bytes();
    expect(&fs, RuleErrorCode::Rationale, "rationale");
}

#[test]
fn condition_checks() {
    let r1 = "      - { attr: autonomy, is: autonomous }\n  techniques: [AML.T0050, AML.T0053, AML.T0102]";
    let with = |c: &str| {
        replace(
            AGENTS,
            r1,
            &format!("      - {c}\n  techniques: [AML.T0050, AML.T0053, AML.T0102]"),
        )
    };
    expect(
        &with("{ attr: autonomy }"),
        RuleErrorCode::Condition,
        "when.all[2]",
    );
    expect(
        &with("{ attr: autonomy, is: autonomous, in: [autonomous] }"),
        RuleErrorCode::Condition,
        "when.all[2]",
    );
    expect(
        &with("{ all: [] }"),
        RuleErrorCode::Condition,
        "when.all[2]",
    );
    expect(
        &with("{ attr: nonsense, is: true }"),
        RuleErrorCode::UnknownAttribute,
        "when.all[2].attr",
    );
    expect(
        &with("{ attr: sandboxed, is: true }"),
        RuleErrorCode::NotApplicable,
        "when.all[2].attr",
    );
    expect(
        &with("{ attr: autonomy, contains: autonomous }"),
        RuleErrorCode::BadOperator,
        "when.all[2].contains",
    );
    expect(
        &with("{ attr: autonomy, is: sometimes }"),
        RuleErrorCode::BadValue,
        "when.all[2].is",
    );
    expect(
        &with("{ attr: input_channels, contains_any: [] }"),
        RuleErrorCode::BadValue,
        "when.all[2].contains_any",
    );
    expect(
        &with("{ attr: input_channels, contains_any: [email, email] }"),
        RuleErrorCode::BadValue,
        "when.all[2].contains_any",
    );
    expect(
        &with("{ linked: { rel: trained_on, type: dataset } }"),
        RuleErrorCode::BadLink,
        "when.all[2].linked",
    );
    expect(
        &with(
            "{ linked: { rel: uses, type: agent, where: { linked: { rel: uses, type: tool } } } }",
        ),
        RuleErrorCode::NestedLinked,
        "when.all[2].linked.where.linked",
    );
    expect(
        &with(
            "{ linked: { rel: uses, type: agent, where: { attr: effective_capabilities, contains: shell_exec } } }",
        ),
        RuleErrorCode::DerivedInLinked,
        "when.all[2].linked.where.attr",
    );
    let deep = "{ not: { not: { not: { not: { not: { not: { not: { attr: autonomy, is: autonomous } } } } } } } }";
    expect(
        &with(deep),
        RuleErrorCode::TooDeep,
        "when.all[2].not.not.not.not.not.not.not",
    );
    let many = format!(
        "{{ any: [{}] }}",
        vec!["{ attr: autonomy, is: autonomous }"; 64].join(", ")
    );
    expect(&with(&many), RuleErrorCode::TooManyNodes, "when");
}

#[test]
fn technique_reference_and_coverage_checks() {
    let t = "techniques: [AML.T0050, AML.T0053, AML.T0102]";
    let got = codes(&replace(
        AGENTS,
        t,
        "techniques: [AML.T0050, AML.T0053, AML.T0102, AML.T0056]",
    ));
    assert!(
        got.contains(&(RuleErrorCode::Technique, "techniques[3]".into())),
        "{got:?}"
    );
    expect(
        &replace(
            AGENTS,
            t,
            "techniques: [AML.T0050, AML.T0050, AML.T0053, AML.T0102]",
        ),
        RuleErrorCode::Technique,
        "techniques[1]",
    );
    expect(
        &replace(
            AGENTS,
            "    - atlas: AML.T0050\n",
            "    - atlas: AML.T9999\n",
        ),
        RuleErrorCode::Reference,
        "references[0]",
    );
    expect(
        &replace(
            AGENTS,
            "    - atlas: AML.T0050\n",
            "    - url: http://example.org\n      title: x\n",
        ),
        RuleErrorCode::Reference,
        "references[0]",
    );
    expect(
        &replace(
            "rules/coverage.yaml",
            "not_decidable:\n",
            "not_decidable:\n  AML.T9999: \"a reason that is long enough\"\n",
        ),
        RuleErrorCode::Coverage,
        "not_decidable.AML.T9999",
    );
    expect(
        &replace(
            "rules/coverage.yaml",
            "  AML.T0087: \"",
            "  AML.T0087: \"short\"\n  AML.X0087: \"",
        ),
        RuleErrorCode::Coverage,
        "not_decidable.AML.T0087",
    );
    // a technique both used and listed
    expect(
        &replace(
            "rules/coverage.yaml",
            "not_decidable:\n",
            "not_decidable:\n  AML.T0050: \"listed here although a rule uses it\"\n",
        ),
        RuleErrorCode::Coverage,
        "not_decidable.AML.T0050",
    );
    // a technique neither used nor listed
    expect(
        &replace("rules/coverage.yaml", "  AML.T0087: ", "  # AML.T0087: "),
        RuleErrorCode::Coverage,
        "not_decidable.AML.T0087",
    );
}

#[test]
fn replaced_technique_message_names_successor() {
    let atlas = aegis_data::pinned().expect("atlas");
    let idc = aegis_data::pinned_id_changes().expect("idc");
    let fs = replace(
        AGENTS,
        "techniques: [AML.T0050, AML.T0053, AML.T0102]",
        "techniques: [AML.T0056]",
    );
    let e = validate_bundle(&fs, atlas, idc).expect_err("invalid");
    assert!(
        e.errors
            .iter()
            .any(|e| e.message == "AML.T0056 was replaced by AML.T0085.003 in ATLAS 2026.10"),
        "{e}"
    );
}

#[test]
fn duplicate_rule_check() {
    let s =
        String::from_utf8(files().into_iter().find(|(p, _)| p == AGENTS).expect("f").1).expect("u");
    let s = s.replace("\r\n", "\n");
    let start = s.find("- id: R-0001\n").expect("start");
    let end = s.find("- id: R-0002\n").expect("end");
    let copy = s[start..end].replace("R-0001", "R-0099");
    let mut fs = files();
    fs.iter_mut().find(|(p, _)| p == AGENTS).expect("f").1 = format!("{s}\n{copy}").into_bytes();
    expect(&fs, RuleErrorCode::DuplicateRule, "");
}

#[test]
fn vocabulary_checks() {
    let v = "rules/vocabulary.yaml";
    expect(
        &replace(v, "version: 1", "version: 0"),
        RuleErrorCode::Vocabulary,
        "version",
    );
    expect(
        &replace(
            v,
            "  pipeline:\n    label: AI pipeline",
            "  pipe:\n    label: AI pipeline",
        ),
        RuleErrorCode::Vocabulary,
        "asset_types",
    );
    expect(
        &replace(
            v,
            "  - { from: dataset, rel: stored_in, to: [ml_platform] }\n",
            "",
        ),
        RuleErrorCode::Vocabulary,
        "links",
    );
    expect(
        &replace(v, "    label: Environment\n", "    label: \"\"\n"),
        RuleErrorCode::Vocabulary,
        "attributes.environment.label",
    );
    expect(
        &replace(
            v,
            "    question: Where is it used - in production, staging, development or research?\n",
            "",
        ),
        RuleErrorCode::Vocabulary,
        "attributes.environment.question",
    );
    expect(
        &replace(
            v,
            "  internet_exposed:\n    type: bool",
            "  internet_exposed:\n    type: integer",
        ),
        RuleErrorCode::Vocabulary,
        "attributes.internet_exposed",
    );
    expect(
        &replace(v, "  sandboxed:\n", "  sandboxed_renamed:\n"),
        RuleErrorCode::Vocabulary,
        "attributes.sandboxed",
    );
    expect(
        &replace(
            v,
            "      restricted:\n        label: Restricted",
            "      secret:\n        label: Restricted",
        ),
        RuleErrorCode::Vocabulary,
        "attributes.data_sensitivity",
    );
    expect(
        &replace(v, "    derived: true\n", ""),
        RuleErrorCode::Vocabulary,
        "attributes.effective_capabilities.question",
    );
    expect(
        &replace(
            v,
            "  capabilities:\n    type: set\n    values: capability\n    applies_to: [agent, tool, mcp_server]",
            "  capabilities:\n    type: set\n    values: capability\n    applies_to: [agent, tool]",
        ),
        RuleErrorCode::Vocabulary,
        "attributes.capabilities",
    );
}

#[test]
fn signoff_matches_by_fingerprint() {
    let mut fs = files();
    let entry = format!(
        "- rule_set: aegis-core\n  version: 1.0.0\n  bundle_sha256: \"{FINGERPRINT}\"\n  atlas_release: \"2026.10\"\n  approved_by: Test\n  approved_on: 2026-12-01\n  review_sheet: x.md\n"
    );
    fs.iter_mut()
        .find(|(p, _)| p == "rules/signoff.yaml")
        .expect("f")
        .1 = entry.into_bytes();
    let atlas = aegis_data::pinned().expect("atlas");
    let idc = aegis_data::pinned_id_changes().expect("idc");
    let b = validate_bundle(&fs, atlas, idc).expect("valid");
    assert_eq!(b.signoff.map(|s| s.approved_by), Some("Test".into()));
}
