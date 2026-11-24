//! B14 tests 11 and 12, plus `migrate`, purge and login attempts (B12, B13).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeMap;
use std::time::Duration;

use aegis_db::assessments::{self, Trigger};
use aegis_db::assets::{self, AssetPatch, NewAsset, Source};
use aegis_db::authz::{Role, Scope};
use aegis_db::engine::{Engine, SignoffInfo};
use aegis_db::pre_auth::NewLoginAttempt;
use aegis_db::sessions::{self, NewSession};
use aegis_db::tokens::{self, NewToken};
use aegis_db::{DbError, PageReq, TenantTx, tenancy};
use common::setup;
use serde_json::json;

async fn audit_count(tx: &mut TenantTx<'_>) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(tx.raw())
        .await
        .unwrap()
}

async fn last_actions(tx: &mut TenantTx<'_>, n: i64) -> Vec<String> {
    sqlx::query_scalar("SELECT action FROM audit_log ORDER BY id DESC LIMIT $1")
        .bind(n)
        .fetch_all(tx.raw())
        .await
        .unwrap()
}

/// Run one operation and check it wrote exactly one audit row with `action`.
macro_rules! audited {
    ($tx:expr, $action:expr, $op:expr) => {{
        let before = audit_count($tx).await;
        let out = $op.await.unwrap();
        let after = audit_count($tx).await;
        assert_eq!(
            after - before,
            1,
            "{} wrote {} audit rows",
            $action,
            after - before
        );
        assert_eq!(last_actions($tx, 1).await, vec![$action.to_owned()]);
        out
    }};
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t11_every_write_is_audited_once_and_rolls_back_with_it() {
    let fx = setup().await;
    let e = &fx.engine;
    let actor = fx.a.admin_actor();
    let total_before: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();

    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let t = &mut tx;
    audited!(
        t,
        "tenant.update",
        tenancy::update_tenant(t, &actor, "Renamed")
    );
    let inv = audited!(
        t,
        "member.invite",
        tenancy::create_invitation(t, &actor, "new@example.test", Role::Auditor)
    );
    audited!(
        t,
        "member.invite_revoke",
        tenancy::revoke_invitation(t, &actor, inv.id)
    );
    audited!(
        t,
        "member.role_change",
        tenancy::change_role(t, &actor, fx.a.dev, Role::SecurityAnalyst)
    );
    let (tok, secret) = audited!(
        t,
        "token.create",
        tokens::create_token(
            t,
            &actor,
            &NewToken {
                owner: fx.a.admin,
                owner_role: Role::Admin,
                name: "x".into(),
                scopes: vec![Scope::AssetsWrite],
                expires_in_days: 1,
            },
        )
    );
    assert!(secrecy::ExposeSecret::expose_secret(&secret).starts_with("aegis_pat_"));
    assert_eq!(secrecy::ExposeSecret::expose_secret(&secret).len(), 53);
    audited!(
        t,
        "token.revoke",
        tokens::revoke_token(t, &actor, tok.id, Some(fx.a.admin))
    );
    let asset = audited!(
        t,
        "asset.create",
        assets::create_asset(
            t,
            &actor,
            e,
            &NewAsset {
                asset_type: "tool".into(),
                name: "New tool".into(),
                description: String::new(),
                owner_user_id: None,
                tags: vec![],
                attributes: BTreeMap::new(),
                source: Source::Api,
            },
        )
    );
    audited!(
        t,
        "asset.update",
        assets::update_asset(
            t,
            &actor,
            asset.id,
            &AssetPatch {
                name: Some("Renamed tool".into()),
                ..Default::default()
            }
        )
    );
    let changes = BTreeMap::from([("capabilities".to_owned(), Some(json!(["b", "a"])))]);
    let updated = audited!(
        t,
        "asset.update",
        assets::set_attributes(t, &actor, e, asset.id, &changes, Source::Api)
    );
    assert_eq!(updated.attributes[0].value, json!(["a", "b"]));
    let link = audited!(
        t,
        "asset_link.create",
        assets::create_link(t, &actor, e, fx.a.agent, "uses", asset.id)
    );
    audited!(
        t,
        "asset_link.delete",
        assets::delete_link(t, &actor, link.id)
    );
    audited!(
        t,
        "assessment.run",
        assessments::run_assessment(t, e, fx.a.agent, Trigger::Api, &actor)
    );
    audited!(t, "asset.delete", assets::delete_asset(t, &actor, asset.id));
    let s = audited!(
        t,
        "auth.login",
        sessions::create_session(
            t,
            &actor,
            &NewSession {
                user_id: fx.a.admin,
                email: "admin-a@example.test".into(),
                display_name: "A".into(),
                idle: Duration::from_secs(60),
                max: Duration::from_secs(600),
            },
        )
    );
    audited!(t, "auth.logout", sessions::delete_session(t, &actor, s.id));
    audited!(
        t,
        "member.remove",
        tenancy::remove_member(t, &actor, fx.a.dev)
    );
    // Untouched values write nothing.
    let n = audit_count(t).await;
    tenancy::change_role(t, &actor, fx.a.admin, Role::Admin)
        .await
        .unwrap();
    assets::set_attributes(t, &actor, e, fx.a.tool, &BTreeMap::new(), Source::Api)
        .await
        .unwrap();
    assert_eq!(audit_count(t).await, n);
    drop(tx); // roll back

    let total_after: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(total_after, total_before);

    // authz.denied goes in its own transaction.
    aegis_db::audit::record_denied(
        &fx.db,
        fx.a.tenant,
        &actor,
        None,
        json!({ "reason": "csrf" }),
    )
    .await
    .unwrap();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let page = aegis_db::audit::list(
        &mut tx,
        &aegis_db::audit::AuditFilter {
            action: Some("authz.denied".into()),
            ..Default::default()
        },
        PageReq::default(),
    )
    .await
    .unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].outcome, "denied");
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t11_last_admin_guard_under_concurrent_demotions() {
    let fx = setup().await;
    let actor = fx.a.admin_actor();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    tenancy::change_role(&mut tx, &actor, fx.a.dev, Role::Admin)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let mut tx1 = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    tenancy::change_role(&mut tx1, &actor, fx.a.admin, Role::Developer)
        .await
        .unwrap();
    let db2 = fx.db.clone();
    let (tenant, dev, actor2) = (fx.a.tenant, fx.a.dev, actor.clone());
    let second = tokio::spawn(async move {
        let mut tx2 = db2.begin_tenant(tenant).await.unwrap();
        let r = tenancy::change_role(&mut tx2, &actor2, dev, Role::Developer).await;
        if r.is_ok() {
            tx2.commit().await.unwrap();
        }
        r.map(|_| ())
    });
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !second.is_finished(),
        "second demotion must wait for the first one's lock"
    );
    tx1.commit().await.unwrap();
    let r = second.await.unwrap();
    assert!(matches!(r, Err(DbError::Conflict("last_admin"))), "{r:?}");
    let admins: i64 =
        sqlx::query_scalar("SELECT count(*) FROM users WHERE tenant_id = $1 AND role = 'admin'")
            .bind(fx.a.tenant)
            .fetch_one(&fx.owner_pool)
            .await
            .unwrap();
    assert_eq!(admins, 1);

    // Removing the last admin is refused too.
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let r = tenancy::remove_member(&mut tx, &actor, fx.a.dev).await;
    assert!(matches!(r, Err(DbError::Conflict("last_admin"))));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t12_assessment_storage_reproduces_and_profile_goes_stale() {
    let fx = setup().await;
    let e = &fx.engine;
    let actor = fx.a.admin_actor();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();

    let stored = assessments::get_assessment(&mut tx, fx.a.assessment)
        .await
        .unwrap();
    let states = serde_json::from_value(stored.control_states.clone()).unwrap();
    let rerun = e.assess(&stored.input_graph, &states).unwrap();
    assert_eq!(aegis_db::hex(&rerun.output_sha256), stored.output_sha256);
    assert_eq!(aegis_db::hex(&rerun.input_sha256), stored.input_sha256);
    // The stored graph is the two-step outgoing neighbourhood.
    assert_eq!(stored.input_graph["assets"].as_array().unwrap().len(), 2);
    assert_eq!(stored.input_graph["links"].as_array().unwrap().len(), 1);

    let p = assessments::get_profile(&mut tx, e, fx.a.agent)
        .await
        .unwrap();
    assert!(p.is_current, "{:?}", p.stale_reasons);
    let changes = BTreeMap::from([("capabilities".to_owned(), Some(json!(["read_files"])))]);
    assets::set_attributes(&mut tx, &actor, e, fx.a.tool, &changes, Source::Manual)
        .await
        .unwrap();
    let p = assessments::get_profile(&mut tx, e, fx.a.agent)
        .await
        .unwrap();
    assert!(!p.is_current);
    assert_eq!(p.stale_reasons, vec!["inputs_changed"]);

    let other = common::FakeEngine { bundle: [9; 32] };
    let p = assessments::get_profile(&mut tx, &other, fx.a.agent)
        .await
        .unwrap();
    assert_eq!(p.stale_reasons, vec!["rules_changed", "inputs_changed"]);

    // Not assessed yet.
    let r = assessments::get_profile(&mut tx, e, fx.a.tool).await;
    assert!(matches!(r, Err(DbError::NotAssessed)));

    // Snapshot counts and the findings list.
    assessments::run_assessment(&mut tx, e, fx.a.agent, Trigger::Manual, &actor)
        .await
        .unwrap();
    let snaps = assessments::list_snapshots(&mut tx, None, None, PageReq::default())
        .await
        .unwrap();
    assert_eq!(snaps.items.len(), 2);
    let s = &snaps.items[0];
    assert_eq!(
        (s.assets_total, s.assets_assessed, s.assets_on_old_rules),
        (2, 1, 0)
    );
    assert_eq!(
        s.technique_counts,
        json!({ "AML.T0051": { "applies": 1, "undetermined": 0 } })
    );
    assert_eq!(s.rating_counts["high"], json!(1));
    let (findings, next) = assessments::list_findings(&mut tx, &Default::default(), 50, None)
        .await
        .unwrap();
    assert_eq!(findings.len(), 1);
    assert!(next.is_none());
    let hist = assessments::list_assessments(
        &mut tx,
        fx.a.agent,
        PageReq {
            limit: 1,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(hist.items.len(), 1);
    let hist2 = assessments::list_assessments(
        &mut tx,
        fx.a.agent,
        PageReq {
            limit: 1,
            after: hist.next,
        },
    )
    .await
    .unwrap();
    assert_eq!(hist2.items.len(), 1);
    assert_ne!(hist.items[0].id, hist2.items[0].id);
    assert!(hist2.next.is_none());

    // A deleted asset keeps its assessments readable by ID only.
    assets::delete_asset(&mut tx, &actor, fx.a.agent)
        .await
        .unwrap();
    assert!(
        assessments::get_assessment(&mut tx, fx.a.assessment)
            .await
            .is_ok()
    );
    assert!(matches!(
        assessments::get_profile(&mut tx, e, fx.a.agent).await,
        Err(DbError::NotFound)
    ));
    let links: i64 = sqlx::query_scalar("SELECT count(*) FROM asset_links")
        .fetch_one(tx.raw())
        .await
        .unwrap();
    assert_eq!(links, 0);
}

#[tokio::test]
#[ignore = "needs docker"]
async fn migrate_is_idempotent_and_refuses_conflicts() {
    let fx = setup().await;
    let atlas = aegis_data::pinned().unwrap();
    let mut rs = fx.engine.rule_set();
    let r = fx.owner.migrate(atlas, Some(&rs)).await.unwrap();
    assert!(!r.atlas_loaded && !r.rule_set_loaded && !r.signoff_loaded);
    assert_eq!(r.migrations_applied, 13);
    let counts: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM atlas_tactics), (SELECT count(*) FROM atlas_techniques),
                (SELECT count(*) FROM atlas_mitigations), (SELECT count(*) FROM atlas_mitigation_links),
                (SELECT count(*) FROM atlas_case_studies)",
    )
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    let c = atlas.counts();
    assert_eq!(
        counts,
        (
            c.tactics as i64,
            c.techniques as i64,
            c.mitigations as i64,
            atlas.mitigation_links().len() as i64,
            c.case_studies as i64
        )
    );

    // Signed: the sign-off is stored once; a different fingerprint under the same version fails.
    rs.signoff = Some(SignoffInfo {
        approved_by: "Owner".into(),
        approved_on: chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(),
        review_sheet: "docs/methodology/review-sheets/x.md".into(),
    });
    assert!(
        fx.owner
            .migrate(atlas, Some(&rs))
            .await
            .unwrap()
            .signoff_loaded
    );
    assert!(
        !fx.owner
            .migrate(atlas, Some(&rs))
            .await
            .unwrap()
            .signoff_loaded
    );
    rs.bundle_sha256 = [8; 32];
    assert!(matches!(
        fx.owner.migrate(atlas, Some(&rs)).await,
        Err(DbError::Migration(_))
    ));

    // ATLAS: same release with different content fails.
    sqlx::query("UPDATE atlas_versions SET sha256 = sha256('other')")
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    let e = fx.owner.migrate(atlas, None).await;
    assert!(
        matches!(&e, Err(DbError::Migration(m)) if m.contains("different content")),
        "{e:?}"
    );

    // The global tables are readable through GlobalTx.
    let mut g = fx.db.begin_global().await.unwrap();
    let rel = aegis_db::atlas::list_releases(&mut g).await.unwrap();
    assert!(rel[0].current);
    let t = aegis_db::atlas::get_technique(&mut g, "2026.10", "AML.T0051")
        .await
        .unwrap();
    assert!(!t.mitigations.is_empty());
    let page = aegis_db::atlas::list_techniques(
        &mut g,
        "2026.10",
        &Default::default(),
        &aegis_db::atlas::IdPage {
            limit: 10,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(page.items.len(), 10);
    assert!(matches!(
        aegis_db::atlas::list_tactics(&mut g, "1999.01").await,
        Err(DbError::NotFound)
    ));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn login_attempts_and_purge() {
    let fx = setup().await;
    let pre = fx.db.pre_auth();
    let attempt = |id: u8| NewLoginAttempt {
        id_hash: [id; 32],
        state: "s".repeat(43).into(),
        nonce: "n".repeat(43).into(),
        pkce_verifier: "v".repeat(43).into(),
        return_to: "/assets".into(),
        ttl: Duration::from_secs(600),
    };
    pre.create_login_attempt(&attempt(1)).await.unwrap();
    let got = pre.get_login_attempt(&[1; 32]).await.unwrap().unwrap();
    assert_eq!(got.return_to, "/assets");
    let who = common::identity("x@example.test", "x").await;
    assert!(
        pre.set_login_identity(&[1; 32], &who, Duration::from_secs(300))
            .await
            .unwrap()
    );
    assert_eq!(
        pre.get_login_attempt(&[1; 32])
            .await
            .unwrap()
            .unwrap()
            .oidc_subject
            .as_deref(),
        Some("x")
    );
    // Expired attempts are inert and deleted by the next create.
    sqlx::query("UPDATE login_attempts SET created_at = now() - interval '20 minutes', expires_at = now() - interval '10 minutes'")
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    assert!(pre.get_login_attempt(&[1; 32]).await.unwrap().is_none());
    pre.create_login_attempt(&attempt(2)).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM login_attempts")
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
    pre.delete_login_attempt(&[2; 32]).await.unwrap();
    // A TTL beyond 15 minutes is refused by the database.
    let mut long = attempt(3);
    long.ttl = Duration::from_secs(3600);
    assert!(pre.create_login_attempt(&long).await.is_err());

    sqlx::query("UPDATE sessions SET idle_expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(fx.a.session)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO login_attempts (id_hash, state, nonce, pkce_verifier, created_at, expires_at)
         VALUES (sha256('old'), repeat('s', 43), repeat('n', 43), repeat('v', 43), now() - interval '1 hour', now() - interval '50 minutes')",
    )
    .execute(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!(fx.owner.purge_expired().await.unwrap(), (1, 1, 0));
    assert_eq!(fx.owner.purge_expired().await.unwrap(), (0, 0, 0));

    // touch_* write no audit rows.
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(tx.raw())
        .await
        .unwrap();
    sessions::touch_session(&mut tx, fx.b.session, Duration::from_secs(60))
        .await
        .unwrap();
    tokens::touch_token(&mut tx, fx.b.token).await.unwrap();
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(tx.raw())
        .await
        .unwrap();
    assert_eq!(before, after);
}

#[tokio::test]
#[ignore = "needs docker"]
async fn tenant_create_with_invite_days_and_count() {
    let fx = setup().await;
    let before = fx.owner.tenant_count().await.unwrap();
    let t = fx
        .owner
        .create_tenant_with("Tenant days", "days@example.test", 2)
        .await
        .unwrap();
    assert_eq!(fx.owner.tenant_count().await.unwrap(), before + 1);
    let days: f64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM expires_at - now())::float8 / 86400 FROM invitations WHERE id = $1",
    )
    .bind(t.invitation_id)
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert!((1.99..=2.0).contains(&days), "{days}");
}
