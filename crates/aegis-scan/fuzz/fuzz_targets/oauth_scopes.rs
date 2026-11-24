//! Part G: bytes to the `oauth_scopes` parser and proposals.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(init: { let _ = aegis_scan::catalogue::bundled(); }, |data: &[u8]| {
    let opts = aegis_scan::Options {
        kind: Some(aegis_scan::Kind::OauthScopes),
        target_type: Some("mcp_server"),
        provider: Some("microsoft"),
        ..Default::default()
    };
    let _ = aegis_scan::scan(data, &opts, aegis_scan::catalogue::bundled().ok().flatten());
});
