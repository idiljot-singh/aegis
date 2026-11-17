//! Tests against the real pinned ATLAS file and the seed ID-change map.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use aegis_data::{
    AtlasError, AtlasId, CaseStudyType, Maturity, MitigationId, PINNED_BYTES,
    PINNED_FORMAT_VERSION, PINNED_RELEASE, PINNED_SHA256, Platform, RelationshipType, Resolution,
    TacticId, TechniqueId, parse, parse_id_changes, parse_verified, pinned, pinned_id_changes,
};
use chrono::NaiveDate;

fn atlas() -> &'static aegis_data::Atlas {
    pinned().expect("pinned file loads")
}

fn tid(s: &str) -> TechniqueId {
    s.parse().unwrap()
}

/// A copy of the pinned file with the first `from` replaced by `to`.
fn edited(from: &str, to: &str) -> Vec<u8> {
    let text = std::str::from_utf8(PINNED_BYTES).unwrap();
    assert!(text.contains(from), "pattern not found: {from}");
    text.replacen(from, to, 1).into_bytes()
}

fn invalid(bytes: &[u8]) -> Vec<aegis_data::Issue> {
    match parse(bytes) {
        Err(AtlasError::Invalid { issues }) => issues,
        other => panic!("expected Invalid, got {:?}", other.map(|_| "Ok")),
    }
}

// ---- 1 to 11: the real file ----

#[test]
fn headline_facts() {
    let a = atlas();
    assert_eq!(a.sha256_hex(), PINNED_SHA256);
    assert_eq!(a.release(), PINNED_RELEASE);
    assert_eq!(a.release(), "2026.10");
    assert_eq!(a.format_version(), PINNED_FORMAT_VERSION);
    assert_eq!(a.format_version(), "6.1.0");
    assert_eq!(a.modified(), NaiveDate::from_ymd_opt(2026, 10, 28).unwrap());
}

#[test]
fn object_counts() {
    let c = atlas().counts();
    assert_eq!(c.tactics, 16);
    assert_eq!(c.techniques, 221);
    assert_eq!(c.subtechniques, 92);
    assert_eq!(c.techniques - c.subtechniques, 129);
    assert_eq!(c.mitigations, 44);
    assert_eq!(c.case_studies, 77);
    assert_eq!(c.entities, 44);
    assert_eq!(c.software, 37);
}

#[test]
fn relationship_counts() {
    use RelationshipType as R;
    let want = BTreeMap::from([
        (R::Achieves, 243),
        (R::Specializes, 92),
        (R::Employs, 759),
        (R::Mitigates, 494),
        (R::Implements, 46),
        (R::Uses, 36),
        (R::AttributedTo, 56),
        (R::ReportedBy, 8),
        (R::Sequences, 16),
    ]);
    assert_eq!(atlas().counts().relationships, want);
}

#[test]
fn tactic_order() {
    let want = [
        "AML.TA0002",
        "AML.TA0003",
        "AML.TA0001",
        "AML.TA0004",
        "AML.TA0000",
        "AML.TA0005",
        "AML.TA0006",
        "AML.TA0012",
        "AML.TA0007",
        "AML.TA0013",
        "AML.TA0008",
        "AML.TA0015",
        "AML.TA0009",
        "AML.TA0014",
        "AML.TA0010",
        "AML.TA0011",
    ];
    let got: Vec<&str> = atlas().tactics().map(|t| t.id.as_str()).collect();
    assert_eq!(got, want);
    let order: Vec<&str> = atlas()
        .tactic_order()
        .iter()
        .map(TacticId::as_str)
        .collect();
    assert_eq!(order, want);
}

#[test]
fn maturity_and_platform_counts() {
    let a = atlas();
    let m = |x: Maturity| a.techniques().filter(|t| t.maturity == x).count();
    assert_eq!(m(Maturity::Realized), 117);
    assert_eq!(m(Maturity::Demonstrated), 78);
    assert_eq!(m(Maturity::Feasible), 26);
    let p = |x: Platform| a.techniques().filter(|t| t.platforms.contains(&x)).count();
    assert_eq!(p(Platform::AgenticAi), 148);
    assert_eq!(p(Platform::GenerativeAi), 114);
    assert_eq!(p(Platform::Enterprise), 90);
    assert_eq!(p(Platform::PredictiveAi), 90);
}

#[test]
fn derived_facts() {
    let a = atlas();
    assert_eq!(a.techniques().filter(|t| t.tactics.len() > 1).count(), 19);
    assert_eq!(
        a.techniques()
            .filter(|t| a.mitigations_for(&t.id).is_empty())
            .count(),
        53
    );
    assert_eq!(
        a.techniques().map(|t| a.mitigations_for(&t.id).len()).max(),
        Some(13)
    );
    for m in a.mitigations() {
        assert!(
            !a.techniques_mitigated_by(&m.id).is_empty(),
            "{} mitigates nothing",
            m.id
        );
    }
    for c in a.case_studies() {
        assert!(!c.procedure.is_empty(), "{} has no procedure", c.id);
    }
}

#[test]
fn spot_checks() {
    let a = atlas();
    let t = a.technique(&tid("AML.T0051")).unwrap();
    assert_eq!(t.name, "LLM Prompt Injection");
    assert_eq!(t.maturity, Maturity::Realized);
    assert_eq!(
        t.platforms.iter().copied().collect::<Vec<_>>(),
        vec![Platform::GenerativeAi, Platform::AgenticAi]
    );
    assert_eq!(t.tactics, vec!["AML.TA0005".parse::<TacticId>().unwrap()]);
    assert_eq!(
        a.technique(&tid("AML.T0000.000")).unwrap().parent,
        Some(tid("AML.T0000"))
    );
    assert_eq!(
        a.technique(&tid("AML.T0024")).unwrap().name,
        "Exfiltration via AI Inference API"
    );
    assert_eq!(
        a.tactic(&"AML.TA0001".parse().unwrap()).unwrap().name,
        "AI Attack Adaptation"
    );
    let m: MitigationId = "AML.M0000".parse().unwrap();
    assert_eq!(
        a.mitigation(&m).unwrap().name,
        "Limit Public Release of Information"
    );
    let cs0 = a.case_study(&"AML.CS0000".parse().unwrap()).unwrap();
    assert_eq!(cs0.kind, CaseStudyType::Exercise);
    let cs76 = a.case_study(&"AML.CS0076".parse().unwrap()).unwrap();
    assert!(cs76.end.is_none());
    // reverse links agree with the forward ones
    let parent = a.technique(&tid("AML.T0000")).unwrap();
    assert_eq!(parent.subtechniques.len(), 4);
    assert!(
        a.case_studies_employing(&tid("AML.T0000.001"))
            .iter()
            .any(|c| c.as_str() == "AML.CS0000")
    );
}

#[test]
fn removed_ids_are_absent() {
    let a = atlas();
    for id in [
        "AML.T0019",
        "AML.T0058",
        "AML.T0104",
        "AML.T0024.000",
        "AML.T0024.001",
        "AML.T0024.002",
        "AML.T0056",
        "AML.T0057",
    ] {
        assert!(a.technique(&tid(id)).is_none(), "{id} should be absent");
        assert!(!a.contains(&AtlasId::parse(id).unwrap()));
    }
}

#[test]
fn text_is_verbatim() {
    let t = atlas().technique(&tid("AML.T0077")).unwrap();
    assert!(
        t.description
            .contains(r#"<img src="https://atlas.mitre.org/image.png?secrets="#)
    );
}

#[test]
fn tolerated_oddities_load() {
    let a = atlas();
    let t = a.technique(&tid("AML.T0008.005")).unwrap();
    let mut ids: Vec<&str> = t.references.iter().map(|r| r.id.as_str()).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert!(
        ids.len() < n,
        "expected repeated reference IDs in AML.T0008.005"
    );
    let http = a
        .case_studies()
        .flat_map(|c| c.references.iter())
        .any(|r| r.url.starts_with("http://"));
    assert!(
        http,
        "expected an http:// reference URL (it is in a case study)"
    );
}

#[test]
fn determinism_and_order() {
    let one = parse(PINNED_BYTES).unwrap();
    let two = parse(PINNED_BYTES).unwrap();
    assert_eq!(one, two);
    assert_eq!(&one, atlas());
    let ids: Vec<&str> = one.techniques().map(|t| t.id.as_str()).collect();
    assert!(
        ids.windows(2).all(|w| w[0] < w[1]),
        "not strictly ascending"
    );
    assert_eq!(
        &ids[..6],
        [
            "AML.T0000",
            "AML.T0000.000",
            "AML.T0000.001",
            "AML.T0000.002",
            "AML.T0000.003",
            "AML.T0001"
        ]
    );
}

#[test]
fn ids_parse_strictly() {
    assert!(
        "AML.T0051.001"
            .parse::<TechniqueId>()
            .unwrap()
            .is_subtechnique()
    );
    assert_eq!(tid("AML.T0051.001").parent(), Some(tid("AML.T0051")));
    assert_eq!(tid("AML.T0051").parent(), None);
    for bad in [
        "AML.T005",
        "AML.T0051.01",
        "AML.T0051.0011",
        "AML.TA0001",
        "AML.T００51",
        "aml.t0051",
        "",
    ] {
        assert!(bad.parse::<TechniqueId>().is_err(), "{bad:?}");
    }
    assert!(matches!(
        AtlasId::parse("AML.TA0001"),
        Ok(AtlasId::Tactic(_))
    ));
    assert!(matches!(
        AtlasId::parse("AML.CS0001"),
        Ok(AtlasId::CaseStudy(_))
    ));
    assert!(AtlasId::parse("AML.X0001").is_err());
}

// ---- 12 to 20: bad input ----

#[test]
fn checksum_mismatch() {
    let mut bytes = PINNED_BYTES.to_vec();
    bytes[0] ^= 1;
    assert!(matches!(
        parse_verified(&bytes, PINNED_SHA256),
        Err(AtlasError::ChecksumMismatch { .. })
    ));
    assert!(parse_verified(PINNED_BYTES, PINNED_SHA256).is_ok());
}

#[test]
fn format_versions() {
    for v in ["7.0.0", "6.0.0", "6.2.0", "6.1", "6.1."] {
        let bytes = edited("format-version: 6.1.0", &format!("format-version: {v}"));
        assert!(
            matches!(parse(&bytes), Err(AtlasError::UnsupportedFormat { .. })),
            "{v}"
        );
    }
    assert!(parse(&edited("format-version: 6.1.0", "format-version: 6.1.1")).is_ok());
}

#[test]
fn unknown_keys_are_errors() {
    let mut top = PINNED_BYTES.to_vec();
    top.extend_from_slice(b"\nbogus-top-key: 1\n");
    match parse(&top) {
        Err(AtlasError::Yaml { message }) => {
            assert!(message.contains("bogus-top-key"), "{message}")
        }
        other => panic!("{:?}", other.map(|_| "Ok")),
    }
    match parse(&edited(
        "  AML.T0000:\n",
        "  AML.T0000:\n    bogus-field: 1\n",
    )) {
        Err(AtlasError::Yaml { message }) => {
            assert!(message.contains("bogus-field"), "{message}");
            assert!(message.contains("line"), "{message}");
        }
        other => panic!("{:?}", other.map(|_| "Ok")),
    }
}

#[test]
fn dangling_target() {
    let bytes = edited(
        "    - source: AML.T0000\n      target: AML.TA0002\n",
        "    - source: AML.T0000\n      target: AML.TA9999\n",
    );
    let issues = invalid(&bytes);
    assert!(
        issues
            .iter()
            .any(|i| i.object.as_deref() == Some("AML.T0000")
                && i.path == "relationships.AML.T0000.achieves[0].target")
    );
}

#[test]
fn wrong_parent() {
    let bytes = edited(
        "    - source: AML.T0000.000\n      target: AML.T0000\n",
        "    - source: AML.T0000.000\n      target: AML.T0001\n",
    );
    let issues = invalid(&bytes);
    assert!(
        issues
            .iter()
            .any(|i| i.object.as_deref() == Some("AML.T0000.000")),
        "{issues:?}"
    );
}

#[test]
fn procedure_step_problems() {
    let dup = invalid(&edited("step-id: S01", "step-id: S00"));
    assert!(
        dup.iter().any(|i| i.message.contains("repeated")),
        "{dup:?}"
    );
    let missing = invalid(&edited(
        "      leads-to:\n      - S01\n",
        "      leads-to:\n      - S99\n",
    ));
    assert!(
        missing.iter().any(|i| i.message.contains("leads-to")),
        "{missing:?}"
    );
}

#[test]
fn key_differs_from_id() {
    let issues = invalid(&edited("\n  AML.T0000:\n", "\n  AML.T0999:\n"));
    assert!(
        issues.iter().any(|i| i.path == "techniques.AML.T0999.id"),
        "{issues:?}"
    );
}

#[test]
fn unknown_platform_is_an_error() {
    let bytes = edited("    - Generative AI\n", "    - Quantum AI\n");
    match parse(&bytes) {
        Err(AtlasError::Yaml { message }) => assert!(message.contains("Quantum AI"), "{message}"),
        other => panic!("{:?}", other.map(|_| "Ok")),
    }
}

#[test]
fn all_issues_are_collected() {
    let first = edited(
        "    - source: AML.T0000\n      target: AML.TA0002\n",
        "    - source: AML.T0000\n      target: AML.TA9999\n",
    );
    let text = String::from_utf8(first).unwrap();
    let both = text.replacen("name: AI Model Access\n", "name: ''\n", 1);
    let issues = invalid(both.as_bytes());
    assert!(issues.len() >= 2, "{issues:?}");
}

#[test]
fn yaml_bombs_are_refused() {
    let mut doc = String::from("format-version: 6.1.0\na0: &a0 [x, x, x, x, x, x, x, x, x]\n");
    for i in 1..9 {
        let prev = i - 1;
        let refs = vec![format!("*a{prev}"); 9].join(", ");
        doc.push_str(&format!("a{i}: &a{i} [{refs}]\n"));
    }
    assert!(matches!(
        parse(doc.as_bytes()),
        Err(AtlasError::Yaml { .. })
    ));
    // an ordinary alias is refused too: ATLAS data has none
    let small = "format-version: 6.1.0\na: &x 1\nb: *x\n";
    assert!(matches!(
        parse(small.as_bytes()),
        Err(AtlasError::Yaml { .. })
    ));
}

#[test]
fn hostile_input_never_panics() {
    for bytes in [
        &b""[..],
        b"\xff\xfe",
        b"[",
        b"{{{{",
        b"format-version: [",
        b"- a\n- b\n",
    ] {
        assert!(parse(bytes).is_err());
    }
    let deep = "[".repeat(5000);
    assert!(parse(deep.as_bytes()).is_err());
}

// ---- 21 to 24: the ID-change map ----

#[test]
fn seed_map_loads() {
    let m = pinned_id_changes().expect("id-changes.yaml loads");
    assert_eq!(m.entries().len(), 8);
}

#[test]
fn resolve_pinned() {
    let a = atlas();
    let m = pinned_id_changes().unwrap();
    let id = |s: &str| AtlasId::parse(s).unwrap();
    assert_eq!(
        m.resolve("AML.T0057", a),
        Resolution::Replaced {
            original: id("AML.T0057"),
            by: vec![id("AML.T0085.002")],
            since_release: "2026.10".into()
        }
    );
    assert_eq!(
        m.resolve("AML.T0019", a),
        Resolution::Replaced {
            original: id("AML.T0019"),
            by: vec![id("AML.T0115.000")],
            since_release: "2026.07".into()
        }
    );
    assert_eq!(
        m.resolve("AML.T0051", a),
        Resolution::Current(id("AML.T0051"))
    );
    assert_eq!(
        m.resolve("AML.T9999", a),
        Resolution::Unknown(id("AML.T9999"))
    );
    assert_eq!(m.resolve("hello", a), Resolution::Malformed);
    assert_eq!(m.resolve("AML.X0001", a), Resolution::Malformed);
    assert!(
        matches!(m.resolve("AML.T0024.002", a), Resolution::Removed { since_release, .. } if since_release == "2026.10")
    );
}

fn changes(entries: &str) -> Result<aegis_data::IdChanges, AtlasError> {
    parse_id_changes(
        format!("format: 1\nchanges:\n{entries}").as_bytes(),
        atlas(),
    )
}

fn entry(from: &str, to: &str) -> String {
    format!("  - from: {from}\n    to: [{to}]\n    release: '2026.10'\n    source: test\n")
}

#[test]
fn releases_compare_by_number() {
    let m = changes(
        "  - from: AML.T0056\n    to: [AML.T0085.003, AML.T0019]\n    release: '2026.10.9'\n    source: test\n  \
           - from: AML.T0019\n    to: [AML.T0115.000]\n    release: '2026.10.10'\n    source: test\n",
    )
    .unwrap();
    match m.resolve("AML.T0056", atlas()) {
        Resolution::Replaced { since_release, .. } => assert_eq!(since_release, "2026.10.10"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn chains_are_followed() {
    let m =
        changes(&(entry("AML.T0056", "AML.T0057") + &entry("AML.T0057", "AML.T0085.002"))).unwrap();
    match m.resolve("AML.T0056", atlas()) {
        Resolution::Replaced { by, .. } => {
            assert_eq!(by, vec![AtlasId::parse("AML.T0085.002").unwrap()])
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn splits_are_sorted_and_deduplicated() {
    let m = changes(
        &(entry("AML.T0900", "AML.T0901, AML.T0005") + &entry("AML.T0901", "AML.T0144, AML.T0005")),
    )
    .unwrap();
    match m.resolve("AML.T0900", atlas()) {
        Resolution::Replaced { by, .. } => {
            let got: Vec<&str> = by.iter().map(AtlasId::as_str).collect();
            assert_eq!(got, ["AML.T0005", "AML.T0144"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_id_change_maps() {
    let msgs = |r: Result<aegis_data::IdChanges, AtlasError>| match r {
        Err(AtlasError::Invalid { issues }) => issues
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
        other => panic!("expected Invalid, got {:?}", other.map(|_| "Ok")),
    };
    let cycle = msgs(changes(
        &(entry("AML.T0900", "AML.T0901") + &entry("AML.T0901", "AML.T0900")),
    ));
    assert!(cycle.contains("loops"), "{cycle}");
    let missing = msgs(changes(&entry("AML.T0900", "AML.T0902")));
    assert!(
        missing.contains("neither in the current release"),
        "{missing}"
    );
    let exists = msgs(changes(&entry("AML.T0051", "AML.T0000")));
    assert!(exists.contains("exists in the current release"), "{exists}");
    let kind = msgs(changes(&entry("AML.T0900", "AML.M0000")));
    assert!(kind.contains("kind differs"), "{kind}");
    let dup = msgs(changes(
        &(entry("AML.T0900", "AML.T0005") + &entry("AML.T0900", "AML.T0005")),
    ));
    assert!(dup.contains("repeated from"), "{dup}");
    let release = msgs(changes(
        "  - from: AML.T0900\n    to: [AML.T0005]\n    release: 'soon'\n    source: ''\n",
    ));
    assert!(
        release.contains("YYYY.MM") && release.contains("source is empty"),
        "{release}"
    );
    assert!(matches!(
        parse_id_changes(b"format: 2\nchanges: []\n", atlas()),
        Err(AtlasError::Invalid { .. })
    ));
    assert!(matches!(
        parse_id_changes(b"format: 1\nchanges: []\nextra: 1\n", atlas()),
        Err(AtlasError::Yaml { .. })
    ));
}
