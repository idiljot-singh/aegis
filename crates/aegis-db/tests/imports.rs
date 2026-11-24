//! Phase 2b Part D: the import review queue against a real PostgreSQL 16. Run with
//! `cargo test -- --include-ignored`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeMap;

use aegis_db::assets::{self, Source};
use aegis_db::imports::{self, NewProposal, NewRun};
use aegis_db::{DbError, PageReq};
use common::setup;
use serde_json::{Value, json};
use uuid::Uuid;

fn p(op: &str, payload: Value, parent: Option<usize>) -> NewProposal {
    NewProposal {
        op: op.into(),
        payload,
        parent_seq: parent,
        notes: json!([]),
    }
}

fn run(target: Option<Uuid>) -> NewRun {
    NewRun {
        kind: "tools_list".into(),
        file_name: "github.tools.json".into(),
        file_sha256: "ab".repeat(32),
        file_size: 42,
        target_asset_id: target,
        notes: json!([{ "code": "catalogue_unsigned" }]),
    }
}

#[tokio::test]
#[ignore = "needs docker"]
async fn create_decide_cascade_union_reconfirm_audit() {
    let fx = setup().await;
    let a = &fx.a;
    let actor = a.admin_actor();
    let mut tx = fx.db.begin_tenant(a.tenant).await.unwrap();
    let proposals = vec![
        p(
            "create_asset",
            json!({ "type": "tool", "name": "Imported tool", "description": "d" }),
            None,
        ),
        p(
            "set_attribute",
            json!({ "asset": { "seq": 0 }, "name": "capabilities", "value": ["file_read"] }),
            Some(0),
        ),
        p(
            "add_link",
            json!({ "from": "target", "rel": "uses", "to": { "seq": 0 } }),
            Some(0),
        ),
        p(
            "set_attribute",
            json!({ "asset": "target", "name": "autonomy", "value": "autonomous" }),
            None,
        ),
        p(
            "create_asset",
            json!({ "type": "tool", "name": "Ignored tool", "description": "" }),
            None,
        ),
        p(
            "set_attribute",
            json!({ "asset": { "seq": 4 }, "name": "capabilities", "value": ["shell_exec"] }),
            Some(4),
        ),
        p(
            "create_asset",
            json!({ "type": "tool", "name": "  tool A ", "description": "" }),
            None,
        ),
        p(
            "set_attribute",
            json!({ "asset": { "seq": 6 }, "name": "capabilities", "value": ["file_write"] }),
            Some(6),
        ),
    ];
    let id = imports::create_import(&mut tx, &actor, &run(Some(a.agent)), &proposals)
        .await
        .unwrap();
    let d = imports::get_import(&mut tx, id).await.unwrap();
    assert_eq!(d.run.proposal_count, 8);
    assert_eq!(d.run.open_count, 8);
    let ps = &d.proposals;
    assert_eq!(ps[1].parent_id, Some(ps[0].id));
    // I5: matched by type and trimmed, case-insensitive name.
    assert_eq!(ps[6].matched_asset_id, Some(a.tool));
    assert_eq!(ps[7].current_value, Some(json!(["send_message"])));
    assert_eq!(
        ps[7].notes,
        json!([{ "code": "user_values_kept", "values": ["send_message"] }])
    );
    assert_eq!(ps[3].current_value, Some(json!("autonomous")));

    // A manual edit between upload and confirm is kept (capabilities = current ∪ proposed).
    assets::set_attributes(
        &mut tx,
        &actor,
        &fx.engine,
        a.tool,
        &BTreeMap::from([(
            "capabilities".to_owned(),
            Some(json!(["code_exec", "send_message"])),
        )]),
        Source::Manual,
    )
    .await
    .unwrap();
    let (old_set_at,): (chrono::DateTime<chrono::Utc>,) = sqlx::query_as(
        "SELECT set_at FROM asset_attributes WHERE asset_id = $1 AND name = 'autonomy'",
    )
    .bind(a.agent)
    .fetch_one(tx.raw())
    .await
    .unwrap();

    // Overlap is refused; unknown IDs too.
    let both = imports::decide(&mut tx, &actor, &fx.engine, id, &[ps[5].id], &[ps[4].id]).await;
    assert!(matches!(both, Err(DbError::Invalid { .. })), "{both:?}");
    let unknown = imports::decide(&mut tx, &actor, &fx.engine, id, &[Uuid::now_v7()], &[]).await;
    assert!(matches!(unknown, Err(DbError::Invalid { .. })));

    let out = imports::decide(
        &mut tx,
        &actor,
        &fx.engine,
        id,
        &[ps[1].id, ps[2].id, ps[3].id, ps[7].id],
        &[ps[4].id],
    )
    .await
    .unwrap();
    let st: Vec<&str> = out.proposals.iter().map(|p| p.status.as_str()).collect();
    assert_eq!(
        st,
        vec![
            "confirmed",
            "confirmed",
            "confirmed",
            "confirmed",
            "ignored",
            "ignored",
            "confirmed",
            "confirmed"
        ]
    );
    // The agent links to the changed tools and was assessed before: re-assessed.
    assert!(out.reassessed.contains(&a.agent));

    let new_tool = out.proposals[0].matched_asset_id.unwrap();
    let t = assets::get_asset(&mut tx, new_tool).await.unwrap();
    assert_eq!(
        (t.origin.as_str(), t.name.as_str()),
        ("scan", "Imported tool")
    );
    let caps = t
        .attributes
        .iter()
        .find(|x| x.name == "capabilities")
        .unwrap();
    assert_eq!(caps.value, json!(["file_read"]));
    assert_eq!(caps.source, "import");
    let source_ref = format!("github.tools.json sha256:{}", "ab".repeat(32));
    assert_eq!(caps.source_ref.as_deref(), Some(source_ref.as_str()));

    let tool_a = assets::get_asset(&mut tx, a.tool).await.unwrap();
    let caps = tool_a
        .attributes
        .iter()
        .find(|x| x.name == "capabilities")
        .unwrap();
    assert_eq!(
        caps.value,
        json!(["code_exec", "file_write", "send_message"])
    );

    // Equal value: re-confirmation only.
    let agent = assets::get_asset(&mut tx, a.agent).await.unwrap();
    let au = agent
        .attributes
        .iter()
        .find(|x| x.name == "autonomy")
        .unwrap();
    assert_eq!(au.value, json!("autonomous"));
    assert_eq!(au.source, "import");
    assert_eq!(au.source_ref.as_deref(), Some(source_ref.as_str()));
    assert_eq!(au.set_at, old_set_at);
    assert!(au.confirmed_at.is_some());
    assert_eq!(au.confirmed_by_user_id, Some(a.admin.0));
    let links: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM asset_links WHERE from_asset_id = $1 AND to_asset_id = $2",
    )
    .bind(a.agent)
    .bind(new_tool)
    .fetch_one(tx.raw())
    .await
    .unwrap();
    assert_eq!(links, 1);
    let ignored: i64 =
        sqlx::query_scalar("SELECT count(*) FROM assets WHERE name = 'Ignored tool'")
            .fetch_one(tx.raw())
            .await
            .unwrap();
    assert_eq!(ignored, 0);

    // Audit rows.
    let actions: Vec<(String, Value)> = sqlx::query_as(
        "SELECT action, details FROM audit_log WHERE target_type = 'import_run' AND target_id = $1 ORDER BY occurred_at, id",
    )
    .bind(id.to_string())
    .fetch_all(tx.raw())
    .await
    .unwrap();
    assert_eq!(actions[0].0, "import.create");
    assert_eq!(actions[0].1["proposals"], 8);
    assert_eq!(actions[1].0, "import.decide");
    assert_eq!(actions[1].1["confirmed"], 6);
    assert_eq!(actions[1].1["ignored"], 2);
    let confirm: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_log WHERE action = 'asset.confirm' AND target_id = $1",
    )
    .bind(a.agent.to_string())
    .fetch_one(tx.raw())
    .await
    .unwrap();
    assert_eq!(confirm, 1);

    // Deciding again changes nothing that is already decided.
    let again = imports::decide(&mut tx, &actor, &fx.engine, id, &[ps[5].id], &[])
        .await
        .unwrap();
    assert_eq!(again.proposals[5].status, "ignored");

    // Newest first.
    let page = imports::list_imports(&mut tx, PageReq::default())
        .await
        .unwrap();
    assert_eq!(page.items[0].id, id);
    tx.commit().await.unwrap();

    // Tenant B sees none of it.
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    assert!(matches!(
        imports::get_import(&mut tx, id).await,
        Err(DbError::NotFound)
    ));
    let ids: Vec<Uuid> = imports::list_imports(&mut tx, PageReq::default())
        .await
        .unwrap()
        .items
        .iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, vec![fx.b.import_run]);
    assert!(matches!(
        imports::decide(&mut tx, &fx.b.admin_actor(), &fx.engine, id, &[], &[]).await,
        Err(DbError::NotFound)
    ));
    drop(tx);

    // Purge: runs older than 90 days go, with their proposals; confirmed facts stay.
    sqlx::query("UPDATE import_runs SET created_at = now() - interval '91 days' WHERE id = $1")
        .bind(id)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(fx.owner.purge_expired().await.unwrap().2, 1);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM import_proposals WHERE run_id = $1")
        .bind(id)
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let kept: Option<String> = sqlx::query_scalar(
        "SELECT source_ref FROM asset_attributes WHERE asset_id = $1 AND name = 'capabilities'",
    )
    .bind(new_tool)
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!(kept, Some(source_ref));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn child_of_ignored_parent_and_dead_target() {
    let fx = setup().await;
    let a = &fx.a;
    let actor = a.admin_actor();
    let mut tx = fx.db.begin_tenant(a.tenant).await.unwrap();
    let id = imports::create_import(
        &mut tx,
        &actor,
        &run(None),
        &[
            p(
                "create_asset",
                json!({ "type": "tool", "name": "X", "description": "" }),
                None,
            ),
            p(
                "set_attribute",
                json!({ "asset": { "seq": 0 }, "name": "capabilities", "value": ["file_read"] }),
                Some(0),
            ),
        ],
    )
    .await
    .unwrap();
    let ps = imports::get_import(&mut tx, id).await.unwrap().proposals;
    imports::decide(&mut tx, &actor, &fx.engine, id, &[], &[ps[0].id])
        .await
        .unwrap();
    // The child was ignored with its parent; nothing is applied.
    let d = imports::get_import(&mut tx, id).await.unwrap();
    assert_eq!(d.run.open_count, 0);
    // A target that is not a live asset of the tenant is NotFound.
    assert!(matches!(
        imports::create_import(&mut tx, &actor, &run(Some(fx.b.agent)), &[]).await,
        Err(DbError::NotFound)
    ));
}
