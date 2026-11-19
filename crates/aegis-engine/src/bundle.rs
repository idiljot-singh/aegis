//! The rule bundle: validation, fingerprint and sign-off (ADR 0008; handoff A4, A12).

use std::sync::OnceLock;

use aegis_data::{Atlas, IdChanges};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::rules::{RuleError, RuleErrorCode, RuleErrors, ValidatedRuleSet, validate_rules};
use crate::vocabulary::{VOCABULARY_FILE, Vocabulary, parse_vocabulary};

include!(concat!(env!("OUT_DIR"), "/bundle_files.rs"));

const RULESET: &str = "rules/ruleset.yaml";
const COVERAGE: &str = "rules/coverage.yaml";
const ID_CHANGES: &str = "data/atlas/id-changes.yaml";
const SIGNOFF: &str = "rules/signoff.yaml";

/// Errors in a bundle: vocabulary, rule, coverage and sign-off problems together.
pub type BundleError = RuleErrors;

/// A matching `rules/signoff.yaml` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signoff {
    /// Rule set ID.
    pub rule_set: String,
    /// Version.
    pub version: String,
    /// Fingerprint, hex.
    pub bundle_sha256: String,
    /// ATLAS release.
    pub atlas_release: String,
    /// Who approved.
    pub approved_by: String,
    /// When.
    pub approved_on: NaiveDate,
    /// Review sheet path.
    pub review_sheet: String,
}

/// A validated bundle.
#[derive(Debug, Clone, PartialEq)]
pub struct Bundle {
    /// Rules.
    pub rules: ValidatedRuleSet,
    /// Vocabulary.
    pub vocabulary: Vocabulary,
    /// Fingerprint (ADR 0008), lowercase hex.
    pub fingerprint_hex: String,
    /// The matching sign-off, if any.
    pub signoff: Option<Signoff>,
}

fn is_bundle_file(p: &str) -> bool {
    matches!(p, RULESET | VOCABULARY_FILE | COVERAGE | ID_CHANGES)
        || p.strip_prefix("rules/mapping/")
            .is_some_and(|n| n.ends_with(".yaml") && !n.contains('/'))
}

pub(crate) fn normalise(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while let Some(c) = b.get(i) {
        if *c == b'\r' && b.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        out.push(*c);
        i += 1;
    }
    out
}

/// The ADR 0008 fingerprint over the bundle files among `files` (other paths are ignored).
pub fn fingerprint(files: &[(String, Vec<u8>)], atlas_sha256_hex: &str) -> String {
    let mut fs: Vec<&(String, Vec<u8>)> = files.iter().filter(|(p, _)| is_bundle_file(p)).collect();
    fs.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut h = Sha256::new();
    h.update(b"aegis-ruleset-bundle-v1\n");
    h.update(format!("atlas {atlas_sha256_hex}\n").as_bytes());
    for (p, c) in fs {
        let c = normalise(c);
        h.update(format!("file {p} {}\n", c.len()).as_bytes());
        h.update(&c);
        h.update(b"\n");
    }
    crate::hex(&h.finalize())
}

/// Validate a bundle given as (repository path, bytes) pairs. `rules/signoff.yaml` is optional.
pub fn validate_bundle(
    files: &[(String, Vec<u8>)],
    atlas: &Atlas,
    id_changes: &IdChanges,
) -> Result<Bundle, BundleError> {
    let mut errors = Vec::new();
    let get = |p: &str| {
        files
            .iter()
            .find(|(f, _)| f == p)
            .map(|(_, b)| normalise(b))
    };
    let need = |p: &str, errors: &mut Vec<RuleError>| {
        let b = get(p);
        if b.is_none() {
            errors.push(RuleError::new(
                p,
                None,
                String::new(),
                RuleErrorCode::MissingFile,
                "file is missing".into(),
            ));
        }
        b
    };
    let header = need(RULESET, &mut errors);
    let vocab = need(VOCABULARY_FILE, &mut errors);
    let coverage = need(COVERAGE, &mut errors);
    let mut mapping: Vec<(&str, Vec<u8>)> = files
        .iter()
        .filter(|(p, _)| p.starts_with("rules/mapping/") && is_bundle_file(p))
        .map(|(p, b)| (p.as_str(), normalise(b)))
        .collect();
    mapping.sort_by(|a, b| a.0.cmp(b.0));

    let vocabulary = match vocab.as_deref().map(parse_vocabulary) {
        Some(Ok(v)) => Some(v),
        Some(Err(e)) => {
            errors.extend(e);
            None
        }
        None => None,
    };
    let rules = match (&vocabulary, &header, &coverage) {
        (Some(v), Some(h), Some(c)) => {
            let m: Vec<(&str, &[u8])> = mapping.iter().map(|(p, b)| (*p, b.as_slice())).collect();
            match validate_rules((RULESET, h), (COVERAGE, c), &m, v, atlas, id_changes) {
                Ok(r) => Some(r),
                Err(e) => {
                    errors.extend(e);
                    None
                }
            }
        }
        _ => None,
    };
    let fingerprint_hex = fingerprint(files, &atlas.sha256_hex());
    let mut signoff = None;
    if let Some(bytes) = get(SIGNOFF) {
        match crate::from_yaml::<Vec<Signoff>>(&bytes, 8) {
            Ok(entries) => {
                for (i, e) in entries.iter().enumerate() {
                    if entries[..i].iter().any(|x| x.version == e.version) {
                        errors.push(RuleError::new(
                            SIGNOFF,
                            None,
                            format!("[{i}].version"),
                            RuleErrorCode::Signoff,
                            "versions in signoff.yaml must be unique".into(),
                        ));
                    }
                }
                if let Some(r) = &rules {
                    signoff = entries.into_iter().find(|e| {
                        e.rule_set == r.id()
                            && e.version == r.version()
                            && e.bundle_sha256.eq_ignore_ascii_case(&fingerprint_hex)
                    });
                }
            }
            Err((_, m)) => errors.push(RuleError::new(
                SIGNOFF,
                None,
                String::new(),
                RuleErrorCode::Signoff,
                m,
            )),
        }
    }
    match (rules, vocabulary) {
        (Some(rules), Some(vocabulary)) if errors.is_empty() => Ok(Bundle {
            rules,
            vocabulary,
            fingerprint_hex,
            signoff,
        }),
        _ => Err(RuleErrors { errors }),
    }
}

/// The compiled-in bundle files (including `data/atlas/id-changes.yaml` and `rules/signoff.yaml`).
pub fn bundled_files() -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = BUNDLE_FILES
        .iter()
        .map(|(p, c)| ((*p).to_owned(), c.as_bytes().to_vec()))
        .collect();
    v.push((
        ID_CHANGES.to_owned(),
        aegis_data::PINNED_ID_CHANGES.to_vec(),
    ));
    v.push((SIGNOFF.to_owned(), SIGNOFF_FILE.as_bytes().to_vec()));
    v
}

static BUNDLED: OnceLock<Result<Bundle, BundleError>> = OnceLock::new();

/// The compiled-in bundle, validated against the pinned ATLAS release, built once.
pub fn bundled() -> Result<&'static Bundle, &'static BundleError> {
    BUNDLED
        .get_or_init(|| {
            let atlas_err = |m: String| RuleErrors {
                errors: vec![RuleError::new(
                    "data/atlas",
                    None,
                    String::new(),
                    RuleErrorCode::Yaml,
                    m,
                )],
            };
            let atlas = aegis_data::pinned().map_err(|e| atlas_err(e.to_string()))?;
            let idc = aegis_data::pinned_id_changes().map_err(|e| atlas_err(e.to_string()))?;
            validate_bundle(&bundled_files(), atlas, idc)
        })
        .as_ref()
}
