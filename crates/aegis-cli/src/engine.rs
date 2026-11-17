//! Rule set info for `migrate`. Must stay identical to `rule_set_info` in `aegis-api/src/engine.rs`
//! (programs may not depend on each other, ADR 0002).

use aegis_db::engine::{RuleSetInfo, SignoffInfo};
use aegis_engine::Bundle;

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
