//! X7: arbitrary bytes through `validate_crosswalk`. Seed corpus: the real `crosswalks/*.yaml`.
#![no_main]

use libfuzzer_sys::fuzz_target;

// Load the cached ATLAS before timing starts (first load is slow under ASan).
fuzz_target!(init: { let _ = (aegis_data::pinned(), aegis_data::pinned_id_changes()); }, |data: &[u8]| {
    let (Ok(atlas), Ok(idc)) = (aegis_data::pinned(), aegis_data::pinned_id_changes()) else {
        return;
    };
    let _ = aegis_engine::crosswalk::validate_crosswalk("crosswalks/fuzz.yaml", data, atlas, idc);
});
