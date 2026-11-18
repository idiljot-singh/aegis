//! A13: bytes to `parse_offline_file`, then `validate_graph` and `assess` for every asset.
//! Seed corpus: `tests/golden/*/input.yaml`.
#![no_main]

use libfuzzer_sys::fuzz_target;

// Load the cached ATLAS and bundle before timing starts (first load is slow under ASan).
fuzz_target!(init: { let _ = (aegis_data::pinned(), aegis_data::pinned_id_changes(), aegis_engine::bundled()); }, |data: &[u8]| {
    let (Ok(atlas), Ok(bundle)) = (aegis_data::pinned(), aegis_engine::bundled()) else {
        return;
    };
    let Ok(file) = aegis_engine::parse_offline_file(data) else {
        return;
    };
    for a in &file.assets {
        let Ok(g) = aegis_engine::offline_graph(&file, &a.id) else {
            continue;
        };
        if let Ok(v) = aegis_engine::validate_graph(g, &bundle.vocabulary) {
            let _ = aegis_engine::assess(&v, bundle, atlas, &Default::default());
        }
    }
});
