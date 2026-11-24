//! Part G: bytes to the `mcp_config` parser and proposals, with an agent target.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(init: { let _ = aegis_scan::catalogue::bundled(); }, |data: &[u8]| {
    let opts = aegis_scan::Options {
        kind: Some(aegis_scan::Kind::McpConfig),
        target_type: Some("agent"),
        ..Default::default()
    };
    let _ = aegis_scan::scan(data, &opts, aegis_scan::catalogue::bundled().ok().flatten());
});
