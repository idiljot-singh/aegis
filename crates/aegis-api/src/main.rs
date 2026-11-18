#![forbid(unsafe_code)]
//! `aegis-api serve` and `aegis-api openapi` (handoff C1).

use std::io::Write as _;
use std::process::ExitCode;

fn fail(msg: &str) -> ExitCode {
    let _ = writeln!(std::io::stderr(), "aegis-api: {msg}");
    ExitCode::FAILURE
}

#[tokio::main]
async fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("openapi") => match aegis_api::openapi_json() {
            Ok(s) => match writeln!(std::io::stdout(), "{s}") {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(&e.to_string()),
            },
            Err(e) => fail(&e),
        },
        Some("serve") => {
            let cfg = match aegis_api::Config::from_env() {
                Ok(c) => c,
                Err(e) => return fail(&e),
            };
            aegis_api::init_logging(&cfg.log, cfg.log_json);
            let eng = match aegis_api::engine::handle() {
                Ok(e) => e,
                Err(e) => return fail(&e),
            };
            let st = match aegis_api::build(cfg, eng).await {
                Ok(s) => s,
                Err(e) => return fail(&e),
            };
            match aegis_api::serve(st).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(&e),
            }
        }
        _ => fail("usage: aegis-api serve | aegis-api openapi"),
    }
}
