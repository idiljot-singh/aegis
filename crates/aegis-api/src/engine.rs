//! `aegis_db::engine::Engine` over the compiled-in bundle.
//!
//! ponytail: `rule_set_info` is duplicated in `aegis-cli/src/engine.rs` because programs may not
//! depend on each other (ADR 0002). Keep the two identical; move both into a shared library crate
//! when a third program (MCP server, worker) needs them.

use aegis_db::engine::{Engine, EngineRun, EngineState, FindingRow, RuleSetInfo, SignoffInfo};
use aegis_engine::{
    AssetGraphInput, Bundle, ControlState, ControlStates, FindingStatus, canonical_json,
};
use serde_json::Value;
use sha2::Digest as _;

/// The engine as `aegis-db` sees it.
pub struct BundledEngine {
    bundle: &'static Bundle,
    atlas: &'static aegis_data::Atlas,
}

fn rule_set_info(b: &Bundle) -> RuleSetInfo {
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

    fn assess(
        &self,
        input_graph: &Value,
        controls: &aegis_db::engine::ControlStates,
    ) -> Result<EngineRun, String> {
        let g = self.graph(input_graph)?;
        let states: ControlStates = controls
            .iter()
            .map(|(m, s)| {
                let s = match s {
                    EngineState::Implemented => ControlState::Implemented,
                    EngineState::Verified => ControlState::Verified,
                };
                (m.clone(), s)
            })
            .collect();
        let a = aegis_engine::assess(&g, self.bundle, self.atlas, &states);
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

/// The compiled-in, validated engine with the vocabulary and active rules as JSON (handoff C1).
/// `when` is passed through as authored in the mapping files.
pub fn handle() -> Result<crate::EngineHandle, String> {
    let bundle = aegis_engine::bundled().map_err(|e| format!("rule bundle invalid: {e:?}"))?;
    let atlas = aegis_data::pinned().map_err(|e| format!("ATLAS data invalid: {e}"))?;
    let active: std::collections::BTreeSet<&str> =
        bundle.rules.rules().iter().map(|r| r.id.as_str()).collect();
    let mut rules = Vec::new();
    for (path, bytes) in aegis_engine::bundled_files() {
        if !path.starts_with("rules/mapping/") {
            continue;
        }
        let text = String::from_utf8(bytes).map_err(|_| format!("{path} is not UTF-8"))?;
        let raw: Vec<Value> =
            serde_saphyr::from_str(&text).map_err(|e| format!("{path} does not parse: {e}"))?;
        for r in raw {
            let id = r.get("id").and_then(Value::as_str).unwrap_or_default();
            if !active.contains(id) {
                continue;
            }
            let field = |k: &str| r.get(k).cloned().unwrap_or(Value::Null);
            rules.push(serde_json::json!({
                "id": id, "title": field("title"), "status": "active",
                "applies_to": field("applies_to"), "when": field("when"),
                "techniques": field("techniques"), "severity": field("severity"),
                "rationale": field("rationale"),
                "references": r.get("references").cloned().unwrap_or(Value::Array(vec![])),
            }));
        }
    }
    rules.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    if rules.len() != active.len() {
        return Err(format!(
            "found {} of {} active rules in the mapping files",
            rules.len(),
            active.len()
        ));
    }
    Ok(crate::EngineHandle {
        engine: std::sync::Arc::new(BundledEngine { bundle, atlas }),
        vocabulary: serde_json::to_value(bundle.vocabulary.to_api())
            .map_err(|e| format!("vocabulary does not serialise: {e}"))?,
        rules,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_handle_has_every_active_rule_and_is_signed() {
        let h = match super::handle() {
            Ok(h) => h,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(h.rules.len(), 97);
        assert!(h.rules.iter().all(|r| r["when"].is_object()));
        assert!(h.engine.rule_set().signed);
        assert_eq!(
            h.vocabulary["attributes"].as_object().map(|a| a.len()),
            Some(48)
        );
    }
}
