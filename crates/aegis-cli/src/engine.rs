//! `aegis_db::engine::Engine` over the compiled-in bundle.

use aegis_db::engine::{Engine, EngineRun, FindingRow, RuleSetInfo, SignoffInfo};
use aegis_engine::{AssetGraphInput, Bundle, ControlStates, FindingStatus, canonical_json};
use serde_json::Value;
use sha2::Digest as _;

/// The engine as `aegis-db` sees it.
pub(crate) struct BundledEngine {
    pub bundle: &'static Bundle,
    pub atlas: &'static aegis_data::Atlas,
}

pub(crate) fn rule_set_info(b: &Bundle) -> RuleSetInfo {
    let mut sha = [0u8; 32];
    for (i, byte) in sha.iter_mut().enumerate() {
        *byte = b
            .fingerprint_hex
            .get(i * 2..i * 2 + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .unwrap_or(0);
    }
    RuleSetInfo {
        bundle_sha256: sha,
        id: b.rules.id().to_owned(),
        version: b.rules.version().to_owned(),
        title: b.rules.title().to_owned(),
        atlas_release: b.rules.atlas_release().to_owned(),
        vocabulary_version: b.vocabulary.version(),
        signed: b.signoff.is_some(),
        engine_version: aegis_engine::ENGINE_VERSION.to_owned(),
        scoring_version: aegis_engine::SCORING_VERSION,
        signoff: b.signoff.as_ref().map(|s| SignoffInfo {
            approved_by: s.approved_by.clone(),
            approved_on: s.approved_on,
            review_sheet: s.review_sheet.clone(),
        }),
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    sha2::Sha256::digest(bytes).into()
}

impl BundledEngine {
    fn graph(&self, input: &Value) -> Result<aegis_engine::ValidatedAssetGraph, String> {
        let g: AssetGraphInput = serde_json::from_value(input.clone())
            .map_err(|_| "input graph does not parse".to_owned())?;
        aegis_engine::validate_graph(g, &self.bundle.vocabulary)
            .map_err(|e| format!("input graph is invalid: {} problems", e.errors.len()))
    }
}

impl Engine for BundledEngine {
    fn validate_attribute(
        &self,
        asset_type: &str,
        name: &str,
        value: &Value,
    ) -> Result<Value, String> {
        self.bundle
            .vocabulary
            .validate_attribute(asset_type, name, value)
            .map_err(|e| e.message)
    }

    fn link_allowed(&self, from_type: &str, rel: &str, to_type: &str) -> bool {
        self.bundle.vocabulary.link_allowed(from_type, rel, to_type)
    }

    fn rule_set(&self) -> RuleSetInfo {
        rule_set_info(self.bundle)
    }

    fn input_sha256(&self, input_graph: &Value) -> Result<[u8; 32], String> {
        Ok(sha256(&canonical_json(self.graph(input_graph)?.input())))
    }

    fn assess(&self, input_graph: &Value) -> Result<EngineRun, String> {
        let g = self.graph(input_graph)?;
        let a = aegis_engine::assess(&g, self.bundle, self.atlas, &ControlStates::new());
        let out = canonical_json(&a);
        let count = |s: FindingStatus| {
            u32::try_from(a.findings.iter().filter(|f| f.status == s).count()).unwrap_or(u32::MAX)
        };
        let status = |s: FindingStatus| match s {
            FindingStatus::Applies => "applies",
            FindingStatus::Undetermined => "undetermined",
        };
        Ok(EngineRun {
            input_sha256: sha256(&canonical_json(g.input())),
            output: serde_json::from_slice(&out).map_err(|_| "output does not parse".to_owned())?,
            output_sha256: sha256(&out),
            applies_count: count(FindingStatus::Applies),
            undetermined_count: count(FindingStatus::Undetermined),
            score: a.score.total,
            potential_score: a.score.potential,
            rating: a.score.rating.as_str().to_owned(),
            potential_rating: a.score.potential_rating.as_str().to_owned(),
            findings: a
                .findings
                .iter()
                .map(|f| FindingRow {
                    technique_id: f.technique_id.clone(),
                    rule_id: f.rule_id.clone(),
                    status: status(f.status).to_owned(),
                    severity: f.severity.as_str().to_owned(),
                    missing_attributes: f.missing_attributes.clone(),
                })
                .collect(),
        })
    }
}
