//! Phase 2 B14 additions (handoff M6): controls, evidence, risk acceptances, review loaders,
//! heatmap, trends and comparison, against a real PostgreSQL 16.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeMap;

use aegis_db::assessments::{self, Trigger};
use aegis_db::assets::{self, Source};
use aegis_db::controls::{self, ControlFilter, ControlPatch, ControlStatus, Route};
use aegis_db::engine::Engine;
use aegis_db::review::{self, FactSelection};
use aegis_db::risk::{self, AcceptanceFilter, NewAcceptance};
use aegis_db::views::{self, Bucket, CellDetail};
use aegis_db::{Actor, ActorKind, DbError, PageReq, TenantTx, UserId, evidence, tenancy};
use chrono::{Duration, Utc};
use common::{Fx, TenantFx, sealed, setup, sqlstate};
use serde_json::json;
use uuid::Uuid;

fn user_actor(u: UserId) -> Actor {
    Actor {
        kind: ActorKind::User,
        user_id: Some(u),
        token_id: None,
        request_id: None,
        ip: None,
        user_agent: None,
    }
}

fn token_actor(t: &TenantFx) -> Actor {
    Actor {
        kind: ActorKind::ApiToken,
        user_id: Some(t.admin),
        token_id: Some(t.token),
        request_id: None,
        ip: None,
        user_agent: None,
    }
}

async fn scalar<T>(tx: &mut TenantTx<'_>, sql: &'static str) -> T
where
    T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
{
    sqlx::query_scalar(sql).fetch_one(tx.raw()).await.unwrap()
}

async fn runs(tx: &mut TenantTx<'_>, asset: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM assessments WHERE asset_id = $1")
        .bind(asset)
        .fetch_one(tx.raw())
        .await
        .unwrap()
}

async fn mitigation(tx: &mut TenantTx<'_>, id: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM controls WHERE mitigation_id = $1")
        .bind(id)
        .fetch_one(tx.raw())
        .await
        .unwrap()
}

fn patch(status: ControlStatus) -> ControlPatch {
    ControlPatch {
        status: Some(status),
        ..Default::default()
    }
}

fn patch_note(status: ControlStatus, note: &str) -> ControlPatch {
    ControlPatch {
        status: Some(status),
        note: Some(note.into()),
        ..Default::default()
    }
}

async fn set(
    fx: &Fx,
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    route: Route,
    p: &ControlPatch,
) -> Result<controls::Control, DbError> {
    controls::set_control_status(tx, &fx.engine, actor, id, route, p).await
}

#[tokio::test]
#[ignore = "needs docker"]
async fn m6_cross_tenant_inserts_and_table_checks() {
    let fx = setup().await;
    // Cross-tenant inserts as B: the composite keys refuse A's rows even with B's own tenant_id.
    let cases: Vec<(&str, Vec<Uuid>)> = vec![
        (
            "INSERT INTO controls (id, asset_id, mitigation_id) VALUES (gen_random_uuid(), $1, 'AML.M0001')",
            vec![fx.a.agent],
        ),
        (
            "INSERT INTO evidence (id, control_id, kind, title, url) VALUES (gen_random_uuid(), $1, 'link', 't', 'https://x.test')",
            vec![fx.a.control],
        ),
        (
            "INSERT INTO evidence_blobs (evidence_id, key_id, nonce, ciphertext) VALUES ($1, 'k', decode('000000000000000000000000', 'hex'), decode(repeat('aa', 17), 'hex'))",
            vec![fx.a.evidence],
        ),
        (
            "INSERT INTO risk_acceptances (id, asset_id, technique_id, reason, expires_on, requested_by_user_id) VALUES (gen_random_uuid(), $1, 'AML.T0051', repeat('r', 20), current_date + 1, $2)",
            vec![fx.a.agent, fx.b.admin.0],
        ),
    ];
    for (sql, binds) in cases {
        let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
        let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()));
        for b in binds {
            q = q.bind(b);
        }
        assert_eq!(sqlstate(q.execute(tx.raw()).await), "23503", "{sql}");
    }

    // Table checks, run as the owner (they hold whoever writes).
    let o = &fx.owner_pool;
    let a = fx.a.tenant.0;
    let c19: Uuid = sqlx::query_scalar(
        "SELECT id FROM controls WHERE tenant_id = $1 AND mitigation_id = 'AML.M0019'",
    )
    .bind(a)
    .fetch_one(o)
    .await
    .unwrap();
    sqlx::query("UPDATE controls SET status = 'implemented', implemented_at = now(), implemented_by_user_id = $2 WHERE id = $1")
        .bind(c19)
        .bind(fx.a.admin.0)
        .execute(o)
        .await
        .unwrap();
    let r = sqlx::query("UPDATE controls SET status = 'verified', verified_at = now(), verified_by_user_id = implemented_by_user_id WHERE id = $1")
        .bind(c19)
        .execute(o)
        .await;
    assert_eq!(sqlstate(r), "23514", "verifier = implementer");
    let r = sqlx::query(
        "UPDATE controls SET status = 'not_applicable', note = repeat('n', 19) WHERE id = $1",
    )
    .bind(c19)
    .execute(o)
    .await;
    assert_eq!(sqlstate(r), "23514", "19-character note");
    let r = sqlx::query("UPDATE risk_acceptances SET status = 'approved', decided_by_user_id = requested_by_user_id, decided_at = now() WHERE id = $1")
        .bind(fx.a.acceptance)
        .execute(o)
        .await;
    assert_eq!(sqlstate(r), "23514", "approved by requester");
    let r = sqlx::query("INSERT INTO risk_acceptances (id, tenant_id, asset_id, technique_id, reason, expires_on, requested_by_user_id) VALUES (gen_random_uuid(), $1, $2, 'AML.T0051', repeat('r', 20), current_date + 1, $3)")
        .bind(a)
        .bind(fx.a.agent)
        .bind(fx.a.dev.0)
        .execute(o)
        .await;
    assert_eq!(sqlstate(r), "23505", "second requested row");
    let r = sqlx::query("INSERT INTO risk_acceptances (id, tenant_id, asset_id, technique_id, reason, expires_on, requested_by_user_id) VALUES (gen_random_uuid(), $1, $2, 'AML.T0010', repeat('r', 20), (now() AT TIME ZONE 'UTC')::date + 366, $3)")
        .bind(a)
        .bind(fx.a.agent)
        .bind(fx.a.dev.0)
        .execute(o)
        .await;
    assert_eq!(sqlstate(r), "23514", "366 days");
    let r = sqlx::query("INSERT INTO evidence (id, tenant_id, control_id, kind, title, url, sha256) VALUES (gen_random_uuid(), $1, $2, 'link', 't', 'https://x.test', decode(repeat('aa', 32), 'hex'))")
        .bind(a)
        .bind(c19)
        .execute(o)
        .await;
    assert_eq!(sqlstate(r), "23514", "link with sha256");
}

#[tokio::test]
#[ignore = "needs docker"]
async fn m6_backfill_sql_reproduces_techniques() {
    let fx = setup().await;
    let o = &fx.owner_pool;
    sqlx::raw_sql("ALTER TABLE assessment_techniques DISABLE TRIGGER USER")
        .execute(o)
        .await
        .unwrap();
    sqlx::query("DELETE FROM assessment_techniques")
        .execute(o)
        .await
        .unwrap();
    // The backfill statement of migration 0010, verbatim, against the fixture's assessments.
    let sql = include_str!("../../../migrations/0010_assessment_review.sql");
    let start = sql.find("INSERT INTO assessment_techniques").unwrap();
    let end = sql[start..].find(';').unwrap() + start + 1;
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql[start..end].to_owned()))
        .execute(o)
        .await
        .unwrap();
    sqlx::raw_sql("ALTER TABLE assessment_techniques ENABLE TRIGGER USER")
        .execute(o)
        .await
        .unwrap();
    let (n, bad): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE residual <> (a.output->'techniques'->0->'score'->>'residual')::int)
         FROM assessment_techniques t JOIN assessments a ON a.id = t.assessment_id",
    )
    .fetch_one(o)
    .await
    .unwrap();
    assert_eq!((n, bad), (2, 0));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn controls_lifecycle_and_reassessment() {
    let fx = setup().await;
    let (admin, dev, tok) = (fx.a.admin_actor(), user_actor(fx.a.dev), token_actor(&fx.a));
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let agent = fx.a.agent;

    // run_assessment created both controls once, open, and stored the (empty) control states.
    assert_eq!(
        scalar::<i64>(&mut tx, "SELECT count(*) FROM controls").await,
        2
    );
    assessments::run_assessment(&mut tx, &fx.engine, agent, Trigger::Manual, &admin)
        .await
        .unwrap();
    assert_eq!(
        scalar::<i64>(&mut tx, "SELECT count(*) FROM controls").await,
        2
    );
    let c19 = mitigation(&mut tx, "AML.M0019").await;
    let c20 = fx.a.control;
    let residual = |p: &assessments::Profile| {
        p.output["techniques"][0]["score"]["residual"]
            .as_i64()
            .unwrap()
    };

    // K3 rule 2: no evidence, no `implemented`.
    let r = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Progress,
        &patch(ControlStatus::Implemented),
    )
    .await;
    assert!(matches!(r, Err(DbError::Conflict("evidence_required"))));
    evidence::add_link(&mut tx, &admin, c19, "ticket", "https://t.example/1")
        .await
        .unwrap();
    let before = runs(&mut tx, agent).await;
    // open -> in_progress changes no engine state: no new assessment.
    let c = set(
        &fx,
        &mut tx,
        &dev,
        c19,
        Route::Progress,
        &patch(ControlStatus::InProgress),
    )
    .await
    .unwrap();
    assert_eq!(
        (c.status, c.engine_state),
        (ControlStatus::InProgress, "not_recorded")
    );
    assert_eq!(runs(&mut tx, agent).await, before);
    // -> implemented by the admin: one control_change assessment, F = 2.
    let c = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Progress,
        &patch(ControlStatus::Implemented),
    )
    .await
    .unwrap();
    assert_eq!((c.engine_state, c.evidence_count), ("implemented", 1));
    assert_eq!(c.implemented_by_user_id, Some(fx.a.admin.0));
    assert_eq!(runs(&mut tx, agent).await, before + 1);
    let trig: String = scalar(
        &mut tx,
        "SELECT trigger FROM assessments ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .await;
    assert_eq!(trig, "control_change");
    let p = assessments::get_profile(&mut tx, &fx.engine, agent)
        .await
        .unwrap();
    assert!(p.is_current, "{:?}", p.stale_reasons);
    assert_eq!(residual(&p), 20);
    assert_eq!(
        scalar::<serde_json::Value>(
            &mut tx,
            "SELECT control_states FROM assessments ORDER BY created_at DESC, id DESC LIMIT 1"
        )
        .await,
        json!({ "AML.M0019": "implemented" })
    );

    // Verify: same person, then a token, then another person.
    let r = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await;
    assert!(matches!(r, Err(DbError::Conflict("same_person"))));
    let r = set(
        &fx,
        &mut tx,
        &tok,
        c19,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await;
    assert!(matches!(r, Err(DbError::Forbidden("person_required"))));
    let r = set(
        &fx,
        &mut tx,
        &dev,
        c19,
        Route::Progress,
        &patch(ControlStatus::Verified),
    )
    .await;
    assert!(matches!(r, Err(DbError::Conflict("invalid_transition"))));
    let r = set(
        &fx,
        &mut tx,
        &dev,
        c20,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await;
    assert!(
        matches!(r, Err(DbError::Conflict("invalid_transition"))),
        "open to verified"
    );
    let n = runs(&mut tx, agent).await;
    let c = set(
        &fx,
        &mut tx,
        &dev,
        c19,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await
    .unwrap();
    assert_eq!((c.engine_state, c.reverify_due), ("verified", false));
    assert_eq!(runs(&mut tx, agent).await, n + 1);
    let p = assessments::get_profile(&mut tx, &fx.engine, agent)
        .await
        .unwrap();
    assert_eq!(residual(&p), 10);
    // Re-verify inside the window: same engine state, no new assessment.
    set(
        &fx,
        &mut tx,
        &dev,
        c19,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await
    .unwrap();
    assert_eq!(runs(&mut tx, agent).await, n + 1);
    // Snapshot columns of the latest run.
    let s = &assessments::list_snapshots(&mut tx, None, None, PageReq::default())
        .await
        .unwrap()
        .items[0];
    assert_eq!(
        (
            s.blockers,
            s.controls_relevant,
            s.controls_implemented,
            s.controls_verified,
            s.controls_not_applicable,
            s.acceptances_active
        ),
        (Some(0), Some(2), Some(0), Some(1), Some(0), Some(0))
    );

    // K3 rule 7: the last live evidence of a verified control stays; with a second one it may go.
    let ev = evidence::list_evidence(&mut tx, c19, false, PageReq::default())
        .await
        .unwrap()
        .items;
    let r = evidence::withdraw(&mut tx, &admin, ev[0].id, "wrong ticket linked").await;
    assert!(matches!(r, Err(DbError::Conflict("evidence_required"))));
    evidence::add_link(&mut tx, &admin, c19, "second", "https://t.example/2")
        .await
        .unwrap();
    evidence::withdraw(&mut tx, &admin, ev[0].id, "wrong ticket linked")
        .await
        .unwrap();
    assert!(matches!(
        evidence::withdraw(&mut tx, &admin, ev[0].id, "wrong ticket linked").await,
        Err(DbError::Conflict("already_withdrawn"))
    ));

    // K3 rule 5: reopen and not applicable need a note of 20 to 2,000 characters.
    let r = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch(ControlStatus::Open),
    )
    .await;
    assert!(matches!(
        r,
        Err(DbError::Invalid {
            code: "validation_failed",
            ..
        })
    ));
    let n = runs(&mut tx, agent).await;
    let c = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch_note(ControlStatus::Open, "reopened: the scan failed"),
    )
    .await
    .unwrap();
    assert_eq!(
        (c.status, c.implemented_at, c.verified_at),
        (ControlStatus::Open, None, None)
    );
    assert_eq!(runs(&mut tx, agent).await, n + 1);
    let r = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch_note(ControlStatus::NotApplicable, "too short"),
    )
    .await;
    assert!(matches!(r, Err(DbError::Invalid { .. })));
    let na = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch_note(
            ControlStatus::NotApplicable,
            "this agent has no file access at all",
        ),
    )
    .await
    .unwrap();
    assert_eq!(na.status, ControlStatus::NotApplicable);
    assert_eq!(
        runs(&mut tx, agent).await,
        n + 1,
        "not_recorded to not_recorded"
    );
    let r = set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch(ControlStatus::Open),
    )
    .await;
    assert!(matches!(r, Err(DbError::Invalid { .. })));

    // Owner, due date, overdue filter.
    let mut p = ControlPatch {
        owner_user_id: Some(Some(Uuid::now_v7())),
        ..Default::default()
    };
    assert!(matches!(
        set(&fx, &mut tx, &admin, c20, Route::Write, &p).await,
        Err(DbError::NotFound)
    ));
    p.owner_user_id = Some(Some(fx.a.dev.0));
    p.due_on = Some(Some(Utc::now().date_naive() - Duration::days(3)));
    let c = set(&fx, &mut tx, &admin, c20, Route::Write, &p)
        .await
        .unwrap();
    assert_eq!(
        (c.owner.as_ref().map(|o| o.id), c.overdue),
        (Some(fx.a.dev.0), true)
    );
    let late = controls::list_controls(
        &mut tx,
        &ControlFilter {
            overdue: Some(true),
            ..Default::default()
        },
        PageReq::default(),
    )
    .await
    .unwrap();
    assert_eq!(
        late.items.iter().map(|c| c.id).collect::<Vec<_>>(),
        vec![c20]
    );
    let by_dev = controls::list_controls(
        &mut tx,
        &ControlFilter {
            owner_user_id: Some(fx.a.dev.0),
            ..Default::default()
        },
        PageReq::default(),
    )
    .await
    .unwrap();
    assert_eq!(by_dev.items.len(), 1);
    // Fix-first order for one asset, with paging.
    let order = ControlFilter {
        asset_id: Some(agent),
        fix_order: vec!["AML.M0020".into(), "AML.M0019".into()],
        ..Default::default()
    };
    let p1 = controls::list_controls(
        &mut tx,
        &order,
        PageReq {
            limit: 1,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(p1.items[0].mitigation.id, "AML.M0020");
    assert!(p1.items[0].mitigation.name.is_some());
    let p2 = controls::list_controls(
        &mut tx,
        &order,
        PageReq {
            limit: 1,
            after: p1.next,
        },
    )
    .await
    .unwrap();
    assert_eq!(p2.items[0].mitigation.id, "AML.M0019");
    assert!(p2.next.is_none());
    let g = controls::get_control(&mut tx, c20).await.unwrap();
    assert_eq!(g.techniques.unwrap()[0].technique_id, "AML.T0051");
    tx.commit().await.unwrap();

    // Aged verification: the profile reports `controls_changed` and nothing is written.
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let ps = vec![fx.a.dev];
    let _ = ps;
    set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch(ControlStatus::Open),
    )
    .await
    .expect_err("na to open needs a note");
    set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Write,
        &patch_note(ControlStatus::Open, "applies after all, retrying"),
    )
    .await
    .unwrap();
    set(
        &fx,
        &mut tx,
        &admin,
        c19,
        Route::Progress,
        &patch(ControlStatus::Implemented),
    )
    .await
    .unwrap();
    set(
        &fx,
        &mut tx,
        &dev,
        c19,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    sqlx::query("UPDATE controls SET verified_at = now() - interval '400 days' WHERE id = $1")
        .bind(c19)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let n = runs(&mut tx, agent).await;
    let p = assessments::get_profile(&mut tx, &fx.engine, agent)
        .await
        .unwrap();
    assert_eq!(p.stale_reasons, vec!["controls_changed"]);
    assert_eq!(runs(&mut tx, agent).await, n, "reading writes nothing");
    let c = controls::get_control(&mut tx, c19).await.unwrap();
    assert_eq!((c.engine_state, c.reverify_due), ("implemented", true));
    // Re-verifying makes it current again with one more assessment.
    set(
        &fx,
        &mut tx,
        &dev,
        c19,
        Route::Write,
        &patch(ControlStatus::Verified),
    )
    .await
    .unwrap();
    assert_eq!(runs(&mut tx, agent).await, n + 1);
    assert!(
        assessments::get_profile(&mut tx, &fx.engine, agent)
            .await
            .unwrap()
            .is_current
    );

    // The profile loses the technique: controls turn irrelevant, none are created again.
    let sup = BTreeMap::from([("autonomy".to_owned(), Some(json!("supervised")))]);
    assets::set_attributes(&mut tx, &admin, &fx.engine, agent, &sup, Source::Manual)
        .await
        .unwrap();
    assessments::run_assessment(&mut tx, &fx.engine, agent, Trigger::Manual, &admin)
        .await
        .unwrap();
    assert_eq!(
        scalar::<i64>(&mut tx, "SELECT count(*) FROM controls").await,
        2
    );
    let rel = |relevant| ControlFilter {
        relevant,
        ..Default::default()
    };
    assert_eq!(
        controls::list_controls(&mut tx, &rel(true), PageReq::default())
            .await
            .unwrap()
            .items
            .len(),
        0
    );
    assert_eq!(
        controls::list_controls(&mut tx, &rel(false), PageReq::default())
            .await
            .unwrap()
            .items
            .len(),
        2
    );
    let back = BTreeMap::from([("autonomy".to_owned(), Some(json!("autonomous")))]);
    assets::set_attributes(&mut tx, &admin, &fx.engine, agent, &back, Source::Manual)
        .await
        .unwrap();
    assessments::run_assessment(&mut tx, &fx.engine, agent, Trigger::Manual, &admin)
        .await
        .unwrap();
    assert_eq!(
        controls::list_controls(&mut tx, &rel(true), PageReq::default())
            .await
            .unwrap()
            .items
            .len(),
        2
    );
    // Re-running the stored input with the stored control states reproduces the output hash.
    let id: Uuid = scalar(
        &mut tx,
        "SELECT id FROM assessments ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .await;
    let st = assessments::get_assessment(&mut tx, id).await.unwrap();
    let states = serde_json::from_value(st.control_states.clone()).unwrap();
    let rerun = fx.engine.assess(&st.input_graph, &states).unwrap();
    assert_eq!(aegis_db::hex(&rerun.output_sha256), st.output_sha256);
    assert_eq!(st.control_states, json!({ "AML.M0019": "verified" }));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn evidence_rules_and_isolation() {
    let fx = setup().await;
    let admin = fx.a.admin_actor();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let c = fx.a.control;
    for (url, why) in [
        ("http://x.example/a", "http"),
        ("https://user:pw@x.example/a", "user-info"),
        ("https://", "no host"),
    ] {
        let r = evidence::add_link(&mut tx, &admin, c, "t", url).await;
        assert!(matches!(r, Err(DbError::Invalid { .. })), "{why}");
    }
    let r = evidence::add_link(&mut tx, &admin, c, "", "https://x.example/").await;
    assert!(matches!(r, Err(DbError::Invalid { .. })));
    // Quota: 20 live items per control (the fixture already holds one file).
    for i in 0..19 {
        evidence::add_link(&mut tx, &admin, c, "l", &format!("https://x.example/{i}"))
            .await
            .unwrap();
    }
    let r = evidence::add_link(&mut tx, &admin, c, "l", "https://x.example/over").await;
    assert!(matches!(r, Err(DbError::Conflict("quota_exceeded"))));
    // Withdrawing frees a slot; a withdrawn file stays downloadable until purged.
    let (ev, blob) = evidence::get_content(&mut tx, fx.a.evidence).await.unwrap();
    assert_eq!(
        (ev.kind.as_str(), blob.nonce.len(), blob.ciphertext.len()),
        ("file", 12, 116)
    );
    assert_eq!(ev.sha256.as_deref(), Some(aegis_db::hex(&[9; 32]).as_str()));
    let r = evidence::purge(&mut tx, &admin, fx.a.evidence).await;
    assert!(matches!(r, Err(DbError::Conflict("not_withdrawn"))));
    let w = evidence::withdraw(&mut tx, &admin, fx.a.evidence, "superseded by a newer scan")
        .await
        .unwrap();
    assert!(w.withdrawn_at.is_some() && !w.purged);
    assert!(evidence::get_content(&mut tx, fx.a.evidence).await.is_ok());
    evidence::add_file(&mut tx, &admin, c, &sealed("again"))
        .await
        .unwrap();
    evidence::purge(&mut tx, &admin, fx.a.evidence)
        .await
        .unwrap();
    assert!(matches!(
        evidence::get_content(&mut tx, fx.a.evidence).await,
        Err(DbError::NotFound)
    ));
    assert!(
        evidence::get_evidence(&mut tx, fx.a.evidence)
            .await
            .unwrap()
            .purged
    );
    assert_eq!(
        scalar::<i64>(&mut tx, "SELECT count(*) FROM evidence_blobs").await,
        1
    );
    let live = evidence::list_evidence(
        &mut tx,
        c,
        false,
        PageReq {
            limit: 200,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(live.items.len(), 20);
    let all = evidence::list_evidence(
        &mut tx,
        c,
        true,
        PageReq {
            limit: 200,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(all.items.len(), 21);
    // Pages are oldest first.
    let p1 = evidence::list_evidence(
        &mut tx,
        c,
        true,
        PageReq {
            limit: 2,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(p1.items[0].id, fx.a.evidence);
    let p2 = evidence::list_evidence(
        &mut tx,
        c,
        true,
        PageReq {
            limit: 2,
            after: p1.next,
        },
    )
    .await
    .unwrap();
    assert_ne!(p2.items[0].id, p1.items[1].id);
    // Links are not purgeable and have no content.
    let link = &all.items[1];
    assert!(matches!(
        evidence::get_content(&mut tx, link.id).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        evidence::purge(&mut tx, &admin, link.id).await,
        Err(DbError::NotFound)
    ));
    tx.commit().await.unwrap();

    // Tenant B sees none of it.
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    assert!(matches!(
        evidence::get_evidence(&mut tx, fx.a.evidence).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        evidence::get_content(&mut tx, fx.a.evidence).await,
        Err(DbError::NotFound)
    ));
    let b = fx.b.admin_actor();
    assert!(matches!(
        evidence::add_link(&mut tx, &b, c, "t", "https://x.example/").await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        evidence::withdraw(&mut tx, &b, fx.a.evidence, "not mine at all").await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        controls::get_control(&mut tx, c).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        risk::get_acceptance(&mut tx, fx.a.acceptance).await,
        Err(DbError::NotFound)
    ));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn risk_acceptance_lifecycle() {
    let fx = setup().await;
    let (admin, dev, tok) = (fx.a.admin_actor(), user_actor(fx.a.dev), token_actor(&fx.a));
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let today = Utc::now().date_naive();
    let new = |technique: &str, days: i64| NewAcceptance {
        asset_id: fx.a.agent,
        technique_id: technique.into(),
        reason: "the exposure is accepted until the gateway ships".into(),
        expires_on: today + Duration::days(days),
    };
    // The fixture holds a request by the admin for AML.T0051.
    let r = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 20)).await;
    assert!(matches!(r, Err(DbError::Conflict("already_active"))));
    let r = risk::request_acceptance(&mut tx, &dev, &new("AML.T0010", 20)).await;
    assert!(matches!(
        r,
        Err(DbError::Invalid {
            code: "not_in_profile",
            ..
        })
    ));
    let r = risk::request_acceptance(&mut tx, &tok, &new("AML.T0051", 20)).await;
    assert!(matches!(r, Err(DbError::Forbidden("person_required"))));
    // Own request cannot be approved or rejected, only revoked.
    let r = risk::approve(&mut tx, &admin, fx.a.acceptance, None).await;
    assert!(matches!(r, Err(DbError::Conflict("self_approval"))));
    let r = risk::reject(&mut tx, &admin, fx.a.acceptance, "not worth the wait").await;
    assert!(matches!(r, Err(DbError::Conflict("self_approval"))));
    let a = risk::approve(&mut tx, &dev, fx.a.acceptance, Some("fine for now"))
        .await
        .unwrap();
    assert_eq!((a.status.as_str(), a.expiring_soon), ("active", false));
    assert_eq!(a.decided_by.as_ref().map(|p| p.id), Some(fx.a.dev.0));
    assert!(a.technique_name.is_some());
    assert!(matches!(
        risk::approve(&mut tx, &dev, a.id, None).await,
        Err(DbError::Conflict("not_open"))
    ));
    let r = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 20)).await;
    assert!(matches!(r, Err(DbError::Conflict("already_active"))));
    // Active: the snapshot counts it after the next run.
    assessments::run_assessment(&mut tx, &fx.engine, fx.a.agent, Trigger::Manual, &admin)
        .await
        .unwrap();
    let s = &assessments::list_snapshots(&mut tx, None, None, PageReq::default())
        .await
        .unwrap()
        .items[0];
    assert_eq!(s.acceptances_active, Some(1));
    let inputs = review::review_inputs(&mut tx, &fx.engine, &[fx.a.agent], Utc::now())
        .await
        .unwrap();
    assert_eq!(inputs[&fx.a.agent].accepted["AML.T0051"].id, a.id);
    // Revoke: a person without risk:approve may not revoke an approved acceptance.
    let r = risk::revoke(&mut tx, &dev, a.id, "no longer valid", false).await;
    assert!(matches!(r, Err(DbError::Forbidden("forbidden"))));
    let r = risk::revoke(&mut tx, &admin, a.id, "short", true).await;
    assert!(matches!(r, Err(DbError::Invalid { .. })));
    let v = risk::revoke(&mut tx, &admin, a.id, "the gateway slipped again", true)
        .await
        .unwrap();
    assert_eq!(v.status, "revoked");
    assert!(matches!(
        risk::revoke(&mut tx, &admin, a.id, "the gateway slipped again", true).await,
        Err(DbError::Conflict("not_open"))
    ));
    // Reject needs a note; the requester revokes their own request.
    let r2 = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 10))
        .await
        .unwrap();
    assert!(matches!(
        risk::reject(&mut tx, &admin, r2.id, "no").await,
        Err(DbError::Invalid { .. })
    ));
    let rej = risk::reject(&mut tx, &admin, r2.id, "needs a compensating control")
        .await
        .unwrap();
    assert_eq!(rej.status, "rejected");
    let r3 = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 10))
        .await
        .unwrap();
    let rv = risk::revoke(&mut tx, &dev, r3.id, "changed my mind", false)
        .await
        .unwrap();
    assert_eq!(rv.status, "revoked");
    // Bounds on the end date.
    for d in [0, -1, 366] {
        let r = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", d)).await;
        assert!(
            matches!(
                r,
                Err(DbError::Invalid {
                    code: "validation_failed",
                    ..
                })
            ),
            "{d}"
        );
    }
    let r4 = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 365))
        .await
        .unwrap();
    risk::reject(&mut tx, &admin, r4.id, "a year is too long")
        .await
        .unwrap();
    // Approved with 10 days left: expiring soon, listed by expiry.
    let r5 = risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 10))
        .await
        .unwrap();
    let r5 = risk::approve(&mut tx, &admin, r5.id, None).await.unwrap();
    assert!(r5.expiring_soon);
    let soon = risk::list_acceptances(
        &mut tx,
        &AcceptanceFilter {
            expiring_within_days: Some(14),
            ..Default::default()
        },
        PageReq::default(),
    )
    .await
    .unwrap();
    assert_eq!(
        soon.items.iter().map(|x| x.id).collect::<Vec<_>>(),
        vec![r5.id]
    );
    let by_status = |s: &str| AcceptanceFilter {
        status: Some(s.into()),
        ..Default::default()
    };
    let rejected = risk::list_acceptances(&mut tx, &by_status("rejected"), PageReq::default())
        .await
        .unwrap();
    assert_eq!(rejected.items.len(), 2);
    // Paging in request order, newest first.
    let p1 = risk::list_acceptances(
        &mut tx,
        &AcceptanceFilter::default(),
        PageReq {
            limit: 2,
            after: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(p1.items[0].id, r5.id);
    let p2 = risk::list_acceptances(
        &mut tx,
        &AcceptanceFilter::default(),
        PageReq {
            limit: 2,
            after: p1.next,
        },
    )
    .await
    .unwrap();
    assert!(
        p2.items
            .iter()
            .all(|x| x.id != p1.items[0].id && x.id != p1.items[1].id)
    );
    tx.commit().await.unwrap();

    // Expiry is computed on read: move the end date into the past and nothing else changes.
    sqlx::query("UPDATE risk_acceptances SET requested_at = now() - interval '40 days', expires_on = (now() AT TIME ZONE 'UTC')::date - 1 WHERE id = $1")
        .bind(r5.id)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let e = risk::get_acceptance(&mut tx, r5.id).await.unwrap();
    assert_eq!((e.status.as_str(), e.expiring_soon), ("expired", false));
    let recent = risk::list_acceptances(
        &mut tx,
        &AcceptanceFilter {
            expired_within_days: Some(30),
            ..Default::default()
        },
        PageReq::default(),
    )
    .await
    .unwrap();
    assert_eq!(recent.items.len(), 1);
    let stored: String = scalar(&mut tx, "SELECT status FROM risk_acceptances WHERE id = (SELECT id FROM risk_acceptances ORDER BY requested_at LIMIT 1)").await;
    assert_ne!(stored, "expired", "expired is never stored");
    let inputs = review::review_inputs(&mut tx, &fx.engine, &[fx.a.agent], Utc::now())
        .await
        .unwrap();
    assert!(inputs[&fx.a.agent].accepted.is_empty());
    // An expired acceptance no longer blocks a new request.
    risk::request_acceptance(&mut tx, &dev, &new("AML.T0051", 30))
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "needs docker"]
async fn review_loaders_facts_and_tenant_settings() {
    let fx = setup().await;
    let (admin, tok) = (fx.a.admin_actor(), token_actor(&fx.a));
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let ghost = Uuid::now_v7();
    let i = review::review_inputs(
        &mut tx,
        &fx.engine,
        &[fx.a.agent, fx.a.tool, ghost],
        Utc::now(),
    )
    .await
    .unwrap();
    assert_eq!(i.keys().copied().collect::<Vec<_>>().len(), 2);
    let a = &i[&fx.a.agent];
    assert!(a.assessment.is_some() && a.stale_reasons.is_empty());
    assert_eq!(a.techniques.len(), 1);
    let t = &a.techniques[0];
    assert_eq!(
        (
            t.technique_id.as_str(),
            t.status.as_str(),
            t.f,
            t.residual,
            t.inherent
        ),
        ("AML.T0051", "applies", 4, 40, 40)
    );
    assert_eq!(a.controls.len(), 2);
    assert!(a.controls.values().all(|s| s == "open"));
    assert!(!a.sensitivity_assumed);
    assert_eq!(
        a.facts.len(),
        2,
        "autonomy of the agent, capabilities of the tool"
    );
    assert_eq!(a.stale_facts(), 0);
    let tool = &i[&fx.a.tool];
    assert!(tool.assessment.is_none() && tool.techniques.is_empty() && tool.facts.is_empty());
    // Stale reasons are the same as get_profile's.
    let sup = BTreeMap::from([("capabilities".to_owned(), Some(json!(["read_files"])))]);
    assets::set_attributes(&mut tx, &admin, &fx.engine, fx.a.tool, &sup, Source::Manual)
        .await
        .unwrap();
    let i = review::review_inputs(&mut tx, &fx.engine, &[fx.a.agent], Utc::now())
        .await
        .unwrap();
    let p = assessments::get_profile(&mut tx, &fx.engine, fx.a.agent)
        .await
        .unwrap();
    assert_eq!(i[&fx.a.agent].stale_reasons, p.stale_reasons);
    assert_eq!(p.stale_reasons, vec!["inputs_changed"]);
    tx.commit().await.unwrap();

    // Fact age: 200 days old is stale at the default 180, fresh at 365, and confirming resets it.
    sqlx::query("UPDATE asset_attributes SET set_at = now() - interval '200 days' WHERE asset_id = $1 AND name = 'autonomy'")
        .bind(fx.a.agent)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let now = Utc::now();
    let ages = review::fact_ages(&mut tx, fx.a.agent, now).await.unwrap();
    let auto = ages.iter().find(|f| f.attribute == "autonomy").unwrap();
    assert_eq!((auto.age_days, auto.stale), (200, true));
    let i = review::review_inputs(&mut tx, &fx.engine, &[fx.a.agent], now)
        .await
        .unwrap();
    assert_eq!(
        (
            i[&fx.a.agent].stale_facts(),
            i[&fx.a.agent].oldest_fact_days()
        ),
        (1, 200)
    );
    let t = tenancy::update_tenant_settings(&mut tx, &admin, None, Some(365), Some(60))
        .await
        .unwrap();
    assert_eq!((t.fact_review_days, t.verification_valid_days), (365, 60));
    assert!(matches!(
        tenancy::update_tenant_settings(&mut tx, &admin, None, Some(10), None).await,
        Err(DbError::Invalid { .. })
    ));
    assert!(matches!(
        tenancy::update_tenant_settings(&mut tx, &admin, None, None, Some(731)).await,
        Err(DbError::Invalid { .. })
    ));
    assert_eq!(
        review::fact_ages(&mut tx, fx.a.agent, now)
            .await
            .unwrap()
            .iter()
            .filter(|f| f.stale)
            .count(),
        0
    );
    tenancy::update_tenant_settings(&mut tx, &admin, None, Some(180), None)
        .await
        .unwrap();
    // Unknown names are refused, a token may confirm and leaves no person behind.
    let r = review::confirm_facts(
        &mut tx,
        &admin,
        fx.a.agent,
        &FactSelection::Names(vec!["nope".into()]),
    )
    .await;
    assert!(matches!(
        r,
        Err(DbError::Invalid {
            code: "validation_failed",
            ..
        })
    ));
    let n = review::confirm_facts(
        &mut tx,
        &tok,
        fx.a.agent,
        &FactSelection::Names(vec!["autonomy".into()]),
    )
    .await
    .unwrap();
    assert_eq!(n, 1);
    let ages = review::fact_ages(&mut tx, fx.a.agent, now).await.unwrap();
    let auto = ages.iter().find(|f| f.attribute == "autonomy").unwrap();
    assert_eq!(
        (auto.age_days, auto.stale, auto.confirmed_by_user_id),
        (0, false, None)
    );
    let a = assets::get_asset(&mut tx, fx.a.agent).await.unwrap();
    assert!(a.attributes[0].confirmed_at.is_some());
    // Confirming does not change the inputs; changing a value clears the confirmation.
    let p = assessments::get_profile(&mut tx, &fx.engine, fx.a.agent)
        .await
        .unwrap();
    assert_eq!(
        p.stale_reasons,
        vec!["inputs_changed"],
        "only the earlier tool change"
    );
    let same = BTreeMap::from([("autonomy".to_owned(), Some(json!("autonomous")))]);
    assets::set_attributes(
        &mut tx,
        &admin,
        &fx.engine,
        fx.a.agent,
        &same,
        Source::Manual,
    )
    .await
    .unwrap();
    assert!(
        assets::get_asset(&mut tx, fx.a.agent)
            .await
            .unwrap()
            .attributes[0]
            .confirmed_at
            .is_some()
    );
    let other = BTreeMap::from([("autonomy".to_owned(), Some(json!("supervised")))]);
    assets::set_attributes(
        &mut tx,
        &admin,
        &fx.engine,
        fx.a.agent,
        &other,
        Source::Manual,
    )
    .await
    .unwrap();
    let a = assets::get_asset(&mut tx, fx.a.agent).await.unwrap();
    assert_eq!(
        (
            a.attributes[0].confirmed_at,
            a.attributes[0].confirmed_by_user_id
        ),
        (None, None)
    );
    let n = review::confirm_facts(&mut tx, &admin, fx.a.agent, &FactSelection::All)
        .await
        .unwrap();
    assert_eq!(n, 1);
    let acts: Vec<String> =
        sqlx::query_scalar("SELECT action FROM audit_log ORDER BY id DESC LIMIT 2")
            .fetch_all(tx.raw())
            .await
            .unwrap();
    assert_eq!(acts[0], "asset.confirm");
}

#[tokio::test]
#[ignore = "needs docker"]
async fn heatmap_trends_and_compare() {
    let fx = setup().await;
    let (admin, dev) = (fx.a.admin_actor(), user_actor(fx.a.dev));
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let techniques: i64 =
        sqlx::query_scalar("SELECT count(*) FROM atlas_techniques WHERE release = $1")
            .bind(aegis_data::PINNED_RELEASE)
            .fetch_one(tx.raw())
            .await
            .unwrap();
    let h = views::heatmap(&mut tx, None).await.unwrap();
    assert_eq!(
        (h.scope, h.cells.len() as i64),
        ("organisation", techniques)
    );
    assert!(h.tactics.windows(2).all(|w| w[0].position < w[1].position));
    let cell = h
        .cells
        .iter()
        .find(|c| c.technique_id == "AML.T0051")
        .unwrap();
    assert!(matches!(
        cell.detail,
        CellDetail::Organisation {
            applies: 1,
            undetermined: 0,
            defended: 0,
            max_residual: 40
        }
    ));
    let h = views::heatmap(&mut tx, Some(fx.a.agent)).await.unwrap();
    assert_eq!(h.scope, "asset");
    let cell = h
        .cells
        .iter()
        .find(|c| c.technique_id == "AML.T0051")
        .unwrap();
    match &cell.detail {
        CellDetail::Asset {
            status,
            residual,
            f,
            counted,
        } => {
            assert_eq!(
                (status.as_deref(), *residual, *f, *counted),
                (Some("applies"), Some(40), Some(4), Some(true))
            );
        }
        CellDetail::Organisation { .. } => panic!("asset scope"),
    }
    let other = h
        .cells
        .iter()
        .find(|c| c.technique_id != "AML.T0051")
        .unwrap();
    assert!(matches!(
        other.detail,
        CellDetail::Asset { status: None, .. }
    ));
    assert!(matches!(
        views::heatmap(&mut tx, Some(Uuid::now_v7())).await,
        Err(DbError::NotFound)
    ));
    // A defended technique is marked.
    evidence::add_link(&mut tx, &admin, fx.a.control, "t", "https://x.example/")
        .await
        .unwrap();
    set(
        &fx,
        &mut tx,
        &admin,
        fx.a.control,
        Route::Progress,
        &patch(ControlStatus::Implemented),
    )
    .await
    .unwrap();
    let h = views::heatmap(&mut tx, None).await.unwrap();
    let cell = h
        .cells
        .iter()
        .find(|c| c.technique_id == "AML.T0051")
        .unwrap();
    assert!(matches!(
        cell.detail,
        CellDetail::Organisation {
            applies: 1,
            defended: 1,
            max_residual: 20,
            ..
        }
    ));
    let _ = dev;

    // Trends: one point per bucket, the last snapshot of it; weeks start on Monday.
    let today = Utc::now().date_naive();
    let pts = views::trends(&mut tx, today - Duration::days(7), today, Bucket::Week)
        .await
        .unwrap();
    assert_eq!(pts.len(), 1);
    assert_eq!(
        chrono::Datelike::weekday(&pts[0].bucket_start),
        chrono::Weekday::Mon
    );
    assert_eq!(pts[0].controls_implemented, Some(1));
    assert!(!pts[0].scoring_changed && !pts[0].rules_changed);
    let days = views::trends(&mut tx, today, today, Bucket::Day)
        .await
        .unwrap();
    assert_eq!(days.len(), 1);
    assert_eq!(days[0].bucket_start, today);
    assert!(
        views::trends(
            &mut tx,
            today - Duration::days(1),
            today - Duration::days(1),
            Bucket::Month
        )
        .await
        .unwrap()
        .is_empty()
    );
    assert!(matches!(
        views::trends(&mut tx, today - Duration::days(2000), today, Bucket::Week).await,
        Err(DbError::Invalid { .. })
    ));
    tx.commit().await.unwrap();

    // Compare: move the fixture's history three days back (the owner may, with the guards off).
    for t in ["assessments", "assessment_snapshots"] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "ALTER TABLE {t} DISABLE TRIGGER USER"
        )))
        .execute(&fx.owner_pool)
        .await
        .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {t} SET created_at = created_at - interval '3 days' WHERE tenant_id = $1"
        )))
        .bind(fx.a.tenant)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "ALTER TABLE {t} ENABLE TRIGGER USER"
        )))
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    }
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let sup = BTreeMap::from([("autonomy".to_owned(), Some(json!("supervised")))]);
    assets::set_attributes(
        &mut tx,
        &admin,
        &fx.engine,
        fx.a.agent,
        &sup,
        Source::Manual,
    )
    .await
    .unwrap();
    assessments::run_assessment(&mut tx, &fx.engine, fx.a.agent, Trigger::Manual, &admin)
        .await
        .unwrap();
    let cmp = views::compare(
        &mut tx,
        today - Duration::days(2),
        today,
        None,
        true,
        None,
        10,
    )
    .await
    .unwrap();
    assert!(cmp.from.snapshot.is_some() && cmp.to.snapshot.is_some());
    assert!(!cmp.scoring_changed && !cmp.rules_changed);
    assert_eq!(cmp.assets.items.len(), 1);
    let c = &cmp.assets.items[0];
    assert_eq!((c.asset.id, c.deleted), (fx.a.agent, false));
    assert_eq!(c.techniques.len(), 1);
    assert_eq!(
        (
            c.techniques[0].technique_id.as_str(),
            c.techniques[0].change
        ),
        ("AML.T0051", "removed")
    );
    assert_eq!(c.techniques[0].from.as_ref().map(|t| t.residual), Some(20));
    assert!(c.techniques[0].name.is_some());
    assert_eq!(c.facts.len(), 1);
    assert_eq!(
        (
            c.facts[0].attribute.as_str(),
            &c.facts[0].from,
            &c.facts[0].to
        ),
        (
            "autonomy",
            &Some(json!("autonomous")),
            &Some(json!("supervised"))
        )
    );
    assert!(c.links.is_empty());
    assert!(c.from.is_some() && c.to.is_some());
    // The control's move happened after the backdated assessment, so the stored states differ.
    assert_eq!(
        c.controls.len(),
        0,
        "supervised profile reads no controls: states are empty on both"
    );
    // Unchanged assets are left out unless asked for; a later window shows nothing changed.
    let quiet = views::compare(
        &mut tx,
        today - Duration::days(2),
        today - Duration::days(1),
        None,
        true,
        None,
        10,
    )
    .await
    .unwrap();
    assert!(quiet.assets.items.is_empty());
    let all = views::compare(
        &mut tx,
        today - Duration::days(2),
        today - Duration::days(1),
        None,
        false,
        None,
        10,
    )
    .await
    .unwrap();
    assert_eq!(all.assets.items.len(), 1);
    assert!(matches!(
        views::compare(
            &mut tx,
            today - Duration::days(1),
            today,
            Some(Uuid::now_v7()),
            true,
            None,
            10
        )
        .await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        views::compare(&mut tx, today, today, None, true, None, 10).await,
        Err(DbError::Invalid { .. })
    ));
    let one = views::compare(
        &mut tx,
        today - Duration::days(2),
        today,
        Some(fx.a.agent),
        false,
        None,
        1,
    )
    .await
    .unwrap();
    assert_eq!(one.assets.items.len(), 1);
}

#[tokio::test]
#[ignore = "needs docker"]
async fn crosswalk_signoffs_load_idempotently() {
    use aegis_db::owner::CrosswalkSignoffRow;
    let fx = setup().await;
    let row = CrosswalkSignoffRow {
        content_id: "mitre-attack".into(),
        version: "1.0.0".into(),
        bundle_sha256: [5; 32],
        atlas_release: "2026.10".into(),
        approved_by: "Owner".into(),
        approved_on: Utc::now().date_naive(),
        review_sheet: "docs/methodology/review-sheets/crosswalk-mitre-attack-1.0.0.md".into(),
    };
    assert_eq!(
        fx.owner
            .load_crosswalk_signoffs(std::slice::from_ref(&row))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        fx.owner
            .load_crosswalk_signoffs(std::slice::from_ref(&row))
            .await
            .unwrap(),
        0
    );
    let kind: String =
        sqlx::query_scalar("SELECT content_kind FROM signoffs WHERE content_id = 'mitre-attack'")
            .fetch_one(&fx.owner_pool)
            .await
            .unwrap();
    assert_eq!(kind, "crosswalk");
    let changed = CrosswalkSignoffRow {
        bundle_sha256: [6; 32],
        ..row
    };
    assert!(matches!(
        fx.owner.load_crosswalk_signoffs(&[changed]).await,
        Err(DbError::Migration(_))
    ));
}
