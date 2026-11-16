#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! A typed, validated, read-only model of the pinned MITRE ATLAS release, plus the map of IDs
//! that changed between releases.
//!
//! The crate is pure (ADR 0002): no file, network, clock or environment access at run time. The
//! ATLAS file is compiled in. All text from ATLAS is untrusted data (ADR 0011) and is kept
//! verbatim.

mod error;
mod id_changes;
mod ids;
mod model;
mod raw;
mod validate;

use std::sync::OnceLock;

use serde::Deserialize;
use sha2::{Digest, Sha256};

pub use error::{AtlasError, Issue};
pub use id_changes::{IdChange, IdChanges, Resolution};
pub use ids::{
    AtlasId, AtlasKind, CaseStudyId, EntityId, MitigationId, ParseIdError, SoftwareId, TacticId,
    TechniqueId,
};
pub use model::{
    ActivityPurpose, AssociatedEntity, Atlas, AttackReference, Attribution, CaseStudy,
    CaseStudyType, Counts, DateGranularity, Entity, EntityType, Implementation, LifecyclePhase,
    Maturity, Mitigation, MitigationCategory, MitigationLink, PartialDate, Platform, ProcedureStep,
    Reference, RelationshipType, Software, SoftwareCategory, SoftwareType, Tactic, Technique,
    Usage, UsageTarget,
};

/// The pinned ATLAS release.
pub const PINNED_RELEASE: &str = "2026.10";
/// The pinned data format version.
pub const PINNED_FORMAT_VERSION: &str = "6.1.0";
/// SHA-256 (lowercase hex) of the pinned file.
pub const PINNED_SHA256: &str = "ac41ee9f99a47084ba5fdfc77ae83a28687e12390240fffeb37df7914ffe142d";
/// The pinned ATLAS file, compiled in.
pub static PINNED_BYTES: &[u8] = include_bytes!("../../../data/atlas/ATLAS-2026.10.yaml");
/// The curated ID-change map, compiled in.
// The handoff puts this file at data/atlas/id-changes.yaml; it lives in the crate until the
// orchestrator moves it (change this one path when it does).
pub static PINNED_ID_CHANGES: &[u8] = include_bytes!("../../../data/atlas/id-changes.yaml");

/// Inputs larger than this are refused before parsing (ADR 0011, rule 1). The pinned file is 1.1 MB.
const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;

static PINNED: OnceLock<Result<Atlas, AtlasError>> = OnceLock::new();
static PINNED_CHANGES: OnceLock<Result<IdChanges, AtlasError>> = OnceLock::new();

/// The compiled-in release, checksum-verified and parsed once.
pub fn pinned() -> Result<&'static Atlas, &'static AtlasError> {
    PINNED
        .get_or_init(|| parse_verified(PINNED_BYTES, PINNED_SHA256))
        .as_ref()
}

/// The compiled-in ID-change map, validated against [`pinned`], parsed once.
pub fn pinned_id_changes() -> Result<&'static IdChanges, &'static AtlasError> {
    let atlas = pinned()?;
    PINNED_CHANGES
        .get_or_init(|| parse_id_changes(PINNED_ID_CHANGES, atlas))
        .as_ref()
}

/// Parse and validate any 6.1.x release.
pub fn parse(bytes: &[u8]) -> Result<Atlas, AtlasError> {
    let probe: Probe = from_yaml(bytes)?;
    if !is_supported_format(&probe.format_version) {
        return Err(AtlasError::UnsupportedFormat {
            found: probe.format_version.chars().take(64).collect(),
        });
    }
    validate::build(from_yaml(bytes)?, sha256(bytes))
}

/// Like [`parse`], but first require the SHA-256 (lowercase hex) of `bytes` to match.
pub fn parse_verified(bytes: &[u8], expected_sha256_hex: &str) -> Result<Atlas, AtlasError> {
    let actual = hex(&sha256(bytes));
    if !actual.eq_ignore_ascii_case(expected_sha256_hex) {
        return Err(AtlasError::ChecksumMismatch {
            expected: expected_sha256_hex.chars().take(64).collect(),
            actual,
        });
    }
    parse(bytes)
}

/// Parse an ID-change map and validate it against `atlas`.
pub fn parse_id_changes(bytes: &[u8], atlas: &Atlas) -> Result<IdChanges, AtlasError> {
    id_changes::build(from_yaml(bytes)?, atlas)
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Probe {
    format_version: String,
}

fn is_supported_format(v: &str) -> bool {
    v.strip_prefix("6.1.")
        .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Strict YAML settings: no anchors, aliases, merge keys or unknown tags, one document, shallow nesting.
fn from_yaml<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, AtlasError> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(AtlasError::Yaml {
            message: format!("input is {} bytes, limit is {MAX_INPUT_BYTES}", bytes.len()),
        });
    }
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_aliases: 0,
            max_anchors: 0,
            max_documents: 1,
            max_depth: 16,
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
        AtlasError::Yaml {
            message: format!("{message}{at}"),
        }
    })
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
