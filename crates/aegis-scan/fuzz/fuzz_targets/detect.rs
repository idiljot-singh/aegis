//! Part G: bytes to `kind=auto` detection and parsing.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = aegis_scan::parse(data, None);
});
