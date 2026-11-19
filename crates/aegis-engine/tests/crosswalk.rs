//! Crosswalk loading and validation (ADR 0028, handoff X2, X3, X7), against a fixture file the
//! engine owns until the Curator's real files merge.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeSet;

use aegis_engine::crosswalk::{
    CrosswalkErrorCode as Code, Relation, SourceKind, bundled_crosswalks, fingerprint,
    parse_signoffs, validate_crosswalk, validate_crosswalks,
};

const FIXTURE: &str = include_str!("fixtures/crosswalks/fixture-llm.yaml");
const PATH: &str = "crosswalks/fixture-llm.yaml";

fn check(path: &str, text: &str) -> Result<aegis_engine::crosswalk::Crosswalk, BTreeSet<Code>> {
    let atlas = aegis_data::pinned().unwrap();
    let idc = aegis_data::pinned_id_changes().unwrap();
    validate_crosswalk(path, text.as_bytes(), atlas, idc)
        .map_err(|e| e.errors.iter().map(|x| x.code).collect())
}

fn codes(text: &str) -> BTreeSet<Code> {
    check(PATH, text).expect_err("should be invalid")
}

#[test]
fn fixture_is_valid_and_entries_are_sorted() {
    let c = check(PATH, FIXTURE).unwrap();
    assert_eq!(c.id, "fixture-llm");
    let order: Vec<(&str, &str)> = c
        .entries
        .iter()
        .map(|e| (e.item.as_str(), e.atlas.as_str()))
        .collect();
    assert_eq!(
        order,
        [
            ("F01", "AML.T0051"),
            ("F01", "AML.T0054"),
            ("F02", "AML.T0051"),
            ("F03", "AML.M0024"),
        ]
    );
    assert_eq!(c.entries[1].relation, Relation::Related);
    assert_eq!(c.entries[1].source.kind, SourceKind::Curator);
    assert_eq!(c.entries[3].relation, Relation::Supports);
    assert_eq!(c.unmapped.len(), 1);
    assert!(c.signoff.is_none());
}

#[test]
fn fingerprint_depends_on_file_and_atlas_and_ignores_crlf() {
    let atlas = aegis_data::pinned().unwrap();
    let c = check(PATH, FIXTURE).unwrap();
    assert_eq!(
        c.fingerprint_hex,
        fingerprint(FIXTURE.as_bytes(), &atlas.sha256_hex())
    );
    assert_eq!(c.fingerprint_hex.len(), 64);
    assert_ne!(
        c.fingerprint_hex,
        fingerprint(FIXTURE.as_bytes(), &"0".repeat(64))
    );
    assert_ne!(
        c.fingerprint_hex,
        fingerprint(
            FIXTURE
                .replace("Fixture source", "Fixture sourcf")
                .as_bytes(),
            &atlas.sha256_hex()
        )
    );
    let crlf = FIXTURE.replace('\n', "\r\n");
    assert_eq!(
        c.fingerprint_hex,
        fingerprint(crlf.as_bytes(), &atlas.sha256_hex())
    );
    assert_eq!(
        check(PATH, &crlf).unwrap().fingerprint_hex,
        c.fingerprint_hex
    );
}

#[test]
fn fingerprint_fixed_value() {
    // sha256("a\n" + 64 zeros), computed with sha256sum
    assert_eq!(
        fingerprint(b"a\r\n", &"0".repeat(64)),
        "7e6c2e68af2714de03e56a3e7d1ae9e165f6cb7679a3676136e0c4e84db542f9"
    );
}

#[test]
fn signoff_matches_only_on_id_version_and_fingerprint() {
    let c = check(PATH, FIXTURE).unwrap();
    let entry = |sha: &str, version: &str| {
        format!(
            "- crosswalk: fixture-llm\n  version: {version}\n  sha256: \"{sha}\"\n  atlas_release: \"2026.10\"\n  approved_by: \"Owner\"\n  approved_on: 2026-12-01\n  review_sheet: docs/methodology/review-sheets/crosswalk-fixture-llm-1.0.0.md\n"
        )
    };
    let good = parse_signoffs(entry(&c.fingerprint_hex, "1.0.0").as_bytes()).unwrap();
    assert!(c.clone().with_signoffs(&good).signoff.is_some());
    let wrong_hash = parse_signoffs(entry(&"a".repeat(64), "1.0.0").as_bytes()).unwrap();
    assert!(c.clone().with_signoffs(&wrong_hash).signoff.is_none());
    let wrong_version = parse_signoffs(entry(&c.fingerprint_hex, "1.0.1").as_bytes()).unwrap();
    assert!(c.with_signoffs(&wrong_version).signoff.is_none());
    assert!(parse_signoffs(b"").unwrap().is_empty());
    assert!(parse_signoffs(b"- crosswalk: x\n  surprise: 1\n").is_err());
}

#[test]
fn rejects_bad_yaml_unknown_fields_and_size() {
    assert_eq!(
        codes("schema: [").into_iter().collect::<Vec<_>>(),
        [Code::Yaml]
    );
    let extra = FIXTURE.replace("licence:", "extra: 1\nlicence:");
    assert_eq!(
        codes(&extra).into_iter().collect::<Vec<_>>(),
        [Code::UnknownField]
    );
    let anchors = FIXTURE.replace("title: \"Fixture source\"", "title: &t \"Fixture source\"");
    assert!(codes(&anchors).contains(&Code::Yaml));
    let big = format!("{FIXTURE}\n#{}", "x".repeat(1024 * 1024));
    assert_eq!(
        codes(&big).into_iter().collect::<Vec<_>>(),
        [Code::TooLarge]
    );
}

#[test]
fn header_checks() {
    for bad in [
        FIXTURE.replace("schema: 1", "schema: 2"),
        FIXTURE.replace("version: 1.0.0", "version: 1.0"),
        FIXTURE.replace("atlas_release: \"2026.10\"", "atlas_release: \"2025.01\""),
        FIXTURE.replace(
            "url: https://example.org/fixture",
            "url: http://example.org/fixture",
        ),
        FIXTURE.replace("id: fixture-llm", "id: Fixture_LLM"),
        FIXTURE.replace(
            "title: \"Fixture crosswalk for engine tests\"",
            "title: \"\"",
        ),
    ] {
        assert!(codes(&bad).contains(&Code::Header), "{bad}");
    }
    // the ID must equal the file stem
    assert!(
        check("crosswalks/other.yaml", FIXTURE)
            .unwrap_err()
            .contains(&Code::Header)
    );
}

#[test]
fn source_and_item_checks() {
    let dup_source = FIXTURE.replace(
        "items:\n",
        "  - id: fixture-src\n    title: \"Again\"\n    url: https://example.org/again\nitems:\n",
    );
    assert!(codes(&dup_source).contains(&Code::Source));
    assert!(
        codes(&FIXTURE.replace("url: https://example.org/source", "url: ftp://x"))
            .contains(&Code::Source)
    );
    let dup_item = FIXTURE.replace("id: F03", "id: F01");
    assert!(codes(&dup_item).contains(&Code::Item));
    assert!(codes(&FIXTURE.replace("id: F03", "id: \"F 03\"")).contains(&Code::Item));
    assert!(codes(&FIXTURE.replace("group: \"Group B\"", "group: \"\"")).contains(&Code::Item));
}

#[test]
fn entry_checks() {
    assert!(
        codes(&FIXTURE.replace("atlas: AML.T0054", "atlas: AML.T9999")).contains(&Code::AtlasId)
    );
    assert!(codes(&FIXTURE.replace("atlas: AML.T0054", "atlas: banana")).contains(&Code::AtlasId));
    assert!(
        codes(&FIXTURE.replace("atlas: AML.T0054", "atlas: AML.TA0001")).contains(&Code::AtlasId)
    );
    assert!(codes(&FIXTURE.replace("item: F03", "item: F99")).contains(&Code::UnknownItem));
    // technique rows may not say supports; mitigation rows may not say equivalent
    assert!(
        codes(&FIXTURE.replace("relation: related", "relation: supports"))
            .contains(&Code::Relation)
    );
    assert!(
        codes(&FIXTURE.replace("relation: supports", "relation: equivalent"))
            .contains(&Code::Relation)
    );
    assert!(
        codes(&FIXTURE.replace("relation: related", "relation: sort_of")).contains(&Code::Relation)
    );
    // high only with published
    assert!(
        codes(&FIXTURE.replace("confidence: medium", "confidence: high"))
            .contains(&Code::Confidence)
    );
    assert!(
        codes(&FIXTURE.replace("confidence: medium", "confidence: certain"))
            .contains(&Code::Confidence)
    );
    assert!(
        codes(&FIXTURE.replace(
            "ref: fixture-src, locator: \"F01, description\"",
            "ref: nope, locator: \"x\""
        ))
        .contains(&Code::SourceRef)
    );
    assert!(codes(&FIXTURE.replace("kind: curator", "kind: rumour")).contains(&Code::SourceRef));
    assert!(
        codes(&FIXTURE.replace("locator: \"F01, description\"", "locator: \"\""))
            .contains(&Code::SourceRef)
    );
    assert!(
        codes(&FIXTURE.replace(
            "Curator judgement: both describe getting a model past its own rules.",
            "too short"
        ))
        .contains(&Code::Note)
    );
    // a YAML `\n` escape inside the quotes is a real line break
    let multi = FIXTURE.replace(
        "note: \"Curator judgement: both describe getting a model past its own rules.\"",
        "note: \"Curator judgement: both describe\\n getting a model past its own rules.\"",
    );
    assert!(codes(&multi).contains(&Code::Note));
}

#[test]
fn duplicate_entries_and_coverage() {
    let dup = FIXTURE.replace(
        "unmapped:\n",
        "  - atlas: AML.T0051\n    item: F02\n    relation: related\n    confidence: low\n    source: { kind: curator, ref: fixture-src, locator: \"x\" }\n    note: \"A second row for the same technique and item pair.\"\nunmapped:\n",
    );
    assert!(codes(&dup).contains(&Code::DuplicateEntry));
    // an item with no row and not listed
    let no_unmapped = FIXTURE.split("unmapped:").next().unwrap();
    assert!(codes(no_unmapped).contains(&Code::Coverage));
    // listed as unmapped although it has rows, or unknown, or reason too short
    assert!(codes(&FIXTURE.replace("item: F04", "item: F01")).contains(&Code::Coverage));
    assert!(codes(&FIXTURE.replace("item: F04", "item: F77")).contains(&Code::Coverage));
    assert!(
        codes(&FIXTURE.replace(
            "The fixture item is about something ATLAS does not cover, on purpose.",
            "no reason"
        ))
        .contains(&Code::Coverage)
    );
}

#[test]
fn every_error_is_collected() {
    let bad = FIXTURE
        .replace("schema: 1", "schema: 2")
        .replace("atlas: AML.T0054", "atlas: AML.T9999")
        .replace("item: F03", "item: F99");
    let atlas = aegis_data::pinned().unwrap();
    let idc = aegis_data::pinned_id_changes().unwrap();
    let e = validate_crosswalk(PATH, bad.as_bytes(), atlas, idc).unwrap_err();
    let got: BTreeSet<Code> = e.errors.iter().map(|x| x.code).collect();
    assert!(got.is_superset(&BTreeSet::from([
        Code::Header,
        Code::AtlasId,
        Code::UnknownItem
    ])));
    let atlas_err = e.errors.iter().find(|x| x.code == Code::AtlasId).unwrap();
    assert_eq!(atlas_err.file, PATH);
    assert_eq!(atlas_err.entry, Some(1));
    assert_eq!(atlas_err.path, "entries[1].atlas");
    assert!(e.to_string().contains("entries[1].atlas"));
}

#[test]
fn set_of_files_reports_every_file_and_sorts_by_id() {
    let atlas = aegis_data::pinned().unwrap();
    let idc = aegis_data::pinned_id_changes().unwrap();
    let second = FIXTURE.replace("id: fixture-llm", "id: fixture-aaa");
    let files = vec![
        (PATH.to_owned(), FIXTURE.as_bytes().to_vec()),
        (
            "crosswalks/fixture-aaa.yaml".to_owned(),
            second.into_bytes(),
        ),
    ];
    let ok = validate_crosswalks(&files, b"", atlas, idc).unwrap();
    assert_eq!(
        ok.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
        ["fixture-aaa", "fixture-llm"]
    );
    let mut bad = files.clone();
    bad.push(("crosswalks/zzz.yaml".to_owned(), b"schema: [".to_vec()));
    let e = validate_crosswalks(&bad, b"not: a list", atlas, idc).unwrap_err();
    assert!(e.errors.iter().any(|x| x.file == "crosswalks/zzz.yaml"));
    assert!(e.errors.iter().any(|x| x.code == Code::Signoff));
}

#[test]
fn compiled_in_crosswalks_validate() {
    // Passes with no files and with the Curator's files once they merge.
    let all = bundled_crosswalks().unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<&str> = all.iter().map(|c| c.id.as_str()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);
}
