//! Shared fixture for the testcontainers suites (handoff B14 setup): PostgreSQL 16, the two roles
//! exactly as `deploy/postgres/init/01-roles.sh` makes them, `migrate` as owner, and tenants A and
//! B each with two users, two assets with attributes, a link, an assessment, a session, a token and
//! audit entries.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::time::Duration;

use aegis_db::assessments::{self, Trigger};
use aegis_db::assets::{self, NewAsset, Source};
use aegis_db::authz::{Role, Scope};
use aegis_db::engine::{ControlStates, Engine, EngineRun, EngineState, FindingRow, RuleSetInfo};
use aegis_db::pre_auth::{Identity, RequestInfo};
use aegis_db::sessions::{self, NewSession};
use aegis_db::tokens::{self, NewToken};
use aegis_db::{Actor, ActorKind, Db, DbOptions, OwnerDb, TenantId, TokenId, UserId};
use aegis_db::{evidence, risk};
use secrecy::SecretString;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, ImageExt};
use uuid::Uuid;

pub const ISSUER: &str = "https://idp.example.test/realms/aegis";
pub const PER_TENANT: &[&str] = &[
    "tenants",
    "users",
    "invitations",
    "sessions",
    "api_tokens",
    "assets",
    "asset_attributes",
    "asset_links",
    "assessments",
    "assessment_findings",
    "assessment_snapshots",
    "audit_log",
    "controls",
    "evidence",
    "evidence_blobs",
    "risk_acceptances",
    "assessment_techniques",
    "import_runs",
    "import_proposals",
];

/// A stand-in for `aegis-engine` (builder A): deterministic, tiny vocabulary, one rule.
pub struct FakeEngine {
    pub bundle: [u8; 32],
}

impl FakeEngine {
    pub fn new() -> Self {
        Self { bundle: [7; 32] }
    }
}

fn sha(v: &Value) -> [u8; 32] {
    Sha256::digest(serde_json::to_vec(v).unwrap_or_default()).into()
}

impl Engine for FakeEngine {
    fn validate_attribute(&self, _t: &str, name: &str, value: &Value) -> Result<Value, String> {
        match (name, value) {
            ("autonomy", Value::String(s)) if s == "autonomous" || s == "supervised" => {
                Ok(value.clone())
            }
            ("data_sensitivity", Value::String(_)) => Ok(value.clone()),
            ("capabilities", Value::Array(a)) => {
                let mut v: Vec<String> = a
                    .iter()
                    .filter_map(|x| x.as_str().map(str::to_owned))
                    .collect();
                v.sort();
                Ok(json!(v))
            }
            _ => Err("unknown attribute or wrong type".into()),
        }
    }
    fn link_allowed(&self, _f: &str, rel: &str, _t: &str) -> bool {
        rel == "uses"
    }
    fn rule_set(&self) -> RuleSetInfo {
        RuleSetInfo {
            bundle_sha256: self.bundle,
            id: "fixture-rules".into(),
            version: "1.0.0-test".into(),
            title: "Fixture rules".into(),
            atlas_release: "2026.10".into(),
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
    fn assess(&self, g: &Value, controls: &ControlStates) -> Result<EngineRun, String> {
        let focus = g["focus"].as_str().ok_or("no focus")?;
        let asset = g["assets"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["id"] == focus))
            .ok_or("focus missing")?;
        let autonomy = asset["attributes"]["autonomy"]["value"].as_str();
        let (status, missing) = match autonomy {
            Some("autonomous") => (Some("applies"), vec![]),
            None => (Some("undetermined"), vec!["autonomy".to_owned()]),
            Some(_) => (None, vec![]),
        };
        let findings: Vec<FindingRow> = status
            .map(|s| FindingRow {
                technique_id: "AML.T0051".into(),
                rule_id: "R-0001".into(),
                status: s.into(),
                severity: "high".into(),
                missing_attributes: missing.clone(),
            })
            .into_iter()
            .collect();
        let applies = u32::from(status == Some("applies"));
        // Best state among the two linked mitigations, as the real engine does (ADR 0017).
        let f = ["AML.M0019", "AML.M0020"]
            .iter()
            .filter_map(|m| controls.get(*m))
            .map(|s| if *s == EngineState::Verified { 1 } else { 2 })
            .min()
            .unwrap_or(4u32);
        let techniques: Vec<Value> = status
            .map(|s| {
                json!({
                    "technique_id": "AML.T0051", "status": s, "severity": "high",
                    "score": { "family": "AML.T0051", "inherent": 40, "f": f, "residual": (40 * f).div_ceil(4),
                               "counted": true, "d_assumed": false },
                    "mitigations": [{ "id": "AML.M0019" }, { "id": "AML.M0020" }],
                })
            })
            .into_iter()
            .collect();
        let output = json!({
            "asset": focus,
            "input": aegis_db::hex(&sha(g)),
            "findings": findings.iter().map(|f| json!([f.technique_id, f.rule_id, f.status])).collect::<Vec<_>>(),
            "techniques": techniques,
            "controls": controls,
        });
        Ok(EngineRun {
            input_sha256: sha(g),
            output_sha256: sha(&output),
            output,
            applies_count: applies,
            undetermined_count: findings.len() as u32 - applies,
            score: 10 * applies,
            potential_score: 10,
            rating: if applies == 1 { "high" } else { "none" }.into(),
            potential_rating: "high".into(),
            findings,
        })
    }
}

#[derive(Debug, Clone)]
pub struct TenantFx {
    pub tenant: TenantId,
    pub admin: UserId,
    pub dev: UserId,
    pub agent: Uuid,
    pub tool: Uuid,
    pub link: Uuid,
    pub assessment: Uuid,
    pub snapshot: Uuid,
    pub control: Uuid,
    pub evidence: Uuid,
    pub acceptance: Uuid,
    pub token: TokenId,
    pub session: Uuid,
    pub invitation: Uuid,
    pub audit: Uuid,
    pub import_run: Uuid,
    pub proposal: Uuid,
}

impl TenantFx {
    pub fn admin_actor(&self) -> Actor {
        Actor {
            kind: ActorKind::User,
            user_id: Some(self.admin),
            token_id: None,
            request_id: Some(Uuid::now_v7()),
            ip: Some("192.0.2.1".parse().unwrap()),
            user_agent: Some("test".into()),
        }
    }
}

pub struct Fx {
    pub _pg: ContainerAsync<Postgres>,
    pub host: String,
    pub port: u16,
    pub superuser: PgPool,
    pub owner_pool: PgPool,
    pub app_pool: PgPool,
    pub owner: OwnerDb,
    pub db: Db,
    pub engine: FakeEngine,
    pub a: TenantFx,
    pub b: TenantFx,
}

impl Fx {
    pub fn url(&self, user: &str, db: &str) -> String {
        format!(
            "postgres://{user}:dev-only@{}:{}/{db}",
            self.host, self.port
        )
    }
    pub fn app_url(&self) -> SecretString {
        self.url("aegis_app", "aegis").into()
    }
    /// A Db with its own pool settings.
    pub async fn db_with(&self, max: u32) -> Db {
        Db::connect(
            &self.app_url(),
            DbOptions {
                max_connections: max,
                acquire_timeout: Duration::from_secs(5),
            },
        )
        .await
        .unwrap()
    }
}

pub async fn identity(email: &str, subject: &str) -> Identity {
    Identity {
        issuer: ISSUER.into(),
        subject: subject.into(),
        email: Some(email.into()),
        email_verified: true,
        display_name: Some(format!("Person {subject}")),
    }
}

pub async fn setup() -> Fx {
    let pg = Postgres::default()
        .with_tag("16-alpine")
        .start()
        .await
        .expect("start postgres 16");
    let host = pg.get_host().await.unwrap().to_string();
    let port = pg.get_host_port_ipv4(5432).await.unwrap();
    let su_url = |db: &str| format!("postgres://postgres:postgres@{host}:{port}/{db}");
    let su0 = PgPool::connect(&su_url("postgres")).await.unwrap();
    // Same statements as deploy/postgres/init/01-roles.sh, with dev-only passwords.
    // One statement at a time: CREATE DATABASE cannot run in the implicit multi-statement transaction.
    for stmt in [
        "CREATE ROLE aegis_owner LOGIN BYPASSRLS PASSWORD 'dev-only'",
        "CREATE ROLE aegis_app LOGIN NOBYPASSRLS NOSUPERUSER NOCREATEDB NOCREATEROLE PASSWORD 'dev-only'",
        "CREATE DATABASE aegis OWNER aegis_owner",
        "REVOKE ALL ON DATABASE aegis FROM PUBLIC",
        "GRANT CONNECT ON DATABASE aegis TO aegis_app",
    ] {
        sqlx::raw_sql(stmt).execute(&su0).await.unwrap();
    }
    su0.close().await;
    let superuser = PgPool::connect(&su_url("aegis")).await.unwrap();
    sqlx::raw_sql(
        "ALTER SCHEMA public OWNER TO aegis_owner;
         REVOKE CREATE ON SCHEMA public FROM PUBLIC;
         GRANT USAGE ON SCHEMA public TO aegis_app;",
    )
    .execute(&superuser)
    .await
    .unwrap();

    let owner_url = format!("postgres://aegis_owner:dev-only@{host}:{port}/aegis");
    let app_url = format!("postgres://aegis_app:dev-only@{host}:{port}/aegis");
    let owner = OwnerDb::connect(&owner_url.clone().into()).await.unwrap();
    let engine = FakeEngine::new();
    let atlas = aegis_data::pinned().expect("pinned ATLAS");
    owner
        .migrate(atlas, Some(&engine.rule_set()))
        .await
        .expect("migrate");
    let owner_pool = PgPool::connect(&owner_url).await.unwrap();
    let app_pool = PgPool::connect(&app_url).await.unwrap();
    let db = Db::connect(&app_url.into(), DbOptions::default())
        .await
        .unwrap();

    let a = seed_tenant(&owner, &db, &engine, "a").await;
    let b = seed_tenant(&owner, &db, &engine, "b").await;
    Fx {
        _pg: pg,
        host,
        port,
        superuser,
        owner_pool,
        app_pool,
        owner,
        db,
        engine,
        a,
        b,
    }
}

async fn seed_tenant(owner: &OwnerDb, db: &Db, engine: &FakeEngine, k: &str) -> TenantFx {
    let admin_email = format!("admin-{k}@example.test");
    let created = owner
        .create_tenant(&format!("Tenant {k}"), &admin_email)
        .await
        .unwrap();
    let pre = db.pre_auth();
    let req = RequestInfo::default();
    assert_eq!(
        pre.accept_invitations(&identity(&admin_email, &format!("admin-{k}")).await, &req)
            .await
            .unwrap(),
        1
    );
    let admin = pre
        .memberships_for_subject(ISSUER, &format!("admin-{k}"))
        .await
        .unwrap()[0]
        .user_id;

    let mut tx = db.begin_tenant(created.tenant_id).await.unwrap();
    let mut fx = TenantFx {
        tenant: created.tenant_id,
        admin,
        dev: admin,
        agent: Uuid::nil(),
        tool: Uuid::nil(),
        link: Uuid::nil(),
        assessment: Uuid::nil(),
        snapshot: Uuid::nil(),
        control: Uuid::nil(),
        evidence: Uuid::nil(),
        acceptance: Uuid::nil(),
        token: TokenId(Uuid::nil()),
        session: Uuid::nil(),
        invitation: created.invitation_id,
        audit: Uuid::nil(),
        import_run: Uuid::nil(),
        proposal: Uuid::nil(),
    };
    let actor = fx.admin_actor();
    let dev_email = format!("dev-{k}@example.test");
    aegis_db::tenancy::create_invitation(&mut tx, &actor, &dev_email, Role::Developer)
        .await
        .unwrap();
    let agent = assets::create_asset(
        &mut tx,
        &actor,
        engine,
        &NewAsset {
            asset_type: "agent".into(),
            name: format!("Agent {k}"),
            description: String::new(),
            owner_user_id: Some(admin),
            tags: vec!["prod".into()],
            attributes: BTreeMap::from([("autonomy".to_owned(), json!("autonomous"))]),
            source: Source::Manual,
        },
    )
    .await
    .unwrap();
    let tool = assets::create_asset(
        &mut tx,
        &actor,
        engine,
        &NewAsset {
            asset_type: "tool".into(),
            name: format!("Tool {k}"),
            description: String::new(),
            owner_user_id: None,
            tags: vec![],
            attributes: BTreeMap::from([("capabilities".to_owned(), json!(["send_message"]))]),
            source: Source::Manual,
        },
    )
    .await
    .unwrap();
    let link = assets::create_link(&mut tx, &actor, engine, agent.id, "uses", tool.id)
        .await
        .unwrap();
    let summary = assessments::run_assessment(&mut tx, engine, agent.id, Trigger::Manual, &actor)
        .await
        .unwrap();
    let control: Uuid =
        sqlx::query_scalar("SELECT id FROM controls WHERE mitigation_id = 'AML.M0020'")
            .fetch_one(tx.raw())
            .await
            .unwrap();
    let ev = evidence::add_file(&mut tx, &actor, control, &sealed(&format!("proof {k}")))
        .await
        .unwrap();
    let acc = risk::request_acceptance(
        &mut tx,
        &actor,
        &risk::NewAcceptance {
            asset_id: agent.id,
            technique_id: "AML.T0051".into(),
            reason: "x".repeat(25),
            expires_on: chrono::Utc::now().date_naive() + chrono::Duration::days(30),
        },
    )
    .await
    .unwrap();
    let (token, _secret) = tokens::create_token(
        &mut tx,
        &actor,
        &NewToken {
            owner: admin,
            owner_role: Role::Admin,
            name: "ci".into(),
            scopes: vec![Scope::AssetsRead],
            expires_in_days: 30,
        },
    )
    .await
    .unwrap();
    let session = sessions::create_session(
        &mut tx,
        &actor,
        &NewSession {
            user_id: admin,
            email: admin_email.clone(),
            display_name: format!("Admin {k}"),
            idle: Duration::from_secs(1800),
            max: Duration::from_secs(43200),
        },
    )
    .await
    .unwrap();
    let import_run = aegis_db::imports::create_import(
        &mut tx,
        &actor,
        &aegis_db::imports::NewRun {
            kind: "mcp_config".into(),
            file_name: ".mcp.json".into(),
            file_sha256: "0".repeat(64),
            file_size: 10,
            target_asset_id: Some(agent.id),
            notes: json!([]),
        },
        &[aegis_db::imports::NewProposal {
            op: "create_asset".into(),
            payload: json!({ "type": "mcp_server", "name": format!("Server {k}"), "description": "" }),
            parent_seq: None,
            notes: json!([]),
        }],
    )
    .await
    .unwrap();
    let proposal: Uuid = sqlx::query_scalar("SELECT id FROM import_proposals WHERE run_id = $1")
        .bind(import_run)
        .fetch_one(tx.raw())
        .await
        .unwrap();
    let (snapshot, audit): (Uuid, Uuid) = sqlx::query_as(
        "SELECT (SELECT id FROM assessment_snapshots LIMIT 1), (SELECT id FROM audit_log LIMIT 1)",
    )
    .fetch_one(tx.raw())
    .await
    .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(
        pre.accept_invitations(&identity(&dev_email, &format!("dev-{k}")).await, &req)
            .await
            .unwrap(),
        1
    );
    fx.dev = pre
        .memberships_for_subject(ISSUER, &format!("dev-{k}"))
        .await
        .unwrap()[0]
        .user_id;
    fx.agent = agent.id;
    fx.tool = tool.id;
    fx.link = link.id;
    fx.assessment = summary.id;
    fx.snapshot = snapshot;
    fx.control = control;
    fx.evidence = ev.id;
    fx.acceptance = acc.id;
    fx.token = token.id;
    fx.session = session.id;
    fx.audit = audit;
    fx.import_run = import_run;
    fx.proposal = proposal;
    fx
}

/// A fake "encrypted" file: the database never decrypts, so any bytes with the right sizes do.
pub fn sealed(title: &str) -> evidence::SealedFile {
    evidence::SealedFile {
        evidence_id: evidence::new_evidence_id(),
        title: title.into(),
        file_name: "proof.pdf".into(),
        content_type: "application/pdf".into(),
        size_bytes: 100,
        sha256: [9; 32],
        key_id: "dev-only".into(),
        nonce: [1; 12],
        ciphertext: vec![2; 116],
    }
}

/// SQLSTATE of a failed query.
pub fn sqlstate<T: std::fmt::Debug>(r: Result<T, sqlx::Error>) -> String {
    match r {
        Err(sqlx::Error::Database(d)) => d.code().map(|c| c.into_owned()).unwrap_or_default(),
        other => panic!("expected a database error, got {other:?}"),
    }
}
