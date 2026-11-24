#![forbid(unsafe_code)]
//! The AEGIS HTTP API (handoff Part C). One route table ([`ROUTES`]) drives authorisation and the
//! `x-aegis-permission` OpenAPI extension, so the two cannot disagree.

pub mod auth;
pub mod config;
mod data;
pub mod engine;
pub mod error;
pub mod evidence;
mod middleware;
pub mod oidc;
mod ratelimit;
pub mod report;
mod routes;
pub mod schema;

use std::sync::Arc;

use aegis_db::authz::Permission;
use aegis_db::engine::Engine;
use aegis_db::{Db, DbOptions};
use axum::Router;
use axum::http::Method;
use axum::routing::{get, patch, post};
use serde_json::Value;

pub use config::Config;

/// What the API needs from the engine: the `aegis-db` seam plus the two documents only the
/// engine can produce. The program wiring builds this from `aegis_engine::bundled()`.
#[derive(Clone)]
pub struct EngineHandle {
    /// The seam used by `aegis-db` (validation, assessment, rule set info).
    pub engine: Arc<dyn Engine>,
    /// `Vocabulary::to_api()` as JSON.
    pub vocabulary: Value,
    /// Every compiled rule as `{ id, title, status, applies_to, when, techniques, severity,
    /// rationale, references }`, sorted by ID.
    pub rules: Vec<Value>,
}

/// Shared state.
#[derive(Clone)]
pub struct AppState(Arc<Inner>);

/// State contents.
pub struct Inner {
    /// Configuration.
    pub cfg: Config,
    /// Database.
    pub db: Db,
    /// Engine.
    pub eng: EngineHandle,
    /// Identity provider client.
    pub oidc: oidc::Oidc,
    /// Rate limits.
    pub(crate) limiter: ratelimit::Limiter,
    /// Evidence keys (E3).
    pub keys: evidence::Keys,
}

impl std::ops::Deref for AppState {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

/// What a route requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perm {
    /// Nothing.
    Public,
    /// Any valid session or token.
    Authenticated,
    /// A valid session (tokens get 401).
    SessionOnly,
    /// One permission.
    P(Permission),
}

impl Perm {
    /// The `x-aegis-permission` value.
    pub fn as_str(self) -> &'static str {
        match self {
            Perm::Public => "public",
            Perm::Authenticated | Perm::SessionOnly => "authenticated",
            Perm::P(p) => p.as_str(),
        }
    }
}

/// One route of the table.
#[derive(Debug, Clone)]
pub struct Route {
    /// Method.
    pub method: Method,
    /// Template as axum and OpenAPI write it.
    pub path: &'static str,
    /// Requirement.
    pub perm: Perm,
    /// Accepts a JSON body.
    pub body: bool,
}

macro_rules! r {
    ($m:ident $p:literal $perm:expr) => {
        Route {
            method: Method::$m,
            path: $p,
            perm: $perm,
            body: false,
        }
    };
    ($m:ident $p:literal $perm:expr, body) => {
        Route {
            method: Method::$m,
            path: $p,
            perm: $perm,
            body: true,
        }
    };
}

/// Every route (handoff C7), with its permission (C8).
pub fn routes() -> Vec<Route> {
    use Perm::*;
    use Permission as X;
    vec![
        r!(GET "/healthz" Public),
        r!(GET "/readyz" Public),
        r!(GET "/api/v1/auth/login" Public),
        r!(GET "/api/v1/auth/callback" Public),
        r!(GET "/api/v1/auth/tenants" Public),
        r!(POST "/api/v1/auth/select-tenant" Public, body),
        r!(POST "/api/v1/auth/logout" SessionOnly),
        r!(GET "/api/v1/session" Authenticated),
        r!(GET "/api/v1/tenant" Authenticated),
        r!(PATCH "/api/v1/tenant" P(X::TenantConfigure), body),
        r!(GET "/api/v1/members" P(X::MembersManage)),
        r!(PATCH "/api/v1/members/{user_id}" P(X::MembersManage), body),
        r!(DELETE "/api/v1/members/{user_id}" P(X::MembersManage)),
        r!(GET "/api/v1/invitations" P(X::MembersManage)),
        r!(POST "/api/v1/invitations" P(X::MembersManage), body),
        r!(DELETE "/api/v1/invitations/{id}" P(X::MembersManage)),
        r!(GET "/api/v1/tokens" P(X::TokensOwn)),
        r!(POST "/api/v1/tokens" P(X::TokensOwn), body),
        r!(DELETE "/api/v1/tokens/{id}" P(X::TokensOwn)),
        r!(GET "/api/v1/admin/tokens" P(X::TokensManageAll)),
        r!(DELETE "/api/v1/admin/tokens/{id}" P(X::TokensManageAll)),
        r!(GET "/api/v1/vocabulary" P(X::AssetsRead)),
        r!(GET "/api/v1/rule-set" P(X::AssessmentsRead)),
        r!(GET "/api/v1/rule-set/rules" P(X::AssessmentsRead)),
        r!(GET "/api/v1/atlas/releases" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/tactics" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/techniques" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/techniques/{id}" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/mitigations" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/mitigations/{id}" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/case-studies" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/case-studies/{id}" P(X::AtlasRead)),
        r!(GET "/api/v1/atlas/resolve/{id}" P(X::AtlasRead)),
        r!(GET "/api/v1/assets" P(X::AssetsRead)),
        r!(POST "/api/v1/assets" P(X::AssetsWrite), body),
        r!(GET "/api/v1/assets/{id}" P(X::AssetsRead)),
        r!(PATCH "/api/v1/assets/{id}" P(X::AssetsWrite), body),
        r!(DELETE "/api/v1/assets/{id}" P(X::AssetsWrite)),
        r!(PATCH "/api/v1/assets/{id}/attributes" P(X::AssetsWrite), body),
        r!(GET "/api/v1/assets/{id}/links" P(X::AssetsRead)),
        r!(POST "/api/v1/asset-links" P(X::AssetsWrite), body),
        r!(DELETE "/api/v1/asset-links/{id}" P(X::AssetsWrite)),
        r!(POST "/api/v1/assets/{id}/assessments" P(X::AssessmentsRun)),
        r!(GET "/api/v1/assets/{id}/assessments" P(X::AssessmentsRead)),
        r!(GET "/api/v1/assets/{id}/profile" P(X::AssessmentsRead)),
        r!(GET "/api/v1/assessments/{id}" P(X::AssessmentsRead)),
        r!(GET "/api/v1/findings" P(X::AssessmentsRead)),
        r!(GET "/api/v1/snapshots" P(X::AssessmentsRead)),
        r!(GET "/api/v1/audit-log" P(X::AuditRead)),
        // Phase 2 (handoff A2).
        r!(GET "/api/v1/controls" P(X::ControlsRead)),
        r!(GET "/api/v1/controls/{id}" P(X::ControlsRead)),
        r!(POST "/api/v1/controls/{id}/progress" P(X::ControlsImplement), body),
        r!(PATCH "/api/v1/controls/{id}" P(X::ControlsWrite), body),
        r!(GET "/api/v1/controls/{id}/evidence" P(X::ControlsRead)),
        r!(POST "/api/v1/controls/{id}/evidence/link" P(X::ControlsImplement), body),
        r!(POST "/api/v1/controls/{id}/evidence/file" P(X::ControlsImplement), body),
        r!(GET "/api/v1/evidence/{id}/content" P(X::ControlsRead)),
        r!(POST "/api/v1/evidence/{id}/withdraw" P(X::ControlsWrite), body),
        r!(DELETE "/api/v1/evidence/{id}/content" P(X::TenantConfigure)),
        r!(GET "/api/v1/risk-acceptances" P(X::ControlsRead)),
        r!(POST "/api/v1/risk-acceptances" P(X::RiskRequest), body),
        r!(POST "/api/v1/risk-acceptances/{id}/approve" P(X::RiskApprove), body),
        r!(POST "/api/v1/risk-acceptances/{id}/reject" P(X::RiskApprove), body),
        r!(POST "/api/v1/risk-acceptances/{id}/revoke" P(X::RiskRequest), body),
        r!(POST "/api/v1/assets/{id}/attributes/confirm" P(X::AssetsWrite), body),
        r!(GET "/api/v1/assets/{id}/review" P(X::AssessmentsRead)),
        r!(GET "/api/v1/review" P(X::AssessmentsRead)),
        r!(GET "/api/v1/heatmap" P(X::AssessmentsRead)),
        r!(GET "/api/v1/trends" P(X::AssessmentsRead)),
        r!(GET "/api/v1/compare" P(X::AssessmentsRead)),
        r!(GET "/api/v1/crosswalks" P(X::ControlsRead)),
        r!(GET "/api/v1/crosswalks/{id}" P(X::ControlsRead)),
        r!(GET "/api/v1/crosswalks/{id}/coverage" P(X::ControlsRead)),
        r!(GET "/api/v1/reports/organisation.pdf" P(X::ReportsExport)),
        r!(GET "/api/v1/reports/assets/{id}.pdf" P(X::ReportsExport)),
        r!(GET "/api/v1/exports/{kind}.csv" P(X::ReportsExport)),
        r!(GET "/api/v1/exports/navigator-layer.json" P(X::ReportsExport)),
        r!(GET "/api/v1/audit-log/export.csv" P(X::AuditRead)),
        // Phase 2b (handoff Part A).
        r!(POST "/api/v1/imports" P(X::AssetsWrite), body),
        r!(GET "/api/v1/imports" P(X::AssetsRead)),
        r!(GET "/api/v1/imports/{id}" P(X::AssetsRead)),
        r!(POST "/api/v1/imports/{id}/decide" P(X::AssetsWrite), body),
    ]
}

/// The route table's (and OpenAPI's) template for an axum template: the two `{file}` routes
/// stand for `{id}.pdf` and `{kind}.csv`, which the router cannot express.
pub(crate) fn table_path(axum_template: &str) -> &str {
    match axum_template {
        "/api/v1/reports/assets/{file}" => "/api/v1/reports/assets/{id}.pdf",
        "/api/v1/exports/{file}" => "/api/v1/exports/{kind}.csv",
        t => t,
    }
}

/// The route for a method and matched template.
pub fn find_route(method: &Method, path: &str) -> Option<Route> {
    routes()
        .into_iter()
        .find(|r| r.method == *method && r.path == path)
}

/// The axum router with every route and the middleware stack.
pub fn router(state: AppState) -> Router {
    use routes::{
        assets as a, auth_routes as au, catalog as c, controls as co, imports as im, reports as rp,
        review as rv, risk as rk, tenant as t,
    };
    let api = Router::new()
        .route("/healthz", get(au::healthz))
        .route("/readyz", get(au::readyz))
        .route("/api/v1/auth/login", get(au::login))
        .route("/api/v1/auth/callback", get(au::callback))
        .route("/api/v1/auth/tenants", get(au::tenants))
        .route("/api/v1/auth/select-tenant", post(au::select_tenant))
        .route("/api/v1/auth/logout", post(au::logout))
        .route("/api/v1/session", get(au::session))
        .route("/api/v1/tenant", get(t::get_tenant).patch(t::patch_tenant))
        .route("/api/v1/members", get(t::list_members))
        .route(
            "/api/v1/members/{user_id}",
            patch(t::patch_member).delete(t::delete_member),
        )
        .route(
            "/api/v1/invitations",
            get(t::list_invitations).post(t::create_invitation),
        )
        .route(
            "/api/v1/invitations/{id}",
            axum::routing::delete(t::revoke_invitation),
        )
        .route("/api/v1/tokens", get(t::list_tokens).post(t::create_token))
        .route(
            "/api/v1/tokens/{id}",
            axum::routing::delete(t::revoke_token),
        )
        .route("/api/v1/admin/tokens", get(t::list_all_tokens))
        .route(
            "/api/v1/admin/tokens/{id}",
            axum::routing::delete(t::admin_revoke_token),
        )
        .route("/api/v1/audit-log", get(t::audit_log))
        .route("/api/v1/vocabulary", get(c::vocabulary))
        .route("/api/v1/rule-set", get(c::rule_set))
        .route("/api/v1/rule-set/rules", get(c::rules))
        .route("/api/v1/atlas/releases", get(c::releases))
        .route("/api/v1/atlas/tactics", get(c::tactics))
        .route("/api/v1/atlas/techniques", get(c::techniques))
        .route("/api/v1/atlas/techniques/{id}", get(c::technique))
        .route("/api/v1/atlas/mitigations", get(c::mitigations))
        .route("/api/v1/atlas/mitigations/{id}", get(c::mitigation))
        .route("/api/v1/atlas/case-studies", get(c::case_studies))
        .route("/api/v1/atlas/case-studies/{id}", get(c::case_study))
        .route("/api/v1/atlas/resolve/{id}", get(c::resolve))
        .route("/api/v1/assets", get(a::list_assets).post(a::create_asset))
        .route(
            "/api/v1/assets/{id}",
            get(a::get_asset)
                .patch(a::patch_asset)
                .delete(a::delete_asset),
        )
        .route("/api/v1/assets/{id}/attributes", patch(a::patch_attributes))
        .route("/api/v1/assets/{id}/links", get(a::list_links))
        .route("/api/v1/asset-links", post(a::create_link))
        .route(
            "/api/v1/asset-links/{id}",
            axum::routing::delete(a::delete_link),
        )
        .route(
            "/api/v1/assets/{id}/assessments",
            post(a::run_assessment).get(a::list_assessments),
        )
        .route("/api/v1/assets/{id}/profile", get(a::profile))
        .route("/api/v1/assessments/{id}", get(a::get_assessment))
        .route("/api/v1/findings", get(a::findings))
        .route("/api/v1/snapshots", get(a::snapshots))
        .route("/api/v1/controls", get(co::list_controls))
        .route(
            "/api/v1/controls/{id}",
            get(co::get_control).patch(co::patch_control),
        )
        .route("/api/v1/controls/{id}/progress", post(co::progress))
        .route("/api/v1/controls/{id}/evidence", get(co::list_evidence))
        .route("/api/v1/controls/{id}/evidence/link", post(co::add_link))
        .route(
            "/api/v1/controls/{id}/evidence/file",
            post(co::upload_file).layer(axum::extract::DefaultBodyLimit::disable()),
        )
        .route(
            "/api/v1/evidence/{id}/content",
            get(co::download).delete(co::purge),
        )
        .route("/api/v1/evidence/{id}/withdraw", post(co::withdraw))
        .route("/api/v1/risk-acceptances", get(rk::list).post(rk::request))
        .route("/api/v1/risk-acceptances/{id}/approve", post(rk::approve))
        .route("/api/v1/risk-acceptances/{id}/reject", post(rk::reject))
        .route("/api/v1/risk-acceptances/{id}/revoke", post(rk::revoke))
        .route("/api/v1/assets/{id}/attributes/confirm", post(rv::confirm))
        .route("/api/v1/assets/{id}/review", get(rv::asset_review))
        .route("/api/v1/review", get(rv::org_review))
        .route("/api/v1/heatmap", get(rv::heatmap))
        .route("/api/v1/trends", get(rv::trends))
        .route("/api/v1/compare", get(rv::compare))
        .route("/api/v1/crosswalks", get(rv::crosswalks))
        .route("/api/v1/crosswalks/{id}", get(rv::crosswalk))
        .route("/api/v1/crosswalks/{id}/coverage", get(rv::coverage))
        .route(
            "/api/v1/reports/organisation.pdf",
            get(rp::organisation_pdf),
        )
        // matchit 0.8.4 has no suffix parameters: the handlers strip `.pdf` and `.csv`.
        .route("/api/v1/reports/assets/{file}", get(rp::asset_pdf))
        .route("/api/v1/exports/{file}", get(rp::export_csv))
        .route("/api/v1/exports/navigator-layer.json", get(rp::navigator))
        .route("/api/v1/audit-log/export.csv", get(rp::audit_csv))
        .route(
            "/api/v1/imports",
            post(im::create_import)
                .layer(axum::extract::DefaultBodyLimit::disable())
                .get(im::list_imports),
        )
        .route("/api/v1/imports/{id}", get(im::get_import))
        .route("/api/v1/imports/{id}/decide", post(im::decide))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::guard,
        ));
    api.method_not_allowed_fallback(middleware::method_not_allowed)
        .fallback(middleware::fallback)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::outer,
        ))
        .with_state(state)
}

/// Start-up checks C3 2 to 5 and the state. `eng` comes from the program wiring.
pub async fn build(cfg: Config, eng: EngineHandle) -> Result<AppState, String> {
    let atlas = aegis_data::pinned().map_err(|e| format!("pinned ATLAS: {e}"))?;
    let keys = evidence::Keys::parse(&cfg.evidence_keys)?;
    // A6: invalid crosswalk files stop start-up; unsigned ones do not (ADR 0028).
    let cws = aegis_engine::crosswalk::bundled_crosswalks()
        .map_err(|e| format!("bundled crosswalks: {e}"))?;
    // Phase 2b: an invalid catalogue stops start-up; an unsigned one only disables capabilities.
    match aegis_scan::catalogue::bundled() {
        Err(e) => return Err(format!("bundled capability catalogue: {}", e.join("; "))),
        Ok(c) if !c.is_some_and(aegis_scan::Catalogue::signed) => {
            tracing::warn!("capability catalogue is unsigned; imports propose no capabilities");
        }
        Ok(_) => {}
    }
    for c in cws.iter().filter(|c| c.signoff.is_none()) {
        tracing::warn!(crosswalk = %c.id, version = %c.version,
            "crosswalk is unsigned; shown only with AEGIS_ALLOW_UNSIGNED_RULES=true");
    }
    let rs = eng.engine.rule_set();
    let fp = aegis_db::hex(&rs.bundle_sha256);
    if !rs.signed {
        if !cfg.allow_unsigned_rules {
            return Err(format!(
                "rule set {} {} ({fp}) has no sign-off",
                rs.id, rs.version
            ));
        }
        tracing::warn!(rule_set = %rs.id, version = %rs.version, fingerprint = %fp,
            "rule set is unsigned; AEGIS_ALLOW_UNSIGNED_RULES=true (development only)");
    }
    let db = Db::connect(
        &cfg.database_url,
        DbOptions {
            max_connections: cfg.db_max_connections,
            ..DbOptions::default()
        },
    )
    .await
    .map_err(|e| format!("database: {e}"))?;
    let mut g = db
        .begin_global()
        .await
        .map_err(|e| format!("database: {e}"))?;
    let releases = aegis_db::atlas::list_releases(&mut g)
        .await
        .map_err(|e| format!("database: {e}"))?;
    let has_rules = aegis_db::atlas::rule_set_exists(&mut g, &rs.bundle_sha256)
        .await
        .map_err(|e| format!("database: {e}"))?;
    drop(g);
    if !has_rules {
        return Err(format!(
            "the database lacks rule set {} {} ({fp}): run aegis-cli migrate",
            rs.id, rs.version
        ));
    }
    if !releases
        .iter()
        .any(|r| r.release == atlas.release() && r.sha256 == atlas.sha256_hex())
    {
        return Err("the database lacks the pinned ATLAS release: run aegis-cli migrate".into());
    }
    if cfg.oidc_allow_http {
        tracing::warn!("AEGIS_OIDC_ALLOW_HTTP=true (development only)");
    }
    let oidc = oidc::Oidc::new(&cfg).map_err(|e| format!("oidc: {e}"))?;
    let state = AppState(Arc::new(Inner {
        cfg,
        db,
        eng,
        oidc,
        limiter: ratelimit::Limiter::default(),
        keys,
    }));
    let s = state.clone();
    tokio::spawn(async move {
        loop {
            match s.oidc.discover().await {
                Ok(()) => break,
                Err(e) => tracing::warn!(error = %e, "OIDC discovery failed; retrying in 30 s"),
            }
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    });
    Ok(state)
}

/// Serve until Ctrl-C.
pub async fn serve(state: AppState) -> Result<(), String> {
    let listener = tokio::net::TcpListener::bind(state.cfg.listen)
        .await
        .map_err(|e| format!("listen: {e}"))?;
    tracing::info!(addr = %state.cfg.listen, "listening");
    axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
    .map_err(|e| format!("serve: {e}"))
}

/// Install the tracing subscriber (ADR 0013).
pub fn init_logging(filter: &str, json: bool) {
    let f = tracing_subscriber::EnvFilter::try_new(filter)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let b = tracing_subscriber::fmt().with_env_filter(f);
    let _ = if json {
        b.json().try_init()
    } else {
        b.try_init()
    };
}

/// Untrusted text for logs: at most 200 characters, control characters escaped (ADR 0011 rule 8).
pub fn log_safe(s: &str) -> String {
    s.chars()
        .take(200)
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

/// The OpenAPI document with `x-aegis-permission` on every operation, as pretty JSON.
pub fn openapi_json() -> Result<String, String> {
    let doc = <schema::ApiDoc as utoipa::OpenApi>::openapi();
    let mut v = serde_json::to_value(&doc).map_err(|e| e.to_string())?;
    let table = routes();
    let paths = v
        .get_mut("paths")
        .and_then(Value::as_object_mut)
        .ok_or("no paths")?;
    let mut seen = 0usize;
    for (path, item) in paths.iter_mut() {
        let Some(item) = item.as_object_mut() else {
            continue;
        };
        for (m, op) in item.iter_mut() {
            let Ok(method) = m.to_uppercase().parse::<Method>() else {
                continue;
            };
            let Some(route) = table.iter().find(|r| r.method == method && r.path == path) else {
                return Err(format!(
                    "{m} {path} is documented but not in the route table"
                ));
            };
            if let Some(o) = op.as_object_mut() {
                o.insert(
                    "x-aegis-permission".into(),
                    Value::from(route.perm.as_str()),
                );
                let mut extra: Vec<(&str, &str)> = Vec::new();
                if route.perm != Perm::Public {
                    extra.extend([
                        ("401", "`unauthenticated`"),
                        ("403", "`forbidden` or `csrf_failed`"),
                        ("429", "`rate_limited`"),
                        ("500", "`internal`"),
                    ]);
                }
                if route.body {
                    extra.extend([
                        ("413", "`payload_too_large`"),
                        ("415", "`unsupported_media_type`"),
                        ("422", "`validation_failed`"),
                    ]);
                }
                let responses = o
                    .entry("responses")
                    .or_insert_with(|| Value::Object(Default::default()));
                if let Some(r) = responses.as_object_mut() {
                    for (code, desc) in extra {
                        r.entry(code).or_insert_with(|| {
                            serde_json::json!({ "description": desc, "content": { "application/problem+json": {
                                "schema": { "$ref": "#/components/schemas/Problem" } } } })
                        });
                    }
                }
                seen += 1;
            }
        }
    }
    if seen != table.len() {
        return Err(format!(
            "{} routes in the table, {seen} documented",
            table.len()
        ));
    }
    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn openapi_covers_route_table() {
        let s = super::openapi_json().unwrap();
        assert!(s.contains("\"openapi\": \"3.1"));
    }

    #[test]
    fn log_safe_escapes() {
        assert_eq!(super::log_safe("a\nb"), "a\\nb");
        assert_eq!(super::log_safe(&"x".repeat(300)).len(), 200);
    }
}
