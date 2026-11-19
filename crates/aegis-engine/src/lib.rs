#![forbid(unsafe_code)]
//! The AEGIS rule engine (ADR 0006, 0008, 0017, 0019, 0022; handoff Part A).
//!
//! Pure: no network, database, file, clock, randomness or environment access. The signed rule
//! bundle is compiled in by `build.rs`; the same input always gives byte-identical output.

mod bundle;
pub mod crosswalk;
mod eval;
mod graph;
mod output;
pub mod review;
mod rules;
mod vocabulary;

use serde::Serialize;
use sha2::{Digest, Sha256};

pub use bundle::{
    Bundle, BundleError, Signoff, bundled, bundled_files, fingerprint, validate_bundle,
};
pub use eval::assess;
pub use graph::{
    AssetGraphInput, AssetInput, AttributeInput, GraphError, GraphErrors, LinkInput, OfflineAsset,
    OfflineFile, Source, ValidatedAssetGraph, offline_graph, parse_offline_file, validate_graph,
};
pub use output::*;
pub use rules::{
    Condition, Operator, Rule, RuleError, RuleErrorCode, RuleErrors, RuleReference, RuleStatus,
    Severity, ValidatedRuleSet,
};
pub use vocabulary::{
    AttrType, Attribute, AttributeError, Vocabulary, VocabularyDoc, VocabularyValue,
};

/// The engine version, recorded in every assessment.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
/// The scoring model version (ADR 0017, amended by ADR 0022).
pub const SCORING_VERSION: u32 = 1;

/// Compact JSON in struct field order, no trailing newline (A10).
pub fn canonical_json<T: Serialize>(value: &T) -> Vec<u8> {
    // Serialising our own types (string keys only) cannot fail.
    serde_json::to_vec(value).unwrap_or_default()
}

/// Lowercase hex SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// Strict YAML parsing, as in `aegis-data`: no anchors, aliases or merge keys, one document.
pub(crate) fn from_yaml<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
    max_depth: usize,
) -> Result<T, (RuleErrorCode, String)> {
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_aliases: 0,
            max_anchors: 0,
            max_documents: 1,
            max_depth: max_depth,
        },
        merge_keys: serde_saphyr::MergeKeyPolicy::Error,
        strict_booleans: true,
        reject_unsupported_tags: true,
    };
    serde_saphyr::from_slice_with_options(bytes, options).map_err(|e| {
        let at = e
            .location()
            .map(|l| format!(" (line {}, column {})", l.line(), l.column()))
            .unwrap_or_default();
        let message: String = (e.without_snippet().to_string().chars().take(500))
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let code = if message.contains("unknown field") {
            RuleErrorCode::UnknownField
        } else {
            RuleErrorCode::Yaml
        };
        (code, format!("{message}{at}"))
    })
}

/// `^[a-z][a-z0-9_]{0,63}$`
pub(crate) fn is_snake(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

/// Length in characters is within `min..=max`.
pub(crate) fn len_in(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.chars().count())
}
