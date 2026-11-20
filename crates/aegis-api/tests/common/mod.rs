//! Shared fixture for the API suites (handoff C11): PostgreSQL 16 in a container with the two
//! roles, `migrate`, a fake identity provider, a stub engine, the API served in-process on a real
//! socket, a tiny HTTP client, and a capturing `tracing` subscriber for the secrets check.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use aegis_api::{AppState, Config, EngineHandle};
use aegis_db::authz::Role;
use aegis_db::engine::{Engine, EngineRun, FindingRow, RuleSetInfo};
use aegis_db::pre_auth::{Identity, RequestInfo};
use aegis_db::sessions::{self, NewSession};
use aegis_db::{Actor, ActorKind, Db, DbOptions, OwnerDb, TenantId, UserId};
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper_util::rt::TokioIo;
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, ImageExt};
use uuid::Uuid;

pub const PUBLIC: &str = "http://localhost:5173";
pub const CLIENT_ID: &str = "aegis-test";
pub const CLIENT_SECRET: &str = "dev-only-client-secret-7c1f";

// ---------------------------------------------------------------- log capture

#[derive(Clone)]
pub struct LogBuf(pub Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogBuf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn logs() -> &'static LogBuf {
    static L: OnceLock<LogBuf> = OnceLock::new();
    L.get_or_init(|| {
        let buf = LogBuf(Arc::new(Mutex::new(Vec::new())));
        let w = buf.clone();
        let _ = tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::new("trace"))
            .with_writer(move || w.clone())
            .with_ansi(false)
            .try_init();
        buf
    })
}

/// Fails if any secret appears in the captured logs.
pub fn assert_no_secrets(secrets: &[String]) {
    let text = String::from_utf8_lossy(&logs().0.lock().unwrap()).into_owned();
    assert!(text.len() > 1000, "log capture is empty");
    for s in secrets.iter().filter(|s| s.len() >= 8) {
        assert!(!text.contains(s.as_str()), "a secret appears in the logs");
    }
}

// ---------------------------------------------------------------- stub engine

/// A stand-in for `aegis-engine`: accepts every attribute and link, scores by attribute count.
pub struct StubEngine;

fn sha(v: &Value) -> [u8; 32] {
    Sha256::digest(serde_json::to_vec(v).unwrap()).into()
}

impl Engine for StubEngine {
    fn validate_attribute(&self, _t: &str, name: &str, value: &Value) -> Result<Value, String> {
        if name == "bad_attribute" {
            return Err("unknown attribute".into());
        }
        Ok(value.clone())
    }
    fn link_allowed(&self, _f: &str, rel: &str, _t: &str) -> bool {
        rel != "forbidden_rel"
    }
    fn rule_set(&self) -> RuleSetInfo {
        RuleSetInfo {
            bundle_sha256: [9; 32],
            id: "stub-rules".into(),
            version: "1.0.0-test".into(),
            title: "Stub rules".into(),
            atlas_release: aegis_data::PINNED_RELEASE.into(),
            vocabulary_version: 1,
            signed: false,
            engine_version: "0.0.0-test".into(),
            scoring_version: 1,
            signoff: None,
        }
    }
    fn input_sha256(&self, g: &Value) -> Result<[u8; 32], String> {
        Ok(sha(g))
    }
    fn assess(&self, g: &Value, _c: &aegis_db::engine::ControlStates) -> Result<EngineRun, String> {
        let focus = g["focus"].as_str().ok_or("no focus")?;
        let assets = g["assets"].as_array().ok_or("no assets")?;
        let me = assets
            .iter()
            .find(|a| a["id"] == focus)
            .ok_or("focus missing")?;
        let n_attr = me["attributes"].as_object().map_or(0, |o| o.len()) as u32;
        let applies = me["attributes"].get("autonomy").is_some();
        let status = if applies { "applies" } else { "undetermined" };
        let findings = vec![FindingRow {
            technique_id: "AML.T0051".into(),
            rule_id: "R-0001".into(),
            status: status.into(),
            severity: "high".into(),
            missing_attributes: if applies {
                vec![]
            } else {
                vec!["autonomy".into()]
            },
        }];
        let score = n_attr * 10 + assets.len() as u32;
        let output = json!({
            "asset": { "id": focus, "type": me["type"], "name": me["name"] },
            "evaluations": [{ "rule_id": "R-0001", "title": "Stub rule", "result": "true",
                              "evidence": [{ "path": "when", "subject": "self" }] }],
            "findings": [{ "technique_id": "AML.T0051", "rule_id": "R-0001", "status": status,
                           "severity": "high", "rationale": "stub", "references": [],
                           "missing_attributes": findings[0].missing_attributes }],
            "techniques": [{ "technique_id": "AML.T0051", "name": "LLM Prompt Injection",
                             "status": status, "severity": "high", "rule_ids": ["R-0001"],
                             "score": { "family": "AML.T0051", "inherent": 24, "f": 4, "residual": 6,
                                        "counted": true, "d_assumed": false },
                             "mitigations": [] }],
            "questions": [],
            "score": { "total": score, "potential": score + 5, "rating": "high",
                       "potential_rating": "high", "assumptions": [] },
        });
        Ok(EngineRun {
            input_sha256: sha(g),
            output_sha256: sha(&output),
            output,
            applies_count: u32::from(applies),
            undetermined_count: u32::from(!applies),
            score,
            potential_score: score + 5,
            rating: "high".into(),
            potential_rating: "high".into(),
            findings,
        })
    }
}

// ---------------------------------------------------------------- fake identity provider

pub struct Idp {
    pub issuer: String,
    pub kid: String,
    pub key: EncodingKey,
    pub jwk: Jwk,
    /// The ID token the token endpoint returns next.
    pub next: Mutex<Option<String>>,
    pub jwks: Mutex<JwkSet>,
    pub jwks_hits: AtomicUsize,
    pub token_forms: Mutex<Vec<String>>,
}

pub fn es256_key() -> EncodingKey {
    use p256::pkcs8::EncodePrivateKey;
    let mut b = [0u8; 32];
    b.copy_from_slice(&Sha256::digest(Uuid::now_v7().as_bytes()));
    let sk = p256::SecretKey::from_slice(&b).unwrap();
    EncodingKey::from_ec_der(sk.to_pkcs8_der().unwrap().as_bytes())
}

impl Idp {
    pub async fn start() -> Arc<Idp> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let issuer = format!("http://{}", listener.local_addr().unwrap());
        let key = es256_key();
        let kid = "k1".to_owned();
        let mut jwk = Jwk::from_encoding_key(&key, Algorithm::ES256).unwrap();
        jwk.common.key_id = Some(kid.clone());
        let idp = Arc::new(Idp {
            issuer,
            kid,
            key,
            jwks: Mutex::new(JwkSet {
                keys: vec![jwk.clone()],
            }),
            jwk,
            next: Mutex::new(None),
            jwks_hits: AtomicUsize::new(0),
            token_forms: Mutex::new(Vec::new()),
        });
        let i1 = idp.clone();
        let i2 = idp.clone();
        let i3 = idp.clone();
        let app = axum::Router::new()
            .route(
                "/.well-known/openid-configuration",
                axum::routing::get(move || {
                    let iss = i1.issuer.clone();
                    async move {
                        axum::Json(json!({
                            "issuer": iss,
                            "authorization_endpoint": format!("{iss}/auth"),
                            "token_endpoint": format!("{iss}/token"),
                            "jwks_uri": format!("{iss}/jwks"),
                            "end_session_endpoint": format!("{iss}/logout"),
                        }))
                    }
                }),
            )
            .route(
                "/jwks",
                axum::routing::get(move || {
                    i2.jwks_hits.fetch_add(1, Ordering::SeqCst);
                    let set = serde_json::to_value(&*i2.jwks.lock().unwrap()).unwrap();
                    async move { axum::Json(set) }
                }),
            )
            .route(
                "/token",
                axum::routing::post(move |body: String| {
                    i3.token_forms.lock().unwrap().push(body);
                    let t = i3.next.lock().unwrap().take();
                    async move {
                        match t {
                            Some(t) => {
                                axum::Json(json!({ "id_token": t, "access_token": "dev-only-at",
                                                          "token_type": "Bearer" }))
                                .into_response()
                            }
                            None => axum::http::StatusCode::BAD_REQUEST.into_response(),
                        }
                    }
                }),
            );
        tokio::spawn(async move { axum::serve(listener, app).await });
        idp
    }

    /// Default claims for `sub` with `nonce`.
    pub fn claims(&self, sub: &str, email: &str, nonce: &str) -> Value {
        let now = chrono::Utc::now().timestamp();
        json!({ "iss": self.issuer, "sub": sub, "aud": CLIENT_ID, "exp": now + 300, "iat": now,
                "nonce": nonce, "email": email, "email_verified": true, "name": format!("Person {sub}") })
    }

    pub fn sign(&self, claims: &Value) -> String {
        let mut h = Header::new(Algorithm::ES256);
        h.kid = Some(self.kid.clone());
        jsonwebtoken::encode(&h, claims, &self.key).unwrap()
    }
}

use axum::response::IntoResponse;

// ---------------------------------------------------------------- HTTP client

pub struct Resp {
    pub status: u16,
    pub headers: hyper::HeaderMap,
    pub body: Vec<u8>,
}

impl Resp {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
    pub fn code(&self) -> String {
        self.json()["code"].as_str().unwrap_or_default().to_owned()
    }
    pub fn header(&self, k: &str) -> Option<String> {
        self.headers
            .get(k)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    }
    pub fn set_cookies(&self) -> Vec<String> {
        self.headers
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok().map(str::to_owned))
            .collect()
    }
    pub fn cookie(&self, name: &str) -> Option<String> {
        self.set_cookies().iter().find_map(|c| {
            c.split(';')
                .next()?
                .split_once('=')
                .filter(|(k, v)| *k == name && !v.is_empty())
                .map(|(_, v)| v.to_owned())
        })
    }
}

#[derive(Clone, Debug)]
pub struct Session {
    pub cookie: String,
    pub csrf: String,
}

#[derive(Clone, Debug)]
pub enum Cred {
    None,
    Session(Session),
    Token(String),
}

pub struct Req {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
}

static IP: AtomicU32 = AtomicU32::new(1);

impl Req {
    pub fn new(method: &str, path: &str) -> Req {
        let n = IP.fetch_add(1, Ordering::SeqCst);
        Req {
            method: method.into(),
            path: path.into(),
            headers: vec![(
                "x-forwarded-for".into(),
                format!("10.{}.{}.{}", (n >> 16) & 255, (n >> 8) & 255, n & 255),
            )],
            body: None,
        }
    }
    pub fn h(mut self, k: &str, v: &str) -> Req {
        self.headers.retain(|(a, _)| !a.eq_ignore_ascii_case(k));
        self.headers.push((k.into(), v.into()));
        self
    }
    pub fn ip(self, ip: &str) -> Req {
        self.h("x-forwarded-for", ip)
    }
    pub fn json(mut self, v: &Value) -> Req {
        self.body = Some(serde_json::to_vec(v).unwrap());
        self.h("content-type", "application/json")
    }
    pub fn raw(mut self, ct: &str, body: Vec<u8>) -> Req {
        self.body = Some(body);
        self.h("content-type", ct)
    }
    pub fn cred(self, c: &Cred) -> Req {
        match c {
            Cred::None => self,
            Cred::Token(t) => self.h("authorization", &format!("Bearer {t}")),
            Cred::Session(s) => {
                let r = self.h("cookie", &format!("__Host-aegis_session={}", s.cookie));
                if matches!(r.method.as_str(), "POST" | "PATCH" | "PUT" | "DELETE") {
                    r.h("x-csrf-token", &s.csrf).h("origin", PUBLIC)
                } else {
                    r
                }
            }
        }
    }
}

pub async fn send(addr: SocketAddr, r: Req) -> Resp {
    let stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let (mut s, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .unwrap();
    tokio::spawn(conn);
    let mut b = hyper::Request::builder()
        .method(r.method.as_str())
        .uri(&r.path)
        .header("host", "localhost");
    for (k, v) in &r.headers {
        b = b.header(k, v);
    }
    let req = b
        .body(Full::new(Bytes::from(r.body.unwrap_or_default())))
        .unwrap();
    let resp = s.send_request(req).await.unwrap();
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let body = resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    Resp {
        status,
        headers,
        body,
    }
}

// ---------------------------------------------------------------- database and server

pub struct Fx {
    pub pg: ContainerAsync<Postgres>,
    pub owner: OwnerDb,
    pub db: Db,
    pub app_url: String,
    pub idp: Arc<Idp>,
    pub st: AppState,
    pub addr: SocketAddr,
}

pub fn identity(issuer: &str, sub: &str, email: &str) -> Identity {
    Identity {
        issuer: issuer.into(),
        subject: sub.into(),
        email: Some(email.into()),
        email_verified: true,
        display_name: Some(format!("Person {sub}")),
    }
}

pub fn config(app_url: &str, issuer: &str, extra: &[(&str, &str)]) -> Config {
    let mut v: BTreeMap<String, String> = [
        ("AEGIS_EDITION", "saas"),
        ("AEGIS_DATABASE_URL", app_url),
        ("AEGIS_PUBLIC_URL", PUBLIC),
        ("AEGIS_OIDC_ISSUER", issuer),
        ("AEGIS_OIDC_CLIENT_ID", CLIENT_ID),
        ("AEGIS_OIDC_CLIENT_SECRET", CLIENT_SECRET),
        ("AEGIS_OIDC_ALLOW_HTTP", "true"),
        ("AEGIS_ALLOW_UNSIGNED_RULES", "true"),
        ("AEGIS_TRUSTED_PROXIES", "127.0.0.1/32"),
        ("AEGIS_WEB_DIR", "tests/web"),
        (
            "AEGIS_EVIDENCE_KEYS",
            "dev-only:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
        ),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    for (k, val) in extra {
        v.insert(k.to_string(), val.to_string());
    }
    Config::from_lookup(|k| v.get(k).cloned()).unwrap()
}

pub fn engine_handle() -> EngineHandle {
    EngineHandle {
        engine: Arc::new(StubEngine),
        vocabulary: json!({ "version": 1, "asset_types": [], "links": [], "value_sets": {}, "attributes": [] }),
        rules: (1..=3)
            .map(|i| {
                json!({ "id": format!("R-000{i}"), "title": format!("Rule {i}"), "status": "active",
                              "applies_to": ["agent"], "when": {}, "techniques": ["AML.T0051"],
                              "severity": "high", "rationale": "stub", "references": [] })
            })
            .collect(),
    }
}

pub async fn setup() -> Fx {
    setup_with(engine_handle()).await
}

/// [`setup`] with a chosen engine (the exit test uses the real one).
pub async fn setup_with(eng: EngineHandle) -> Fx {
    logs();
    let pg = Postgres::default()
        .with_tag("16-alpine")
        .start()
        .await
        .expect("start postgres 16");
    let host = pg.get_host().await.unwrap().to_string();
    let port = pg.get_host_port_ipv4(5432).await.unwrap();
    // Same statements as deploy/postgres/init/01-roles.sh, dev-only passwords. aegis-api may not
    // depend on sqlx (deny.toml), so the superuser steps go through psql in the container.
    for stmt in [
        "CREATE ROLE aegis_owner LOGIN BYPASSRLS PASSWORD 'dev-only'",
        "CREATE ROLE aegis_app LOGIN NOBYPASSRLS NOSUPERUSER NOCREATEDB NOCREATEROLE PASSWORD 'dev-only'",
        "CREATE DATABASE aegis OWNER aegis_owner",
        "REVOKE ALL ON DATABASE aegis FROM PUBLIC",
        "GRANT CONNECT ON DATABASE aegis TO aegis_app",
    ] {
        psql(&pg, "postgres", stmt).await;
    }
    for stmt in [
        "ALTER SCHEMA public OWNER TO aegis_owner",
        "REVOKE CREATE ON SCHEMA public FROM PUBLIC",
        "GRANT USAGE ON SCHEMA public TO aegis_app",
    ] {
        psql(&pg, "aegis", stmt).await;
    }
    let owner_url = format!("postgres://aegis_owner:dev-only@{host}:{port}/aegis");
    let app_url = format!("postgres://aegis_app:dev-only@{host}:{port}/aegis");
    let owner = OwnerDb::connect(&owner_url.into()).await.unwrap();
    owner
        .migrate(aegis_data::pinned().unwrap(), Some(&eng.engine.rule_set()))
        .await
        .expect("migrate");
    let db = Db::connect(&app_url.clone().into(), DbOptions::default())
        .await
        .unwrap();
    let idp = Idp::start().await;
    let (st, addr) = start_api(config(&app_url, &idp.issuer, &[]), eng).await;
    Fx {
        pg,
        owner,
        db,
        app_url,
        idp,
        st,
        addr,
    }
}

/// One value from SQL run as the superuser (rows hidden from aegis_app by RLS).
pub async fn sql(pg: &ContainerAsync<Postgres>, q: &str) -> String {
    use testcontainers_modules::testcontainers::core::ExecCommand;
    let mut r = pg
        .exec(ExecCommand::new([
            "psql", "-tA", "-U", "postgres", "-d", "aegis", "-c", q,
        ]))
        .await
        .unwrap();
    String::from_utf8_lossy(&r.stdout_to_vec().await.unwrap())
        .trim()
        .to_owned()
}

async fn psql(pg: &ContainerAsync<Postgres>, db: &str, sql: &str) {
    use testcontainers_modules::testcontainers::core::ExecCommand;
    let mut r = pg
        .exec(ExecCommand::new([
            "psql",
            "-v",
            "ON_ERROR_STOP=1",
            "-U",
            "postgres",
            "-d",
            db,
            "-c",
            sql,
        ]))
        .await
        .unwrap();
    let _ = r.stdout_to_vec().await;
    assert_eq!(r.exit_code().await.unwrap(), Some(0), "psql failed");
}

/// Build and serve the API on a free port; waits until OIDC discovery succeeded.
pub async fn start_api(cfg: Config, eng: EngineHandle) -> (AppState, SocketAddr) {
    let st = aegis_api::build(cfg, eng).await.unwrap();
    for _ in 0..100 {
        if st.oidc.ready() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(st.oidc.ready(), "OIDC discovery did not succeed");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = aegis_api::router(st.clone()).into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, app).await });
    (st, addr)
}

// ---------------------------------------------------------------- tenants and people

pub struct Person {
    pub user: UserId,
    pub sub: String,
    pub email: String,
}

pub struct Tenant {
    pub id: TenantId,
    pub admin: Person,
}

impl Fx {
    pub async fn send(&self, r: Req) -> Resp {
        send(self.addr, r).await
    }

    /// A tenant with an admin who accepted the invitation.
    pub async fn tenant(&self, k: &str) -> Tenant {
        let email = format!("admin-{k}@example.test");
        let t = self
            .owner
            .create_tenant(&format!("Tenant {k}"), &email)
            .await
            .unwrap();
        let sub = format!("admin-{k}");
        let user = self.accept(&sub, &email, t.tenant_id).await;
        Tenant {
            id: t.tenant_id,
            admin: Person { user, sub, email },
        }
    }

    /// Accept open invitations for `email` and return the membership in `tenant`.
    pub async fn accept(&self, sub: &str, email: &str, tenant: TenantId) -> UserId {
        let pre = self.db.pre_auth();
        pre.accept_invitations(
            &identity(&self.idp.issuer, sub, email),
            &RequestInfo::default(),
        )
        .await
        .unwrap();
        pre.memberships_for_subject(&self.idp.issuer, sub)
            .await
            .unwrap()
            .into_iter()
            .find(|m| m.tenant_id == tenant)
            .expect("membership")
            .user_id
    }

    /// Invite and accept a member with `role`.
    pub async fn member(&self, t: &Tenant, k: &str, role: Role) -> Person {
        let email = format!("{k}@example.test");
        let mut tx = self.db.begin_tenant(t.id).await.unwrap();
        aegis_db::tenancy::create_invitation(&mut tx, &actor(t.admin.user), &email, role)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        let sub = k.to_owned();
        let user = self.accept(&sub, &email, t.id).await;
        Person { user, sub, email }
    }

    /// A session through the same operation the callback uses.
    pub async fn session(&self, t: TenantId, p: &Person) -> Session {
        let mut tx = self.db.begin_tenant(t).await.unwrap();
        let s = sessions::create_session(
            &mut tx,
            &actor(p.user),
            &NewSession {
                user_id: p.user,
                email: p.email.clone(),
                display_name: p.sub.clone(),
                idle: Duration::from_secs(1800),
                max: Duration::from_secs(3600),
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        Session {
            cookie: s.cookie_value.expose_secret().to_owned(),
            csrf: s.csrf_token.expose_secret().to_owned(),
        }
    }

    /// An API token through `POST /tokens`.
    pub async fn token(&self, s: &Session, scopes: &[&str]) -> String {
        let r = self
            .send(
                Req::new("POST", "/api/v1/tokens")
                    .cred(&Cred::Session(s.clone()))
                    .json(&json!({ "name": "t", "scopes": scopes })),
            )
            .await;
        assert_eq!(r.status, 201, "{}", String::from_utf8_lossy(&r.body));
        r.json()["secret"].as_str().unwrap().to_owned()
    }
}

pub fn actor(user: UserId) -> Actor {
    Actor {
        kind: ActorKind::User,
        user_id: Some(user),
        token_id: None,
        request_id: None,
        ip: None,
        user_agent: None,
    }
}

/// Count audit rows with `action` (empty: all) in a tenant.
pub async fn audit_count(db: &Db, t: TenantId, action: &str) -> usize {
    let mut tx = db.begin_tenant(t).await.unwrap();
    let mut n = 0;
    let mut after = None;
    loop {
        let p = aegis_db::audit::list(
            &mut tx,
            &aegis_db::audit::AuditFilter {
                action: (!action.is_empty()).then(|| action.into()),
                ..Default::default()
            },
            aegis_db::PageReq { limit: 200, after },
        )
        .await
        .unwrap();
        n += p.items.len();
        match p.next {
            Some(x) => after = Some(x),
            None => return n,
        }
    }
}

pub fn uuid() -> Uuid {
    Uuid::now_v7()
}
