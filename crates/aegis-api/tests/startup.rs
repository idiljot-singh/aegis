//! Start-up refusals (handoff C3 steps 2 to 4): each failing check stops `build`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

async fn refusal(cfg: aegis_api::Config, eng: aegis_api::EngineHandle) -> String {
    match aegis_api::build(cfg, eng).await {
        Ok(_) => panic!("build should refuse"),
        Err(e) => e,
    }
}

#[tokio::test]
async fn startup_refusals() {
    // The fixture migrated with the stub's (unsigned) rule set.
    let fx = common::setup().await;
    let cfg = |url: &str, extra: &[(&str, &str)]| common::config(url, &fx.idp.issuer, extra);

    // C3 2: unsigned rules without the development switch.
    let e = refusal(
        cfg(&fx.app_url, &[("AEGIS_ALLOW_UNSIGNED_RULES", "false")]),
        common::engine_handle(),
    )
    .await;
    assert!(e.contains("has no sign-off"), "{e}");

    // C3 3: the owner role (BYPASSRLS) is refused as the API's database role.
    let owner_url = fx.app_url.replace("aegis_app:", "aegis_owner:");
    let e = refusal(cfg(&owner_url, &[]), common::engine_handle()).await;
    assert!(e.starts_with("database:"), "{e}");

    // C3 4: the compiled (signed) rule set is not in the database.
    let e = refusal(cfg(&fx.app_url, &[]), aegis_api::engine::handle().unwrap()).await;
    assert!(e.contains("run aegis-cli migrate"), "{e}");
}
