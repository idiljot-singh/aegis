//! Sessions, CSRF, tokens, limits, headers and audit completeness (handoff C11).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::time::Duration;

use aegis_db::authz::Role;
use aegis_db::sessions::{self, NewSession};
use common::{Cred, Fx, Person, Req, Session, Tenant};
use secrecy::ExposeSecret;
use serde_json::{Value, json};

fn admin(t: &Tenant) -> Person {
    Person {
        user: t.admin.user,
        sub: t.admin.sub.clone(),
        email: t.admin.email.clone(),
    }
}

async fn short_session(fx: &Fx, t: &Tenant, idle: u64, max: u64) -> Session {
    let mut tx = fx.db.begin_tenant(t.id).await.unwrap();
    let s = sessions::create_session(
        &mut tx,
        &common::actor(t.admin.user),
        &NewSession {
            user_id: t.admin.user,
            email: t.admin.email.clone(),
            display_name: "a".into(),
            idle: Duration::from_secs(idle),
            max: Duration::from_secs(max),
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

async fn status(fx: &Fx, r: Req) -> (u16, String) {
    let r = fx.send(r).await;
    (r.status, r.code())
}

#[tokio::test]
async fn sessions_tokens_limits_headers_audit() {
    let fx = common::setup().await;
    let t = fx.tenant("a").await;
    let s = fx.session(t.id, &admin(&t)).await;
    let me = Cred::Session(s.clone());
    let mut secrets = vec![s.cookie.clone(), s.csrf.clone()];

    // ---- sessions and CSRF
    let idle = short_session(&fx, &t, 1, 3600).await;
    let max = short_session(&fx, &t, 3600, 1).await;
    tokio::time::sleep(Duration::from_millis(2100)).await;
    for x in [idle, max] {
        let r = fx
            .send(Req::new("GET", "/api/v1/session").cred(&Cred::Session(x)))
            .await;
        assert_eq!(r.status, 401);
        assert!(
            r.set_cookies()
                .iter()
                .any(|c| c.starts_with("__Host-aegis_session=;"))
        );
    }
    let asset = json!({ "type": "agent", "name": "a" });
    let base = || {
        Req::new("POST", "/api/v1/assets")
            .h("cookie", &format!("__Host-aegis_session={}", s.cookie))
            .json(&asset)
    };
    assert_eq!(
        status(&fx, base().h("origin", common::PUBLIC)).await,
        (403, "csrf_failed".into())
    );
    assert_eq!(
        status(
            &fx,
            base()
                .h("origin", common::PUBLIC)
                .h("x-csrf-token", "wrong")
        )
        .await,
        (403, "csrf_failed".into())
    );
    assert_eq!(
        status(
            &fx,
            base()
                .h("origin", "http://evil.example")
                .h("x-csrf-token", &s.csrf)
        )
        .await,
        (403, "csrf_failed".into())
    );
    assert_eq!(
        fx.send(
            base()
                .h("origin", common::PUBLIC)
                .h("x-csrf-token", &s.csrf)
        )
        .await
        .status,
        201
    );
    // Removed member: 401; demoted member: new role on the next request.
    let gone = fx.member(&t, "gone", Role::Developer).await;
    let gone_s = fx.session(t.id, &gone).await;
    let demoted = fx.member(&t, "demoted", Role::Developer).await;
    let demoted_s = Cred::Session(fx.session(t.id, &demoted).await);
    let post = |c: &Cred| Req::new("POST", "/api/v1/assets").cred(c).json(&asset);
    assert_eq!(fx.send(post(&demoted_s)).await.status, 201);
    let r = fx
        .send(
            Req::new("PATCH", &format!("/api/v1/members/{}", demoted.user))
                .cred(&me)
                .json(&json!({ "role": "auditor" })),
        )
        .await;
    assert_eq!(r.status, 200);
    assert_eq!(fx.send(post(&demoted_s)).await.status, 403);
    assert_eq!(
        fx.send(Req::new("DELETE", &format!("/api/v1/members/{}", gone.user)).cred(&me))
            .await
            .status,
        204
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/tenant").cred(&Cred::Session(gone_s)))
            .await
            .status,
        401
    );

    // ---- tokens
    for bad in [
        "aegis_pat_short",
        "not-a-token",
        &format!("aegis_pat_{}", "!".repeat(43)),
    ] {
        assert_eq!(
            fx.send(Req::new("GET", "/api/v1/tenant").h("authorization", &format!("Bearer {bad}")))
                .await
                .status,
            401
        );
    }
    // Authorization present: the cookie is ignored.
    let r = fx
        .send(
            Req::new("GET", "/api/v1/tenant")
                .h("authorization", "Bearer nope")
                .h("cookie", &format!("__Host-aegis_session={}", s.cookie)),
        )
        .await;
    assert_eq!(r.status, 401);
    let tok = fx.token(&s, &["assets:read"]).await;
    secrets.push(tok.clone());
    let tc = Cred::Token(tok.clone());
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/assets").cred(&tc))
            .await
            .status,
        200
    );
    let prefix = &tok[10..18];
    common::sql(&fx.pg, &format!("UPDATE api_tokens SET created_at = now() - interval '2 days', expires_at = now() - interval '1 day' WHERE display_prefix = '{prefix}'")).await;
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/assets").cred(&tc))
            .await
            .status,
        401
    );
    let tok2 = fx.token(&s, &["assets:read"]).await;
    let list = fx
        .send(Req::new("GET", "/api/v1/tokens").cred(&me))
        .await
        .json();
    let id2 = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["display_prefix"] == tok2[10..18])
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        fx.send(Req::new("DELETE", &format!("/api/v1/tokens/{id2}")).cred(&me))
            .await
            .status,
        204
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/assets").cred(&Cred::Token(tok2)))
            .await
            .status,
        401
    );
    let aud = fx.member(&t, "aud", Role::Auditor).await;
    let aud_s = Cred::Session(fx.session(t.id, &aud).await);
    let r = fx
        .send(
            Req::new("POST", "/api/v1/tokens")
                .cred(&aud_s)
                .json(&json!({ "name": "x", "scopes": ["assets:write"] })),
        )
        .await;
    assert_eq!((r.status, r.code().as_str()), (422, "scope_not_allowed"));
    let all = fx
        .token(&s, &["atlas:read", "assets:read", "assets:write"])
        .await;
    let r = fx
        .send(
            Req::new("POST", "/api/v1/tokens")
                .cred(&Cred::Token(all))
                .json(&json!({ "name": "x", "scopes": ["atlas:read"] })),
        )
        .await;
    assert_eq!(r.status, 403);
    let r = fx
        .send(
            Req::new("POST", "/api/v1/tokens")
                .cred(&me)
                .json(&json!({ "name": "x", "scopes": ["atlas:read"] })),
        )
        .await;
    assert_eq!(r.header("cache-control").as_deref(), Some("no-store"));
    secrets.push(r.json()["secret"].as_str().unwrap().into());

    // ---- body limits, content type, unknown fields
    let big = |n: usize| {
        let pad = n - r#"{"name":""}"#.len();
        Req::new("PATCH", "/api/v1/tenant").cred(&me).raw(
            "application/json",
            format!(r#"{{"name":"{}"}}"#, "a".repeat(pad)).into_bytes(),
        )
    };
    assert_eq!(
        status(&fx, big(64 * 1024 + 1)).await,
        (413, "payload_too_large".into())
    );
    assert_eq!(
        status(&fx, big(64 * 1024)).await,
        (422, "validation_failed".into())
    );
    assert_eq!(
        status(
            &fx,
            Req::new("PATCH", "/api/v1/tenant")
                .cred(&me)
                .raw("text/plain", b"{}".to_vec())
        )
        .await,
        (415, "unsupported_media_type".into())
    );
    assert_eq!(
        status(
            &fx,
            Req::new("PATCH", "/api/v1/tenant")
                .cred(&me)
                .json(&json!({ "name": "x", "extra": 1 }))
        )
        .await
        .0,
        422
    );
    assert_eq!(
        status(
            &fx,
            Req::new("GET", "/api/v1/tenant")
                .cred(&me)
                .raw("application/json", b"{}".to_vec())
        )
        .await
        .0,
        413
    );

    // ---- field limits at their boundaries (ok, then one over)
    let s2 = fx.session(t.id, &admin(&t)).await;
    let me2 = Cred::Session(s2);
    let ok_bad: Vec<(&str, &str, Value, Value)> = vec![
        (
            "PATCH",
            "/api/v1/tenant",
            json!({ "name": "n".repeat(200) }),
            json!({ "name": "n".repeat(201) }),
        ),
        (
            "PATCH",
            "/api/v1/tenant",
            json!({ "name": "line" }),
            json!({ "name": "li\nne" }),
        ),
        (
            "POST",
            "/api/v1/assets",
            json!({ "type": "agent", "name": "n".repeat(200) }),
            json!({ "type": "agent", "name": "n".repeat(201) }),
        ),
        (
            "POST",
            "/api/v1/assets",
            json!({ "type": "agent", "name": "x", "description": "d\n".repeat(2500) }),
            json!({ "type": "agent", "name": "x", "description": "d".repeat(5001) }),
        ),
        (
            "POST",
            "/api/v1/assets",
            json!({ "type": "agent", "name": "x", "tags": (0..20).map(|i| format!("t{i}")).collect::<Vec<_>>() }),
            json!({ "type": "agent", "name": "x", "tags": (0..21).map(|i| format!("t{i}")).collect::<Vec<_>>() }),
        ),
        (
            "POST",
            "/api/v1/assets",
            json!({ "type": "agent", "name": "x", "tags": ["t".repeat(50)] }),
            json!({ "type": "agent", "name": "x", "tags": ["t".repeat(51)] }),
        ),
        (
            "POST",
            "/api/v1/assets",
            json!({ "type": "agent", "name": "x", "tags": ["a", "b"] }),
            json!({ "type": "agent", "name": "x", "tags": ["a", "a"] }),
        ),
        (
            "POST",
            "/api/v1/assets",
            json!({ "type": "agent", "name": "x", "attributes": (0..100).map(|i| (format!("a{i}"), json!(i))).collect::<serde_json::Map<_, _>>() }),
            json!({ "type": "agent", "name": "x", "attributes": (0..101).map(|i| (format!("a{i}"), json!(i))).collect::<serde_json::Map<_, _>>() }),
        ),
        (
            "POST",
            "/api/v1/invitations",
            json!({ "email": format!("{}@e.test", "a".repeat(313)), "role": "developer" }),
            json!({ "email": format!("{}@e.test", "a".repeat(314)), "role": "developer" }),
        ),
        (
            "POST",
            "/api/v1/invitations",
            json!({ "email": "ok@e.test", "role": "developer" }),
            json!({ "email": "a@b@e.test", "role": "developer" }),
        ),
        (
            "POST",
            "/api/v1/tokens",
            json!({ "name": "n".repeat(100), "scopes": ["atlas:read"], "expires_in_days": 365 }),
            json!({ "name": "n".repeat(101), "scopes": ["atlas:read"] }),
        ),
        (
            "POST",
            "/api/v1/tokens",
            json!({ "name": "n", "scopes": ["atlas:read"], "expires_in_days": 1 }),
            json!({ "name": "n", "scopes": ["atlas:read"], "expires_in_days": 366 }),
        ),
        (
            "POST",
            "/api/v1/tokens",
            json!({ "name": "n", "scopes": ["atlas:read", "assets:read"] }),
            json!({ "name": "n", "scopes": ["atlas:read", "atlas:read"] }),
        ),
    ];
    for (m, p, good, bad) in ok_bad {
        let g = fx.send(Req::new(m, p).cred(&me2).json(&good)).await;
        assert!(
            g.status < 300,
            "{m} {p} at limit: {} {}",
            g.status,
            String::from_utf8_lossy(&g.body)
        );
        assert_eq!(
            fx.send(Req::new(m, p).cred(&me2).json(&bad)).await.status,
            422,
            "{m} {p} over limit"
        );
    }
    let q = |v: &str| Req::new("GET", &format!("/api/v1/assets?q={v}")).cred(&me2);
    assert_eq!(fx.send(q(&"q".repeat(100))).await.status, 200);
    assert_eq!(fx.send(q(&"q".repeat(101))).await.status, 422);
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/assets?cursor=@@").cred(&me2))
            .await
            .status,
        422
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/assets?limit=201").cred(&me2))
            .await
            .status,
        422
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/assets/not-a-uuid").cred(&me2))
            .await
            .status,
        404
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/atlas/techniques/AML.X").cred(&me2))
            .await
            .status,
        404
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/atlas/tactics?release=1999.01").cred(&me2))
            .await
            .status,
        404
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/nope").cred(&me2))
            .await
            .status,
        404
    );

    // ---- quota: 50 live tokens per user
    let q_user = fx.member(&t, "quota", Role::Developer).await;
    let q_s = fx.session(t.id, &q_user).await;
    for _ in 0..50 {
        fx.token(&q_s, &["atlas:read"]).await;
    }
    let r = fx
        .send(
            Req::new("POST", "/api/v1/tokens")
                .cred(&Cred::Session(q_s))
                .json(&json!({ "name": "x", "scopes": ["atlas:read"] })),
        )
        .await;
    assert_eq!((r.status, r.code().as_str()), (409, "quota_exceeded"));

    // ---- rate limits
    for i in 0..11 {
        let r = fx
            .send(Req::new("GET", "/api/v1/auth/tenants").ip("192.0.2.10"))
            .await;
        if i < 10 {
            assert_eq!(r.status, 401);
        } else {
            assert_eq!(r.status, 429);
            assert!(r.header("retry-after").is_some());
        }
    }
    for _ in 0..30 {
        assert_eq!(
            fx.send(Req::new("GET", "/api/v1/tenant").ip("192.0.2.11"))
                .await
                .status,
            401
        );
    }
    let r = fx.send(Req::new("GET", "/healthz").ip("192.0.2.11")).await;
    assert_eq!(r.status, 429);
    let rl = Cred::Session(fx.session(t.id, &admin(&t)).await);
    let mut limited = None;
    for i in 0..300 {
        let r = fx.send(Req::new("GET", "/api/v1/tenant").cred(&rl)).await;
        if r.status == 429 {
            limited = Some((i, r.header("retry-after")));
            break;
        }
    }
    let (i, retry) = limited.expect("credential limit");
    assert!(i >= 60, "limited after {i}");
    assert!(retry.is_some());

    // ---- headers on every route, errors and static files
    let doc: Value =
        serde_json::from_str(&std::fs::read_to_string("../../docs/api/openapi.json").unwrap())
            .unwrap();
    let mut checked = 0;
    for (path, item) in doc["paths"].as_object().unwrap() {
        for m in item.as_object().unwrap().keys() {
            let p = path
                .replace("{id}", &common::uuid().to_string())
                .replace("{user_id}", &common::uuid().to_string());
            let r = fx
                .send(Req::new(&m.to_uppercase(), &p).h("origin", "http://evil.example"))
                .await;
            check_headers(&r, false);
            assert_eq!(
                r.header("cache-control").as_deref(),
                Some("no-store"),
                "{m} {path}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 78);
    let html = fx.send(Req::new("GET", "/some/client/route")).await;
    assert_eq!(html.status, 200);
    check_headers(&html, true);
    assert_eq!(html.header("cache-control").as_deref(), Some("no-cache"));
    // Revalidated page keeps the page policy (a 304 has no Content-Type).
    let etag = html.header("etag").expect("etag");
    let again = fx
        .send(Req::new("GET", "/some/client/route").h("if-none-match", &etag))
        .await;
    assert_eq!(again.status, 304);
    check_headers(&again, true);
    let js = fx.send(Req::new("GET", "/assets/app-3f9a2c.js")).await;
    assert_eq!(js.status, 200);
    check_headers(&js, false);
    assert_eq!(
        js.header("cache-control").as_deref(),
        Some("public, max-age=31536000, immutable")
    );
    let pre = fx
        .send(
            Req::new("OPTIONS", "/api/v1/assets")
                .h("origin", "http://evil.example")
                .h("access-control-request-method", "POST"),
        )
        .await;
    check_headers(&pre, false);
    let traversal = fx.send(Req::new("GET", "/../Cargo.toml")).await;
    assert!(!String::from_utf8_lossy(&traversal.body).contains("[package]"));

    // ---- audit completeness: each successful change writes exactly one row with its action
    let a = Cred::Session(fx.session(t.id, &admin(&t)).await);
    let mk = |m: &str, p: &str| Req::new(m, p).cred(&a);
    let asset_id = fx
        .send(mk("POST", "/api/v1/assets").json(&json!({ "type": "agent", "name": "audit" })))
        .await
        .json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let tool_id = fx
        .send(mk("POST", "/api/v1/assets").json(&json!({ "type": "tool", "name": "tool" })))
        .await
        .json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let victim = fx.member(&t, "victim", Role::Developer).await;
    let steps: Vec<(&str, Req)> = vec![
        (
            "tenant.update",
            mk("PATCH", "/api/v1/tenant").json(&json!({ "name": "Renamed" })),
        ),
        (
            "member.invite",
            mk("POST", "/api/v1/invitations")
                .json(&json!({ "email": "inv@example.test", "role": "auditor" })),
        ),
        (
            "member.role_change",
            mk("PATCH", &format!("/api/v1/members/{}", victim.user))
                .json(&json!({ "role": "auditor" })),
        ),
        (
            "member.remove",
            mk("DELETE", &format!("/api/v1/members/{}", victim.user)),
        ),
        (
            "token.create",
            mk("POST", "/api/v1/tokens").json(&json!({ "name": "a", "scopes": ["atlas:read"] })),
        ),
        (
            "asset.create",
            mk("POST", "/api/v1/assets").json(&json!({ "type": "agent", "name": "b" })),
        ),
        (
            "asset.update",
            mk("PATCH", &format!("/api/v1/assets/{asset_id}")).json(&json!({ "name": "c" })),
        ),
        (
            "asset.update",
            mk("PATCH", &format!("/api/v1/assets/{asset_id}/attributes"))
                .json(&json!({ "attributes": { "autonomy": "autonomous" } })),
        ),
        (
            "asset_link.create",
            mk("POST", "/api/v1/asset-links")
                .json(&json!({ "from_asset_id": asset_id, "rel": "uses", "to_asset_id": tool_id })),
        ),
        (
            "assessment.run",
            mk("POST", &format!("/api/v1/assets/{asset_id}/assessments")),
        ),
    ];
    for (action, req) in steps {
        audit_step(&fx, &t, action, req).await;
    }
    // Revocations and deletions need the IDs created above.
    let inv = fx
        .send(mk("GET", "/api/v1/invitations?status=open"))
        .await
        .json()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    audit_step(
        &fx,
        &t,
        "member.invite_revoke",
        mk("DELETE", &format!("/api/v1/invitations/{inv}")),
    )
    .await;
    let tok = fx.send(mk("GET", "/api/v1/tokens")).await.json()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    audit_step(
        &fx,
        &t,
        "token.revoke",
        mk("DELETE", &format!("/api/v1/tokens/{tok}")),
    )
    .await;
    let tok = fx.send(mk("GET", "/api/v1/admin/tokens")).await.json()["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["revoked_at"].is_null())
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    audit_step(
        &fx,
        &t,
        "token.revoke",
        mk("DELETE", &format!("/api/v1/admin/tokens/{tok}")),
    )
    .await;
    let link = fx
        .send(mk("GET", &format!("/api/v1/assets/{asset_id}/links")))
        .await
        .json()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    audit_step(
        &fx,
        &t,
        "asset_link.delete",
        mk("DELETE", &format!("/api/v1/asset-links/{link}")),
    )
    .await;
    // Reads after the assessment: profile, findings with engine detail, snapshots.
    let prof = fx
        .send(mk("GET", &format!("/api/v1/assets/{asset_id}/profile")))
        .await;
    assert_eq!(prof.status, 200);
    // The link was deleted after the assessment, so the profile is out of date.
    assert_eq!(prof.json()["is_current"], false);
    assert_eq!(prof.json()["stale_reasons"], json!(["inputs_changed"]));
    let f = fx.send(mk("GET", "/api/v1/findings")).await.json();
    assert_eq!(f["items"][0]["rule_title"], "Stub rule");
    assert_eq!(f["items"][0]["technique_name"], "LLM Prompt Injection");
    assert_eq!(
        fx.send(mk("GET", "/api/v1/snapshots")).await.json()["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    audit_step(
        &fx,
        &t,
        "asset.delete",
        mk("DELETE", &format!("/api/v1/assets/{asset_id}")),
    )
    .await;
    let out = fx.session(t.id, &admin(&t)).await;
    audit_step(
        &fx,
        &t,
        "auth.logout",
        Req::new("POST", "/api/v1/auth/logout").cred(&Cred::Session(out)),
    )
    .await;

    common::assert_no_secrets(&secrets);
}

async fn audit_step(fx: &Fx, t: &Tenant, action: &str, req: Req) {
    let all = common::audit_count(&fx.db, t.id, "").await;
    let one = common::audit_count(&fx.db, t.id, action).await;
    let r = fx.send(req).await;
    assert!(
        r.status < 300,
        "{action}: {} {}",
        r.status,
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(
        common::audit_count(&fx.db, t.id, "").await,
        all + 1,
        "{action}"
    );
    assert_eq!(
        common::audit_count(&fx.db, t.id, action).await,
        one + 1,
        "{action}"
    );
}

fn check_headers(r: &common::Resp, html: bool) {
    let h = |k: &str| r.header(k);
    assert_eq!(h("x-content-type-options").as_deref(), Some("nosniff"));
    assert_eq!(h("referrer-policy").as_deref(), Some("no-referrer"));
    assert_eq!(h("x-frame-options").as_deref(), Some("DENY"));
    assert_eq!(
        h("cross-origin-opener-policy").as_deref(),
        Some("same-origin")
    );
    assert_eq!(
        h("cross-origin-resource-policy").as_deref(),
        Some("same-origin")
    );
    assert!(h("permissions-policy").is_some());
    assert!(h("x-request-id").is_some());
    assert!(h("strict-transport-security").is_none(), "http public URL");
    let csp = h("content-security-policy").unwrap();
    assert_eq!(csp.contains("script-src 'self'"), html);
    assert!(csp.contains("frame-ancestors 'none'"));
    assert!(
        r.headers
            .keys()
            .all(|k| !k.as_str().starts_with("access-control-"))
    );
}
