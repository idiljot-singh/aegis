//! A13: arbitrary bytes split at `\0` into up to eight bundle files, then `validate_bundle`.
//! Seed corpus: the real `rules/` files joined with `\0` in this order.
#![no_main]

use libfuzzer_sys::fuzz_target;

// Load the cached ATLAS and bundle before timing starts (first load is slow under ASan).
fuzz_target!(init: { let _ = (aegis_data::pinned(), aegis_data::pinned_id_changes(), aegis_engine::bundled()); }, |data: &[u8]| {
    let (Ok(atlas), Ok(idc)) = (aegis_data::pinned(), aegis_data::pinned_id_changes()) else {
        return;
    };
    let files: Vec<(String, Vec<u8>)> = data
        .split(|b| *b == 0)
        .take(8)
        .enumerate()
        .map(|(i, part)| {
            let path = match i {
                0 => "rules/ruleset.yaml".to_owned(),
                1 => "rules/vocabulary.yaml".to_owned(),
                2 => "rules/coverage.yaml".to_owned(),
                n => format!("rules/mapping/f{n}.yaml"),
            };
            (path, part.to_vec())
        })
        .collect();
    let _ = aegis_engine::validate_bundle(&files, atlas, idc);
});
