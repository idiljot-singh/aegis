//! Part G: bytes to the `tools_list` parser, catalogue matching and proposals.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(init: { let _ = aegis_scan::catalogue::bundled(); }, |data: &[u8]| {
    let opts = aegis_scan::Options {
        kind: Some(aegis_scan::Kind::ToolsList),
        server_name: Some("fuzz"),
        ..Default::default()
    };
    let _ = aegis_scan::scan(data, &opts, aegis_scan::catalogue::bundled().ok().flatten());
});
