//! B14 tests 1 to 10: row-level security, grants, foreign key shape, append-only tables and the
//! definer functions, against a real PostgreSQL 16. Run with `cargo test -- --include-ignored`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use aegis_db::pre_auth::{DeniedReason, RequestInfo};
use aegis_db::tokens;
use common::{Fx, PER_TENANT, setup, sqlstate};
use sqlx::{AssertSqlSafe, Row};
use uuid::Uuid;

/// Table name constants only; never input.
fn q(s: String) -> AssertSqlSafe<String> {
    AssertSqlSafe(s)
}

/// Primary-key-ish column to address a row of each per-tenant table.
fn key_col(t: &str) -> &'static str {
    match t {
        "asset_attributes" => "asset_id",
        "assessment_findings" | "assessment_techniques" => "assessment_id",
        "evidence_blobs" => "evidence_id",
        _ => "id",
    }
}

fn a_key(fx: &Fx, t: &str) -> Uuid {
    let a = &fx.a;
    match t {
        "tenants" => a.tenant.0,
        "users" => a.admin.0,
        "invitations" => a.invitation,
        "sessions" => a.session,
        "api_tokens" => a.token.0,
        "assets" | "asset_attributes" => a.agent,
        "asset_links" => a.link,
        "assessments" | "assessment_findings" | "assessment_techniques" => a.assessment,
        "controls" => a.control,
        "evidence" | "evidence_blobs" => a.evidence,
        "risk_acceptances" => a.acceptance,
        "assessment_snapshots" => a.snapshot,
        "audit_log" => a.audit,
        "import_runs" => a.import_run,
        "import_proposals" => a.proposal,
        _ => unreachable!(),
    }
}

fn tenant_col(t: &str) -> &'static str {
    if t == "tenants" { "id" } else { "tenant_id" }
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t01_rls_coverage_and_table_list() {
    let fx = setup().await;
    // The B14 test 1 query, verbatim.
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = 'public' AND c.relkind = 'r'
           AND (EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped)
                OR c.relname = 'tenants')
           AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity
                OR NOT EXISTS (SELECT 1 FROM pg_policy p WHERE p.polrelid = c.oid))",
    )
    .fetch_all(&fx.owner_pool)
    .await
    .unwrap();
    assert!(rows.is_empty(), "unprotected tables: {rows:?}");
    assert!(fx.owner.rls_coverage_problems().await.unwrap().is_empty());

    let no_tenant: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r'
           AND c.relname <> 'tenants'
           AND NOT EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id')
         ORDER BY 1",
    )
    .fetch_all(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!(no_tenant, aegis_db::owner::NON_TENANT_TABLES);

    let with_policy: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_policy p JOIN pg_class c ON c.oid = p.polrelid
         WHERE p.polname = 'tenant_isolation' AND p.polcmd = '*' ORDER BY 1",
    )
    .fetch_all(&fx.owner_pool)
    .await
    .unwrap();
    let mut expected: Vec<&str> = PER_TENANT.to_vec();
    expected.sort();
    assert_eq!(with_policy, expected);

    // A table added without RLS is reported.
    sqlx::raw_sql("CREATE TABLE leak (tenant_id uuid)")
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(
        fx.owner.rls_coverage_problems().await.unwrap(),
        vec!["leak".to_owned()]
    );
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t02_no_tenant_set_means_no_rows_and_no_inserts() {
    let fx = setup().await;
    let mut tx = fx.db.begin_global().await.unwrap();
    let t: Option<Uuid> = sqlx::query_scalar("SELECT aegis_current_tenant()")
        .fetch_one(tx.raw())
        .await
        .unwrap();
    assert_eq!(t, None);
    for table in PER_TENANT {
        let n: i64 = sqlx::query_scalar(q(format!("SELECT count(*) FROM {table}")))
            .fetch_one(tx.raw())
            .await
            .unwrap();
        assert_eq!(n, 0, "{table} visible with no tenant set");
    }
    drop(tx);
    // Owner sees the rows, so the zero above is RLS, not an empty table.
    for table in PER_TENANT {
        let n: i64 = sqlx::query_scalar(q(format!("SELECT count(*) FROM {table}")))
            .fetch_one(&fx.owner_pool)
            .await
            .unwrap();
        assert!(n >= 2, "{table} has {n} rows");
    }
    for (table, sql) in inserts_with_default_tenant() {
        let mut tx = fx.db.begin_global().await.unwrap();
        let r = sqlx::query(q(sql.to_owned()))
            .bind(fx.a.agent)
            .bind(fx.a.admin.0)
            .bind(fx.a.assessment)
            .execute(tx.raw())
            .await;
        let s = sqlstate(r);
        assert!(s == "42501" || s == "23502", "{table}: {s}");
    }
}

/// One INSERT per per-tenant table that leaves `tenant_id` to its default ($1 agent, $2 user, $3 assessment).
fn inserts_with_default_tenant() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "tenants",
            "INSERT INTO tenants (id, name) SELECT gen_random_uuid(), 'x' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "users",
            "INSERT INTO users (id, oidc_issuer, oidc_subject, email, role) SELECT gen_random_uuid(), 'i', 's', 'e@x.y', 'admin' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "invitations",
            "INSERT INTO invitations (id, email, role, expires_at) SELECT gen_random_uuid(), 'e@x.y', 'admin', now() + interval '1 day' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "sessions",
            "INSERT INTO sessions (id, user_id, token_hash, csrf_token, idle_expires_at, expires_at) SELECT gen_random_uuid(), $2, sha256(gen_random_uuid()::text::bytea), repeat('a', 43), now() + interval '1 hour', now() + interval '1 hour' WHERE $1::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "api_tokens",
            "INSERT INTO api_tokens (id, user_id, name, token_hash, display_prefix, scopes, expires_at) SELECT gen_random_uuid(), $2, 'n', sha256(gen_random_uuid()::text::bytea), 'abcdefgh', ARRAY['assets:read'], now() + interval '1 day' WHERE $1::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "assets",
            "INSERT INTO assets (id, type, name, origin) SELECT gen_random_uuid(), 'agent', 'x', 'manual' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "asset_attributes",
            "INSERT INTO asset_attributes (asset_id, name, value, source) SELECT $1, 'zz', '\"v\"', 'manual' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "asset_links",
            "INSERT INTO asset_links (id, from_asset_id, rel, to_asset_id) SELECT gen_random_uuid(), $1, 'uses', gen_random_uuid() WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        ("assessments", ASSESSMENT_INSERT_DEFAULT),
        (
            "assessment_findings",
            "INSERT INTO assessment_findings (assessment_id, asset_id, technique_id, rule_id, status, severity, atlas_release) SELECT $3, $1, 'AML.T0010', 'R-0002', 'applies', 'low', '2026.10' WHERE $2::uuid IS NOT NULL",
        ),
        ("assessment_snapshots", SNAPSHOT_INSERT_DEFAULT),
        (
            "audit_log",
            "INSERT INTO audit_log (id, actor_type, action, outcome) SELECT gen_random_uuid(), 'system', 'tenant.update', 'success' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "controls",
            "INSERT INTO controls (id, asset_id, mitigation_id) SELECT gen_random_uuid(), $1, 'AML.M0001' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "evidence",
            "INSERT INTO evidence (id, control_id, kind, title, url) SELECT gen_random_uuid(), gen_random_uuid(), 'link', 't', 'https://x.test' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "evidence_blobs",
            "INSERT INTO evidence_blobs (evidence_id, key_id, nonce, ciphertext) SELECT gen_random_uuid(), 'k', '\\x000000000000000000000000'::bytea, repeat('a', 17)::bytea WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "risk_acceptances",
            "INSERT INTO risk_acceptances (id, asset_id, technique_id, reason, expires_on, requested_by_user_id) SELECT gen_random_uuid(), $1, 'AML.T0051', repeat('r', 20), current_date + 1, $2 WHERE $3::uuid IS NOT NULL",
        ),
        (
            "assessment_techniques",
            "INSERT INTO assessment_techniques (assessment_id, asset_id, technique_id, family, status, severity, inherent, f, residual, counted, d_assumed, atlas_release) SELECT $3, $1, 'AML.T0051', 'AML.T0051', 'applies', 'low', 1, 4, 1, true, false, '2026.10' WHERE $2::uuid IS NOT NULL",
        ),
        (
            "import_runs",
            "INSERT INTO import_runs (id, kind, file_name, file_sha256, file_size) SELECT gen_random_uuid(), 'mcp_config', 'f', repeat('0', 64), 1 WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
        (
            "import_proposals",
            "INSERT INTO import_proposals (id, run_id, seq, op, payload) SELECT gen_random_uuid(), gen_random_uuid(), 0, 'create_asset', '{}' WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL",
        ),
    ]
}

const ASSESSMENT_INSERT_DEFAULT: &str = "INSERT INTO assessments (id, asset_id, trigger, engine_version, scoring_version,
  rule_bundle_sha256, rules_signed, atlas_release, vocabulary_version, input_graph, input_sha256, output, output_sha256,
  applies_count, undetermined_count, score, potential_score, rating, potential_rating)
  SELECT gen_random_uuid(), $1, 'manual', 'x', 1, (SELECT bundle_sha256 FROM rule_sets LIMIT 1), false, '2026.10', 1,
         '{}', sha256('x'), '{}', sha256('x'), 0, 0, 0, 0, 'none', 'none'
  WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL";

const SNAPSHOT_INSERT_DEFAULT: &str = "INSERT INTO assessment_snapshots (id, assessment_id, reason, rule_bundle_sha256,
  atlas_release, scoring_version, assets_total, assets_assessed, assets_on_old_rules, score_total, potential_score_total,
  rating_counts, technique_counts)
  SELECT gen_random_uuid(), $3, 'assessment', (SELECT bundle_sha256 FROM rule_sets LIMIT 1), '2026.10', 1, 0, 0, 0, 0, 0, '{}', '{}'
  WHERE $1::uuid IS NOT NULL AND $2::uuid IS NOT NULL";

#[tokio::test]
#[ignore = "needs docker"]
async fn t03_read_isolation() {
    let fx = setup().await;
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    for t in PER_TENANT {
        let tc = tenant_col(t);
        let filtered: i64 =
            sqlx::query_scalar(q(format!("SELECT count(*) FROM {t} WHERE {tc} = $1")))
                .bind(fx.a.tenant)
                .fetch_one(tx.raw())
                .await
                .unwrap();
        assert_eq!(filtered, 0, "{t}: A rows visible with a filter");
        let foreign: i64 = sqlx::query_scalar(q(format!(
            "SELECT count(*) FROM {t} WHERE {tc} IS DISTINCT FROM $1"
        )))
        .bind(fx.b.tenant)
        .fetch_one(tx.raw())
        .await
        .unwrap();
        assert_eq!(foreign, 0, "{t}: non-B rows visible without a filter");
        let own: i64 = sqlx::query_scalar(q(format!("SELECT count(*) FROM {t}")))
            .fetch_one(tx.raw())
            .await
            .unwrap();
        assert!(own >= 1, "{t}: B sees none of its own rows");
        let by_key: i64 = sqlx::query_scalar(q(format!(
            "SELECT count(*) FROM {t} WHERE {} = $1",
            key_col(t)
        )))
        .bind(a_key(&fx, t))
        .fetch_one(tx.raw())
        .await
        .unwrap();
        assert_eq!(by_key, 0, "{t}: A row visible by key");
    }
    // The shared operations answer NotFound for A's IDs.
    assert!(matches!(
        aegis_db::assets::get_asset(&mut tx, fx.a.agent).await,
        Err(aegis_db::DbError::NotFound)
    ));
    assert!(matches!(
        aegis_db::assessments::get_assessment(&mut tx, fx.a.assessment).await,
        Err(aegis_db::DbError::NotFound)
    ));
}

/// (table, statement, expected): `Ok(())` means it must run and touch 0 rows; `Err(code)` a SQLSTATE.
fn writes_against_a() -> Vec<(&'static str, &'static str, Result<(), &'static str>)> {
    vec![
        (
            "tenants",
            "UPDATE tenants SET name = 'x' WHERE id = $1",
            Ok(()),
        ),
        ("tenants", "DELETE FROM tenants WHERE id = $1", Err("42501")),
        (
            "users",
            "UPDATE users SET display_name = 'x' WHERE id = $1",
            Ok(()),
        ),
        ("users", "DELETE FROM users WHERE id = $1", Ok(())),
        (
            "users",
            "UPDATE users SET tenant_id = tenant_id WHERE id = $1",
            Err("42501"),
        ),
        (
            "invitations",
            "UPDATE invitations SET revoked_at = now() WHERE id = $1",
            Ok(()),
        ),
        (
            "invitations",
            "DELETE FROM invitations WHERE id = $1",
            Err("42501"),
        ),
        (
            "sessions",
            "UPDATE sessions SET last_seen_at = now() WHERE id = $1",
            Ok(()),
        ),
        ("sessions", "DELETE FROM sessions WHERE id = $1", Ok(())),
        (
            "api_tokens",
            "UPDATE api_tokens SET revoked_at = now() WHERE id = $1",
            Ok(()),
        ),
        (
            "api_tokens",
            "DELETE FROM api_tokens WHERE id = $1",
            Err("42501"),
        ),
        (
            "assets",
            "UPDATE assets SET name = 'x' WHERE id = $1",
            Ok(()),
        ),
        ("assets", "DELETE FROM assets WHERE id = $1", Err("42501")),
        (
            "asset_attributes",
            "UPDATE asset_attributes SET value = '\"x\"' WHERE asset_id = $1",
            Ok(()),
        ),
        (
            "asset_attributes",
            "DELETE FROM asset_attributes WHERE asset_id = $1",
            Ok(()),
        ),
        (
            "asset_links",
            "UPDATE asset_links SET rel = 'uses' WHERE id = $1",
            Err("42501"),
        ),
        (
            "asset_links",
            "DELETE FROM asset_links WHERE id = $1",
            Ok(()),
        ),
        (
            "assessments",
            "UPDATE assessments SET score = 0 WHERE id = $1",
            Err("42501"),
        ),
        (
            "assessments",
            "DELETE FROM assessments WHERE id = $1",
            Err("42501"),
        ),
        (
            "assessment_findings",
            "UPDATE assessment_findings SET severity = 'low' WHERE assessment_id = $1",
            Err("42501"),
        ),
        (
            "assessment_findings",
            "DELETE FROM assessment_findings WHERE assessment_id = $1",
            Err("42501"),
        ),
        (
            "assessment_snapshots",
            "UPDATE assessment_snapshots SET score_total = 0 WHERE id = $1",
            Err("42501"),
        ),
        (
            "assessment_snapshots",
            "DELETE FROM assessment_snapshots WHERE id = $1",
            Err("42501"),
        ),
        (
            "audit_log",
            "UPDATE audit_log SET outcome = 'failed' WHERE id = $1",
            Err("42501"),
        ),
        (
            "audit_log",
            "DELETE FROM audit_log WHERE id = $1",
            Err("42501"),
        ),
        (
            "controls",
            "UPDATE controls SET note = 'x' WHERE id = $1",
            Ok(()),
        ),
        (
            "controls",
            "DELETE FROM controls WHERE id = $1",
            Err("42501"),
        ),
        (
            "evidence",
            "UPDATE evidence SET purged_at = now() WHERE id = $1",
            Ok(()),
        ),
        (
            "evidence",
            "DELETE FROM evidence WHERE id = $1",
            Err("42501"),
        ),
        (
            "evidence_blobs",
            "UPDATE evidence_blobs SET key_id = 'x' WHERE evidence_id = $1",
            Err("42501"),
        ),
        (
            "evidence_blobs",
            "DELETE FROM evidence_blobs WHERE evidence_id = $1",
            Ok(()),
        ),
        (
            "risk_acceptances",
            "UPDATE risk_acceptances SET decision_note = 'x' WHERE id = $1",
            Ok(()),
        ),
        (
            "risk_acceptances",
            "DELETE FROM risk_acceptances WHERE id = $1",
            Err("42501"),
        ),
        (
            "assessment_techniques",
            "UPDATE assessment_techniques SET f = 1 WHERE assessment_id = $1",
            Err("42501"),
        ),
        (
            "assessment_techniques",
            "DELETE FROM assessment_techniques WHERE assessment_id = $1",
            Err("42501"),
        ),
        (
            "import_runs",
            "DELETE FROM import_runs WHERE id = $1",
            Ok(()),
        ),
        (
            "import_proposals",
            "UPDATE import_proposals SET status = 'ignored' WHERE id = $1",
            Ok(()),
        ),
        (
            "import_proposals",
            "DELETE FROM import_proposals WHERE id = $1",
            Err("42501"),
        ),
    ]
}

/// INSERTs with explicit `tenant_id = $1` (A) from inside B ($2 A's agent, $3 A's admin, $4 A's assessment).
fn inserts_as_a() -> Vec<(&'static str, &'static str)> {
    vec![
        ("tenants", "INSERT INTO tenants (id, name) SELECT $1, 'x' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("users", "INSERT INTO users (id, tenant_id, oidc_issuer, oidc_subject, email, role) SELECT gen_random_uuid(), $1, 'i', 's', 'e@x.y', 'admin' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("invitations", "INSERT INTO invitations (id, tenant_id, email, role, expires_at) SELECT gen_random_uuid(), $1, 'e@x.y', 'admin', now() + interval '1 day' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("sessions", "INSERT INTO sessions (id, tenant_id, user_id, token_hash, csrf_token, idle_expires_at, expires_at) SELECT gen_random_uuid(), $1, $3, sha256(gen_random_uuid()::text::bytea), repeat('a', 43), now() + interval '1 hour', now() + interval '1 hour' WHERE $2::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("api_tokens", "INSERT INTO api_tokens (id, tenant_id, user_id, name, token_hash, display_prefix, scopes, expires_at) SELECT gen_random_uuid(), $1, $3, 'n', sha256(gen_random_uuid()::text::bytea), 'abcdefgh', ARRAY['assets:read'], now() + interval '1 day' WHERE $2::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("assets", "INSERT INTO assets (id, tenant_id, type, name, origin) SELECT gen_random_uuid(), $1, 'agent', 'x', 'manual' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("asset_attributes", "INSERT INTO asset_attributes (tenant_id, asset_id, name, value, source) SELECT $1, $2, 'zz', '\"v\"', 'manual' WHERE $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("asset_links", "INSERT INTO asset_links (id, tenant_id, from_asset_id, rel, to_asset_id) SELECT gen_random_uuid(), $1, $2, 'uses', gen_random_uuid() WHERE $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("assessments", "INSERT INTO assessments (id, tenant_id, asset_id, trigger, engine_version, scoring_version,
            rule_bundle_sha256, rules_signed, atlas_release, vocabulary_version, input_graph, input_sha256, output, output_sha256,
            applies_count, undetermined_count, score, potential_score, rating, potential_rating)
            SELECT gen_random_uuid(), $1, $2, 'manual', 'x', 1, (SELECT bundle_sha256 FROM rule_sets LIMIT 1), false, '2026.10', 1,
                   '{}', sha256('x'), '{}', sha256('x'), 0, 0, 0, 0, 'none', 'none' WHERE $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("assessment_findings", "INSERT INTO assessment_findings (tenant_id, assessment_id, asset_id, technique_id, rule_id, status, severity, atlas_release) SELECT $1, $4, $2, 'AML.T0010', 'R-0002', 'applies', 'low', '2026.10' WHERE $3::uuid IS NOT NULL"),
        ("assessment_snapshots", "INSERT INTO assessment_snapshots (id, tenant_id, assessment_id, reason, rule_bundle_sha256,
            atlas_release, scoring_version, assets_total, assets_assessed, assets_on_old_rules, score_total, potential_score_total,
            rating_counts, technique_counts)
            SELECT gen_random_uuid(), $1, $4, 'assessment', (SELECT bundle_sha256 FROM rule_sets LIMIT 1), '2026.10', 1, 0, 0, 0, 0, 0, '{}', '{}'
            WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL"),
        ("audit_log", "INSERT INTO audit_log (id, tenant_id, actor_type, action, outcome) SELECT gen_random_uuid(), $1, 'system', 'tenant.update', 'success' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("controls", "INSERT INTO controls (id, tenant_id, asset_id, mitigation_id) SELECT gen_random_uuid(), $1, $2, 'AML.M0001' WHERE $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("evidence", "INSERT INTO evidence (id, tenant_id, control_id, kind, title, url) SELECT gen_random_uuid(), $1, gen_random_uuid(), 'link', 't', 'https://x.test' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("evidence_blobs", "INSERT INTO evidence_blobs (tenant_id, evidence_id, key_id, nonce, ciphertext) SELECT $1, gen_random_uuid(), 'k', '\\x000000000000000000000000'::bytea, repeat('a', 17)::bytea WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("risk_acceptances", "INSERT INTO risk_acceptances (id, tenant_id, asset_id, technique_id, reason, expires_on, requested_by_user_id) SELECT gen_random_uuid(), $1, $2, 'AML.T0051', repeat('r', 20), current_date + 1, $3 WHERE $4::uuid IS NOT NULL"),
        ("assessment_techniques", "INSERT INTO assessment_techniques (tenant_id, assessment_id, asset_id, technique_id, family, status, severity, inherent, f, residual, counted, d_assumed, atlas_release) SELECT $1, $4, $2, 'AML.T0051', 'AML.T0051', 'applies', 'low', 1, 4, 1, true, false, '2026.10' WHERE $3::uuid IS NOT NULL"),
        ("import_runs", "INSERT INTO import_runs (id, tenant_id, kind, file_name, file_sha256, file_size) SELECT gen_random_uuid(), $1, 'mcp_config', 'f', repeat('0', 64), 1 WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
        ("import_proposals", "INSERT INTO import_proposals (id, tenant_id, run_id, seq, op, payload) SELECT gen_random_uuid(), $1, gen_random_uuid(), 0, 'create_asset', '{}' WHERE $2::uuid IS NOT NULL AND $3::uuid IS NOT NULL AND $4::uuid IS NOT NULL"),
    ]
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t04_write_isolation() {
    let fx = setup().await;
    let tables: std::collections::BTreeSet<&str> = writes_against_a().iter().map(|w| w.0).collect();
    assert_eq!(tables.len(), PER_TENANT.len());
    for (t, sql, expected) in writes_against_a() {
        let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
        let r = sqlx::query(q(sql.to_owned()))
            .bind(a_key(&fx, t))
            .execute(tx.raw())
            .await;
        match expected {
            Ok(()) => assert_eq!(r.unwrap().rows_affected(), 0, "{sql}"),
            Err(code) => assert_eq!(sqlstate(r), code, "{sql}"),
        }
        // Commit what succeeded, so a write that did leak would persist and be caught below.
        let _ = tx.commit().await;
    }
    let ins = inserts_as_a();
    assert_eq!(ins.len(), PER_TENANT.len());
    for (t, sql) in ins {
        let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
        let r = sqlx::query(q(sql.to_owned()))
            .bind(fx.a.tenant)
            .bind(fx.a.agent)
            .bind(fx.a.admin.0)
            .bind(fx.a.assessment)
            .execute(tx.raw())
            .await;
        assert_eq!(sqlstate(r), "42501", "insert as A into {t}");
    }
    // Moving one of B's own rows to A is refused by WITH CHECK (asset_attributes has full UPDATE).
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    let r = sqlx::query("UPDATE asset_attributes SET tenant_id = $1 WHERE asset_id = $2")
        .bind(fx.a.tenant)
        .bind(fx.b.agent)
        .execute(tx.raw())
        .await;
    assert_eq!(sqlstate(r), "42501");
    drop(tx);
    // A's rows are untouched.
    let (name, revoked): (String, Option<chrono::DateTime<chrono::Utc>>) = sqlx::query_as(
        "SELECT (SELECT name FROM assets WHERE id = $1), (SELECT revoked_at FROM api_tokens WHERE id = $2)",
    )
    .bind(fx.a.agent)
    .bind(fx.a.token.0)
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!(name, "Agent a");
    assert!(revoked.is_none());
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE tenant_id = $1")
        .bind(fx.a.tenant)
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(users, 2);
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t05_composite_keys_block_cross_tenant_links() {
    let fx = setup().await;
    let cases: Vec<(&str, &str)> = vec![
        ("link to A's asset", "INSERT INTO asset_links (id, from_asset_id, rel, to_asset_id) VALUES (gen_random_uuid(), $1, 'uses', $2)"),
        ("attribute on A's asset", "INSERT INTO asset_attributes (asset_id, name, value, source) SELECT $2, 'zz', '\"v\"', 'manual' WHERE $1::uuid IS NOT NULL"),
        ("assessment of A's asset", "INSERT INTO assessments (id, asset_id, trigger, engine_version, scoring_version,
            rule_bundle_sha256, rules_signed, atlas_release, vocabulary_version, input_graph, input_sha256, output, output_sha256,
            applies_count, undetermined_count, score, potential_score, rating, potential_rating)
            SELECT gen_random_uuid(), $2, 'manual', 'x', 1, (SELECT bundle_sha256 FROM rule_sets LIMIT 1), false, '2026.10', 1,
                   '{}', sha256('x'), '{}', sha256('x'), 0, 0, 0, 0, 'none', 'none' WHERE $1::uuid IS NOT NULL"),
    ];
    for (what, sql) in cases {
        let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
        let r = sqlx::query(q(sql.to_owned()))
            .bind(fx.b.agent)
            .bind(fx.a.agent)
            .execute(tx.raw())
            .await;
        assert_eq!(sqlstate(r), "23503", "{what}");
    }
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    let r = sqlx::query("UPDATE assets SET owner_user_id = $1 WHERE id = $2")
        .bind(fx.a.admin.0)
        .bind(fx.b.agent)
        .execute(tx.raw())
        .await;
    assert_eq!(sqlstate(r), "23503", "owner from A");
    drop(tx);
    // Through the operations the same attempts are plain 404s.
    let mut tx = fx.db.begin_tenant(fx.b.tenant).await.unwrap();
    let actor = fx.b.admin_actor();
    let e =
        aegis_db::assets::create_link(&mut tx, &actor, &fx.engine, fx.b.agent, "uses", fx.a.tool)
            .await;
    assert!(matches!(e, Err(aegis_db::DbError::NotFound)));
    let patch = aegis_db::assets::AssetPatch {
        owner_user_id: Some(Some(fx.a.admin)),
        ..Default::default()
    };
    let e = aegis_db::assets::update_asset(&mut tx, &actor, fx.b.agent, &patch).await;
    assert!(matches!(e, Err(aegis_db::DbError::NotFound)));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t06_setting_does_not_leak_on_pooled_connection() {
    let fx = setup().await;
    let db = fx.db_with(1).await;
    for commit in [true, false] {
        let mut tx = db.begin_tenant(fx.a.tenant).await.unwrap();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM assets")
            .fetch_one(tx.raw())
            .await
            .unwrap();
        assert_eq!(n, 2);
        if commit {
            tx.commit().await.unwrap();
        } else {
            drop(tx);
        }
        let mut g = db.begin_global().await.unwrap();
        let (t, n, setting): (Option<Uuid>, i64, Option<String>) = sqlx::query_as(
            "SELECT aegis_current_tenant(), (SELECT count(*) FROM assets), current_setting('aegis.tenant_id', true)",
        )
        .fetch_one(g.raw())
        .await
        .unwrap();
        assert_eq!(t, None, "commit={commit}");
        assert_eq!(n, 0, "commit={commit}");
        assert!(setting.unwrap_or_default().is_empty());
    }
}

const APPEND_ONLY: &[&str] = &[
    "audit_log",
    "assessments",
    "assessment_findings",
    "assessment_snapshots",
    "assessment_techniques",
];

#[tokio::test]
#[ignore = "needs docker"]
async fn t07_append_only_for_app_and_owner() {
    let fx = setup().await;
    for t in APPEND_ONLY {
        for stmt in [
            format!("UPDATE {t} SET tenant_id = tenant_id"),
            format!("DELETE FROM {t}"),
            format!("TRUNCATE {t} CASCADE"),
        ] {
            // aegis_app, inside its own tenant.
            let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
            let r = sqlx::query(q(stmt.clone())).execute(tx.raw()).await;
            assert_eq!(sqlstate(r), "42501", "app: {stmt}");
            drop(tx);
            // aegis_owner: the trigger refuses even the owner.
            let r = sqlx::query(q(stmt.clone())).execute(&fx.owner_pool).await;
            match r {
                Err(sqlx::Error::Database(d)) => {
                    assert_eq!(d.code().as_deref(), Some("42501"), "owner: {stmt}");
                    assert!(
                        d.message().contains("append-only"),
                        "owner: {stmt}: {}",
                        d.message()
                    );
                }
                other => panic!("owner: {stmt} succeeded: {other:?}"),
            }
        }
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert!(n > 10);
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t08_privileges_match_b2_exactly() {
    let fx = setup().await;
    let (sup, bypass, owns): (bool, bool, i64) = sqlx::query_as(
        "SELECT rolsuper, rolbypassrls, (SELECT count(*) FROM pg_class WHERE relowner = r.oid)
         FROM pg_roles r WHERE rolname = 'aegis_app'",
    )
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert!(!sup && !bypass);
    assert_eq!(owns, 0);

    let mut got: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname || ' ' || a.privilege_type FROM pg_class c, aclexplode(c.relacl) a
         WHERE c.relnamespace = 'public'::regnamespace AND a.grantee = 'aegis_app'::regrole
         UNION ALL
         SELECT c.relname || '.' || att.attname || ' ' || a.privilege_type
         FROM pg_attribute att JOIN pg_class c ON c.oid = att.attrelid, aclexplode(att.attacl) a
         WHERE c.relnamespace = 'public'::regnamespace AND a.grantee = 'aegis_app'::regrole
         UNION ALL
         SELECT p.proname || '() ' || a.privilege_type FROM pg_proc p, aclexplode(p.proacl) a
         WHERE p.pronamespace = 'public'::regnamespace AND a.grantee = 'aegis_app'::regrole
         UNION ALL
         SELECT 'schema ' || a.privilege_type FROM pg_namespace n, aclexplode(n.nspacl) a
         WHERE n.nspname = 'public' AND a.grantee = 'aegis_app'::regrole",
    )
    .fetch_all(&fx.owner_pool)
    .await
    .unwrap();
    got.sort();
    let mut expected: Vec<&str> = vec![
        "schema USAGE",
        "aegis_current_tenant() EXECUTE",
        "aegis_text_array_ok() EXECUTE",
        "aegis_auth_session() EXECUTE",
        "aegis_auth_api_token() EXECUTE",
        "aegis_memberships_for_subject() EXECUTE",
        "aegis_accept_invitations() EXECUTE",
        "aegis_record_login_denied() EXECUTE",
        "atlas_versions SELECT",
        "atlas_tactics SELECT",
        "atlas_techniques SELECT",
        "atlas_mitigations SELECT",
        "atlas_mitigation_links SELECT",
        "atlas_case_studies SELECT",
        "rule_sets SELECT",
        "signoffs SELECT",
        "tenants SELECT",
        "tenants.name UPDATE",
        "tenants.updated_at UPDATE",
        "tenants.fact_review_days UPDATE",
        "tenants.verification_valid_days UPDATE",
        "users SELECT",
        "users DELETE",
        "users.email UPDATE",
        "users.display_name UPDATE",
        "users.role UPDATE",
        "users.last_login_at UPDATE",
        "users.updated_at UPDATE",
        "invitations SELECT",
        "invitations INSERT",
        "invitations.revoked_at UPDATE",
        "sessions SELECT",
        "sessions INSERT",
        "sessions DELETE",
        "sessions.last_seen_at UPDATE",
        "sessions.idle_expires_at UPDATE",
        "api_tokens SELECT",
        "api_tokens INSERT",
        "api_tokens.last_used_at UPDATE",
        "api_tokens.revoked_at UPDATE",
        "api_tokens.revoked_by UPDATE",
        "assets SELECT",
        "assets INSERT",
        "assets.name UPDATE",
        "assets.description UPDATE",
        "assets.owner_user_id UPDATE",
        "assets.tags UPDATE",
        "assets.updated_at UPDATE",
        "assets.deleted_at UPDATE",
        "asset_attributes SELECT",
        "asset_attributes INSERT",
        "asset_attributes UPDATE",
        "asset_attributes DELETE",
        "asset_links SELECT",
        "asset_links INSERT",
        "asset_links DELETE",
        "assessments SELECT",
        "assessments INSERT",
        "assessment_findings SELECT",
        "assessment_findings INSERT",
        "assessment_snapshots SELECT",
        "assessment_snapshots INSERT",
        "audit_log SELECT",
        "audit_log INSERT",
        "assessment_techniques SELECT",
        "assessment_techniques INSERT",
        "controls SELECT",
        "controls INSERT",
        "controls.status UPDATE",
        "controls.relevant UPDATE",
        "controls.owner_user_id UPDATE",
        "controls.due_on UPDATE",
        "controls.note UPDATE",
        "controls.implemented_at UPDATE",
        "controls.implemented_by_user_id UPDATE",
        "controls.verified_at UPDATE",
        "controls.verified_by_user_id UPDATE",
        "controls.status_changed_at UPDATE",
        "controls.status_changed_by_user_id UPDATE",
        "controls.updated_at UPDATE",
        "evidence SELECT",
        "evidence INSERT",
        "evidence.withdrawn_at UPDATE",
        "evidence.withdrawn_by_user_id UPDATE",
        "evidence.withdraw_reason UPDATE",
        "evidence.purged_at UPDATE",
        "evidence_blobs SELECT",
        "evidence_blobs INSERT",
        "evidence_blobs DELETE",
        "risk_acceptances SELECT",
        "risk_acceptances INSERT",
        "risk_acceptances.status UPDATE",
        "risk_acceptances.decided_by_user_id UPDATE",
        "risk_acceptances.decided_at UPDATE",
        "risk_acceptances.decision_note UPDATE",
        "risk_acceptances.revoked_by_user_id UPDATE",
        "risk_acceptances.revoked_at UPDATE",
        "risk_acceptances.revoke_note UPDATE",
        "import_runs SELECT",
        "import_runs INSERT",
        "import_runs DELETE",
        "import_proposals SELECT",
        "import_proposals INSERT",
        "import_proposals.status UPDATE",
        "import_proposals.matched_asset_id UPDATE",
        "import_proposals.decided_by_user_id UPDATE",
        "import_proposals.decided_at UPDATE",
        "login_attempts SELECT",
        "login_attempts INSERT",
        "login_attempts UPDATE",
        "login_attempts DELETE",
    ];
    expected.sort();
    assert_eq!(got, expected);

    // Nothing in public is executable or usable by PUBLIC.
    let public_exec: Vec<String> = sqlx::query_scalar(
        "SELECT p.proname::text FROM pg_proc p WHERE p.pronamespace = 'public'::regnamespace
           AND (p.proacl IS NULL OR EXISTS (SELECT 1 FROM aclexplode(p.proacl) a WHERE a.grantee = 0))",
    )
    .fetch_all(&fx.owner_pool)
    .await
    .unwrap();
    assert!(public_exec.is_empty(), "{public_exec:?}");
    let public_tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_class c, aclexplode(c.relacl) a WHERE c.relnamespace = 'public'::regnamespace AND a.grantee = 0",
    )
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!(public_tables, 0);

    // The definer functions' writes cannot be done directly.
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let r = sqlx::query(
        "INSERT INTO users (id, oidc_issuer, oidc_subject, email, role) VALUES (gen_random_uuid(), 'i', 's', 'e@x.y', 'admin')",
    )
    .execute(tx.raw())
    .await;
    assert_eq!(sqlstate(r), "42501");
    drop(tx);
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let r = sqlx::query("UPDATE invitations SET accepted_at = now() WHERE id = $1")
        .bind(fx.a.invitation)
        .execute(tx.raw())
        .await;
    assert_eq!(sqlstate(r), "42501");
    drop(tx);
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let r = sqlx::query(
        "INSERT INTO audit_log (id, tenant_id, actor_type, action, outcome) VALUES (gen_random_uuid(), NULL, 'user', 'auth.login_denied', 'denied')",
    )
    .execute(tx.raw())
    .await;
    assert_eq!(sqlstate(r), "42501");
    drop(tx);

    // Db::connect refuses an unsafe role.
    let e = aegis_db::Db::connect(&fx.url("aegis_owner", "aegis").into(), Default::default()).await;
    assert!(matches!(e, Err(aegis_db::DbError::UnsafeRole(_))));
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t09_foreign_keys_between_tenant_tables_include_tenant_id() {
    let fx = setup().await;
    let (bad, total): (Vec<String>, i64) = {
        let bad: Vec<String> = sqlx::query_scalar(
            "WITH tt AS (SELECT c.oid FROM pg_class c WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r'
                           AND EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'))
             SELECT con.conname::text FROM pg_constraint con
             WHERE con.contype = 'f' AND con.conrelid IN (SELECT oid FROM tt) AND con.confrelid IN (SELECT oid FROM tt)
               AND (NOT EXISTS (SELECT 1 FROM unnest(con.conkey) k JOIN pg_attribute a
                                ON a.attrelid = con.conrelid AND a.attnum = k WHERE a.attname = 'tenant_id')
                    OR NOT EXISTS (SELECT 1 FROM unnest(con.confkey) k JOIN pg_attribute a
                                   ON a.attrelid = con.confrelid AND a.attnum = k WHERE a.attname = 'tenant_id'))",
        )
        .fetch_all(&fx.owner_pool)
        .await
        .unwrap();
        let total: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_constraint con JOIN pg_class c ON c.oid = con.conrelid JOIN pg_class r ON r.oid = con.confrelid
             WHERE con.contype = 'f' AND r.relname IN ('users', 'assets', 'assessments')",
        )
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
        (bad, total)
    };
    assert!(bad.is_empty(), "{bad:?}");
    assert!(
        total >= 12,
        "only {total} tenant-to-tenant foreign keys found"
    );
}

#[tokio::test]
#[ignore = "needs docker"]
async fn t10_definer_functions() {
    let fx = setup().await;
    let pre = fx.db.pre_auth();
    let req = RequestInfo::default();

    // memberships_for_subject: only that subject, only four columns.
    let m = pre
        .memberships_for_subject(common::ISSUER, "admin-a")
        .await
        .unwrap();
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].tenant_id, fx.a.tenant);
    let row = sqlx::query("SELECT * FROM aegis_memberships_for_subject($1, $2)")
        .bind(common::ISSUER)
        .bind("admin-a")
        .fetch_one(&fx.app_pool)
        .await
        .unwrap();
    let cols: Vec<&str> = row.columns().iter().map(sqlx::Column::name).collect();
    assert_eq!(cols, ["tenant_id", "tenant_name", "user_id", "role"]);
    assert!(
        pre.memberships_for_subject(common::ISSUER, "nobody")
            .await
            .unwrap()
            .is_empty()
    );

    // auth_session: expired and idle-expired rows are ignored.
    sqlx::query(
        "INSERT INTO sessions (id, tenant_id, user_id, token_hash, csrf_token, created_at, last_seen_at, idle_expires_at, expires_at)
         VALUES (gen_random_uuid(), $1, $2, sha256('expired'), repeat('a', 43), now() - interval '1 day', now() - interval '1 day', now() + interval '1 hour', now() - interval '1 minute'),
                (gen_random_uuid(), $1, $2, sha256('idle'), repeat('a', 43), now() - interval '1 day', now() - interval '1 day', now() - interval '1 minute', now() + interval '1 hour'),
                (gen_random_uuid(), $1, $2, sha256('live'), repeat('a', 43), now(), now(), now() + interval '1 hour', now() + interval '1 hour')",
    )
    .bind(fx.a.tenant)
    .bind(fx.a.admin.0)
    .execute(&fx.owner_pool)
    .await
    .unwrap();
    let hash = |s: &str| -> [u8; 32] {
        use sha2::Digest;
        sha2::Sha256::digest(s.as_bytes()).into()
    };
    assert!(pre.auth_session(&hash("expired")).await.unwrap().is_none());
    assert!(pre.auth_session(&hash("idle")).await.unwrap().is_none());
    let live = pre.auth_session(&hash("live")).await.unwrap().unwrap();
    assert_eq!(live.tenant_id, fx.a.tenant);
    assert_eq!(live.role, aegis_db::authz::Role::Admin);

    // auth_api_token: expired and revoked tokens are ignored.
    sqlx::query(
        "INSERT INTO api_tokens (id, tenant_id, user_id, name, token_hash, display_prefix, scopes, created_at, expires_at)
         VALUES (gen_random_uuid(), $1, $2, 'old', sha256('tok-expired'), 'abcdefgh', ARRAY['assets:read'], now() - interval '2 days', now() - interval '1 day'),
                ($3, $1, $2, 'live', sha256('tok-live'), 'abcdefgh', ARRAY['assets:read','audit:read'], now(), now() + interval '1 day')",
    )
    .bind(fx.a.tenant)
    .bind(fx.a.admin.0)
    .bind(Uuid::from_u128(42))
    .execute(&fx.owner_pool)
    .await
    .unwrap();
    assert!(
        pre.auth_api_token(&hash("tok-expired"))
            .await
            .unwrap()
            .is_none()
    );
    let t = pre
        .auth_api_token(&hash("tok-live"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(t.scopes.len(), 2);
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    tokens::revoke_token(
        &mut tx,
        &fx.a.admin_actor(),
        aegis_db::TokenId(Uuid::from_u128(42)),
        None,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert!(
        pre.auth_api_token(&hash("tok-live"))
            .await
            .unwrap()
            .is_none()
    );

    // accept_invitations.
    let email = "consultant@example.test";
    let c = fx.owner.create_tenant("Tenant c", email).await.unwrap();
    let d = fx.owner.create_tenant("Tenant d", email).await.unwrap();
    let e = fx.owner.create_tenant("Tenant e", email).await.unwrap();
    let f = fx.owner.create_tenant("Tenant f", email).await.unwrap();
    // e: expired; f: revoked.
    sqlx::query("UPDATE invitations SET created_at = now() - interval '10 days', expires_at = now() - interval '1 day' WHERE id = $1")
        .bind(e.invitation_id)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    sqlx::query("UPDATE invitations SET revoked_at = now() WHERE id = $1")
        .bind(f.invitation_id)
        .execute(&fx.owner_pool)
        .await
        .unwrap();
    let mut who = common::identity(email, "consultant").await;
    who.email_verified = false;
    assert_eq!(pre.accept_invitations(&who, &req).await.unwrap(), 0);
    who.email_verified = true;
    // Unverified point 4: the FOR UPDATE OF i loop, run twice at once for the same person.
    let (r1, r2) = tokio::join!(
        pre.accept_invitations(&who, &req),
        pre.accept_invitations(&who, &req)
    );
    assert_eq!(r1.unwrap() + r2.unwrap(), 2);
    let tenants: Vec<_> = pre
        .memberships_for_subject(common::ISSUER, "consultant")
        .await
        .unwrap();
    let mut got: Vec<_> = tenants.iter().map(|m| m.tenant_id).collect();
    got.sort();
    let mut want = vec![c.tenant_id, d.tenant_id];
    want.sort();
    assert_eq!(got, want);
    for tid in [c.tenant_id, d.tenant_id] {
        let joins: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM audit_log WHERE tenant_id = $1 AND action = 'member.join'",
        )
        .bind(tid)
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
        assert_eq!(joins, 1);
    }
    assert_eq!(pre.accept_invitations(&who, &req).await.unwrap(), 0);

    // record_login_denied: stored without tenant, invisible to aegis_app.
    pre.record_login_denied(
        common::ISSUER,
        "stranger",
        Some("s@example.test"),
        DeniedReason::NoMembership,
        &req,
    )
    .await
    .unwrap();
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_log WHERE tenant_id IS NULL AND action = 'auth.login_denied'",
    )
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
    for tenant in [None, Some(fx.a.tenant)] {
        let n: i64 = match tenant {
            None => {
                let mut g = fx.db.begin_global().await.unwrap();
                sqlx::query_scalar(
                    "SELECT count(*) FROM audit_log WHERE action = 'auth.login_denied'",
                )
                .fetch_one(g.raw())
                .await
                .unwrap()
            }
            Some(t) => {
                let mut tx = fx.db.begin_tenant(t).await.unwrap();
                sqlx::query_scalar(
                    "SELECT count(*) FROM audit_log WHERE action = 'auth.login_denied'",
                )
                .fetch_one(tx.raw())
                .await
                .unwrap()
            }
        };
        assert_eq!(n, 0);
    }

    // A role with no grants cannot execute any definer function; aegis_app can.
    sqlx::raw_sql(
        "CREATE ROLE nogrants LOGIN PASSWORD 'dev-only';
         GRANT CONNECT ON DATABASE aegis TO nogrants;
         GRANT USAGE ON SCHEMA public TO nogrants;",
    )
    .execute(&fx.superuser)
    .await
    .unwrap();
    let nog = sqlx::PgPool::connect(&fx.url("nogrants", "aegis"))
        .await
        .unwrap();
    let calls: &[&str] = &[
        "SELECT * FROM aegis_auth_session(sha256('x'))",
        "SELECT * FROM aegis_auth_api_token(sha256('x'))",
        "SELECT * FROM aegis_memberships_for_subject('i', 's')",
        "SELECT aegis_accept_invitations('i', 's', 'e@x.y', true, 'n', NULL, NULL, NULL)",
        "SELECT aegis_record_login_denied('i', 's', 'e', 'other', NULL, NULL, NULL)",
        "SELECT aegis_current_tenant()",
        "SELECT aegis_uuid_v7()",
    ];
    for c in calls {
        assert_eq!(
            sqlstate(sqlx::query(*c).execute(&nog).await),
            "42501",
            "nogrants: {c}"
        );
        if !c.contains("uuid_v7") {
            sqlx::query(*c)
                .execute(&fx.app_pool)
                .await
                .unwrap_or_else(|e| panic!("aegis_app: {c}: {e}"));
        }
    }
    assert_eq!(
        sqlstate(
            sqlx::query("SELECT aegis_uuid_v7()")
                .execute(&fx.app_pool)
                .await
        ),
        "42501"
    );
}

#[tokio::test]
#[ignore = "needs docker"]
async fn unverified_points_set_null_uuid_v7_and_check_function_grant() {
    let fx = setup().await;

    // 1. ON DELETE SET NULL (column): removing a member keeps tenant_id and clears only the column.
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    aegis_db::tenancy::change_role(
        &mut tx,
        &fx.a.admin_actor(),
        fx.a.dev,
        aegis_db::authz::Role::Admin,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let dev_actor = aegis_db::Actor {
        user_id: Some(fx.a.dev),
        ..fx.a.admin_actor()
    };
    let mut tx = fx.db.begin_tenant(fx.a.tenant).await.unwrap();
    let inv = aegis_db::tenancy::create_invitation(
        &mut tx,
        &dev_actor,
        "late@example.test",
        aegis_db::authz::Role::Auditor,
    )
    .await
    .unwrap();
    let patch = aegis_db::assets::AssetPatch {
        owner_user_id: Some(Some(fx.a.dev)),
        ..Default::default()
    };
    aegis_db::assets::update_asset(&mut tx, &dev_actor, fx.a.tool, &patch)
        .await
        .unwrap();
    aegis_db::tenancy::remove_member(&mut tx, &fx.a.admin_actor(), fx.a.dev)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (invited_by, inv_tenant, owner, asset_tenant): (Option<Uuid>, Uuid, Option<Uuid>, Uuid) = sqlx::query_as(
        "SELECT i.invited_by, i.tenant_id, a.owner_user_id, a.tenant_id FROM invitations i, assets a WHERE i.id = $1 AND a.id = $2",
    )
    .bind(inv.id)
    .bind(fx.a.tool)
    .fetch_one(&fx.owner_pool)
    .await
    .unwrap();
    assert_eq!((invited_by, owner), (None, None));
    assert_eq!((inv_tenant, asset_tenant), (fx.a.tenant.0, fx.a.tenant.0));
    // The admin's accepted invitation points at a user; removing a user nulls accepted_user_id too.
    let accepted: i64 = sqlx::query_scalar("SELECT count(*) FROM invitations WHERE accepted_at IS NOT NULL AND accepted_user_id IS NULL AND tenant_id = $1")
        .bind(fx.a.tenant)
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(accepted, 1);
    // Sessions and tokens of the removed user went with it (CASCADE); none existed for dev, so check the admin's survive.
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions WHERE tenant_id = $1")
        .bind(fx.a.tenant)
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
    assert_eq!(sessions, 1);

    // 2. aegis_uuid_v7(): version 7, RFC variant, ordered by creation time, close to the clock.
    let mut ids = Vec::new();
    for _ in 0..5 {
        let (id, ms): (Uuid, i64) = sqlx::query_as(
            "SELECT aegis_uuid_v7(), (extract(epoch FROM clock_timestamp()) * 1000)::bigint FROM pg_sleep(0.002)",
        )
        .fetch_one(&fx.owner_pool)
        .await
        .unwrap();
        assert_eq!(id.get_version_num(), 7);
        assert_eq!(id.get_variant(), uuid::Variant::RFC4122);
        let id_ms = i64::from_str_radix(&id.simple().to_string()[..12], 16).unwrap();
        assert!((ms - id_ms).abs() < 1000, "timestamp {id_ms} vs clock {ms}");
        ids.push(id);
    }
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);

    // 3. aegis_app needs EXECUTE on the function in the tags CHECK.
    let mut c = fx.superuser.begin().await.unwrap();
    sqlx::raw_sql("REVOKE EXECUTE ON FUNCTION aegis_text_array_ok(text[], int, int) FROM aegis_app; SET LOCAL ROLE aegis_app")
        .execute(&mut *c)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('aegis.tenant_id', $1::text, true)")
        .bind(fx.a.tenant.0.to_string())
        .execute(&mut *c)
        .await
        .unwrap();
    let r = sqlx::query("INSERT INTO assets (id, type, name, origin, tags) VALUES (gen_random_uuid(), 'agent', 'x', 'manual', '{a}')")
        .execute(&mut *c)
        .await;
    assert_eq!(
        sqlstate(r),
        "42501",
        "CHECK functions run with the inserting role's rights"
    );
    c.rollback().await.unwrap();
}
