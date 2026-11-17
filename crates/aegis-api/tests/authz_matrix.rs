//! Authorisation matrix (handoff C8): every operation of `docs/api/openapi.json` as every role and
//! with tokens holding and lacking the needed scope.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeSet;

use aegis_db::authz::{Permission, Role, Scope, role_allows};
use common::{Cred, Fx, Req, uuid};
use serde_json::{Value, json};

/// C8, row by row.
const C8: &[(&str, &str, &str)] = &[
    ("GET", "/healthz", "public"),
    ("GET", "/readyz", "public"),
    ("GET", "/api/v1/auth/login", "public"),
    ("GET", "/api/v1/auth/callback", "public"),
    ("GET", "/api/v1/auth/tenants", "public"),
    ("POST", "/api/v1/auth/select-tenant", "public"),
    ("POST", "/api/v1/auth/logout", "authenticated"),
    ("GET", "/api/v1/session", "authenticated"),
    ("GET", "/api/v1/tenant", "authenticated"),
    ("PATCH", "/api/v1/tenant", "tenant:configure"),
    ("GET", "/api/v1/members", "members:manage"),
    ("PATCH", "/api/v1/members/{user_id}", "members:manage"),
    ("DELETE", "/api/v1/members/{user_id}", "members:manage"),
    ("GET", "/api/v1/invitations", "members:manage"),
    ("POST", "/api/v1/invitations", "members:manage"),
    ("DELETE", "/api/v1/invitations/{id}", "members:manage"),
    ("GET", "/api/v1/tokens", "tokens:own"),
    ("POST", "/api/v1/tokens", "tokens:own"),
    ("DELETE", "/api/v1/tokens/{id}", "tokens:own"),
    ("GET", "/api/v1/admin/tokens", "tokens:manage_all"),
    ("DELETE", "/api/v1/admin/tokens/{id}", "tokens:manage_all"),
    ("GET", "/api/v1/vocabulary", "assets:read"),
    ("GET", "/api/v1/rule-set", "assessments:read"),
    ("GET", "/api/v1/rule-set/rules", "assessments:read"),
    ("GET", "/api/v1/atlas/releases", "atlas:read"),
    ("GET", "/api/v1/atlas/tactics", "atlas:read"),
    ("GET", "/api/v1/atlas/techniques", "atlas:read"),
    ("GET", "/api/v1/atlas/techniques/{id}", "atlas:read"),
    ("GET", "/api/v1/atlas/mitigations", "atlas:read"),
    ("GET", "/api/v1/atlas/mitigations/{id}", "atlas:read"),
    ("GET", "/api/v1/atlas/case-studies", "atlas:read"),
    ("GET", "/api/v1/atlas/case-studies/{id}", "atlas:read"),
    ("GET", "/api/v1/atlas/resolve/{id}", "atlas:read"),
    ("GET", "/api/v1/assets", "assets:read"),
    ("POST", "/api/v1/assets", "assets:write"),
    ("GET", "/api/v1/assets/{id}", "assets:read"),
    ("PATCH", "/api/v1/assets/{id}", "assets:write"),
    ("DELETE", "/api/v1/assets/{id}", "assets:write"),
    ("PATCH", "/api/v1/assets/{id}/attributes", "assets:write"),
    ("GET", "/api/v1/assets/{id}/links", "assets:read"),
    ("POST", "/api/v1/asset-links", "assets:write"),
    ("DELETE", "/api/v1/asset-links/{id}", "assets:write"),
    ("POST", "/api/v1/assets/{id}/assessments", "assessments:run"),
    ("GET", "/api/v1/assets/{id}/assessments", "assessments:read"),
    ("GET", "/api/v1/assets/{id}/profile", "assessments:read"),
    ("GET", "/api/v1/assessments/{id}", "assessments:read"),
    ("GET", "/api/v1/findings", "assessments:read"),
    ("GET", "/api/v1/snapshots", "assessments:read"),
    ("GET", "/api/v1/audit-log", "audit:read"),
];

fn openapi_ops() -> BTreeSet<(String, String, String)> {
    let doc: Value =
        serde_json::from_str(&std::fs::read_to_string("../../docs/api/openapi.json").unwrap())
            .unwrap();
    let mut ops = BTreeSet::new();
    for (path, item) in doc["paths"].as_object().unwrap() {
        for (m, op) in item.as_object().unwrap() {
            let perm = op["x-aegis-permission"]
                .as_str()
                .unwrap_or_else(|| panic!("{m} {path} lacks x-aegis-permission"));
            ops.insert((m.to_uppercase(), path.clone(), perm.to_owned()));
        }
    }
    ops
}

fn request(method: &str, path: &str) -> Req {
    let atlas = path.contains("/atlas/");
    let id = if path.contains("/mitigations/") {
        "AML.M0000".to_owned()
    } else if path.contains("/case-studies/") {
        "AML.CS0000".to_owned()
    } else if atlas {
        "AML.T0051".to_owned()
    } else {
        uuid().to_string()
    };
    let p = path.replace("{id}", &id).replace("{user_id}", &id);
    let body = match (method, path) {
        ("PATCH", "/api/v1/tenant") => Some(json!({ "name": "Tenant a" })),
        ("PATCH", "/api/v1/members/{user_id}") => Some(json!({ "role": "developer" })),
        ("POST", "/api/v1/invitations") => {
            Some(json!({ "email": format!("{}@example.test", uuid()), "role": "developer" }))
        }
        ("POST", "/api/v1/tokens") => Some(json!({ "name": "m", "scopes": ["atlas:read"] })),
        ("POST", "/api/v1/assets") => Some(json!({ "type": "agent", "name": "m" })),
        ("PATCH", "/api/v1/assets/{id}") => Some(json!({ "name": "m" })),
        ("PATCH", "/api/v1/assets/{id}/attributes") => Some(json!({ "attributes": {} })),
        ("POST", "/api/v1/asset-links") => {
            Some(json!({ "from_asset_id": uuid(), "rel": "uses", "to_asset_id": uuid() }))
        }
        ("POST", "/api/v1/auth/select-tenant") => Some(json!({ "tenant_id": uuid() })),
        _ => None,
    };
    let r = Req::new(method, &p);
    match body {
        Some(b) => r.json(&b),
        None => r,
    }
}

fn allowed(status: u16) -> bool {
    status != 401 && status != 403 && status != 429 && status < 500
}

#[tokio::test]
async fn authorisation_matrix() {
    // The document and the table agree.
    let ops = openapi_ops();
    let names: BTreeSet<&str> = Permission::ALL
        .iter()
        .map(|p| p.as_str())
        .chain(["public", "authenticated"])
        .collect();
    for (_, _, p) in &ops {
        assert!(names.contains(p.as_str()), "unknown permission {p}");
    }
    let table: BTreeSet<(String, String, String)> = C8
        .iter()
        .map(|(m, p, x)| (m.to_string(), p.to_string(), x.to_string()))
        .collect();
    assert_eq!(ops, table, "OpenAPI operations differ from C8");

    let fx: Fx = common::setup().await;
    let t = fx.tenant("a").await;
    let people = [
        (Role::Admin, None),
        (Role::SecurityAnalyst, Some("analyst")),
        (Role::Developer, Some("developer")),
        (Role::Auditor, Some("auditor")),
    ];
    let mut sessions = Vec::new();
    let mut persons = Vec::new();
    for (role, k) in people {
        let p = match k {
            None => common::Person {
                user: t.admin.user,
                sub: t.admin.sub.clone(),
                email: t.admin.email.clone(),
            },
            Some(k) => fx.member(&t, k, role).await,
        };
        sessions.push((role, fx.session(t.id, &p).await));
        persons.push(p);
    }
    let setup = fx.session(t.id, &persons[0]).await;
    let all: Vec<&str> = Scope::ALL.iter().map(|s| s.as_str()).collect();
    let all_token = fx.token(&setup, &all).await;
    let mut only = std::collections::BTreeMap::new();
    let mut but = std::collections::BTreeMap::new();
    for s in Scope::ALL {
        only.insert(s.as_str(), fx.token(&setup, &[s.as_str()]).await);
        let rest: Vec<&str> = all.iter().copied().filter(|x| *x != s.as_str()).collect();
        but.insert(s.as_str(), fx.token(&setup, &rest).await);
    }

    let mut forbidden = 0usize;
    for (method, path, perm) in C8 {
        let call = |c: Cred| {
            let fx = &fx;
            async move { fx.send(request(method, path).cred(&c)).await }
        };
        if *perm == "public" {
            let r = fx
                .send(request(method, path).h("origin", common::PUBLIC))
                .await;
            assert_ne!(r.status, 403, "{method} {path} public");
            continue;
        }
        let r = call(Cred::None).await;
        assert_eq!(r.status, 401, "{method} {path} anonymous");

        for (role, s) in &sessions {
            let s = if *path == "/api/v1/auth/logout" {
                let i = sessions.iter().position(|(r, _)| r == role).unwrap();
                fx.session(t.id, &persons[i]).await
            } else {
                s.clone()
            };
            let r = call(Cred::Session(s)).await;
            let deny = Permission::ALL
                .iter()
                .find(|p| p.as_str() == *perm)
                .is_some_and(|p| !role_allows(*role, *p));
            if deny {
                assert_eq!(
                    (r.status, r.code().as_str()),
                    (403, "forbidden"),
                    "{method} {path} as {role:?}"
                );
                forbidden += 1;
            } else {
                assert!(
                    allowed(r.status),
                    "{method} {path} as {role:?}: {}",
                    r.status
                );
            }
        }

        match *perm {
            "authenticated" if *path == "/api/v1/auth/logout" => {
                assert_eq!(call(Cred::Token(all_token.clone())).await.status, 401);
            }
            "authenticated" => {
                let r = call(Cred::Token(only["atlas:read"].clone())).await;
                assert!(allowed(r.status), "{method} {path} token: {}", r.status);
            }
            p if Scope::parse(p).is_some() => {
                let r = call(Cred::Token(only[p].clone())).await;
                assert!(allowed(r.status), "{method} {path} with {p}: {}", r.status);
                let r = call(Cred::Token(but[p].clone())).await;
                assert_eq!(r.status, 403, "{method} {path} without {p}");
                forbidden += 1;
            }
            _ => {
                let r = call(Cred::Token(all_token.clone())).await;
                assert_eq!(r.status, 403, "{method} {path} token never");
                forbidden += 1;
            }
        }
    }

    // A token whose owner is demoted loses the permission; a removed owner's token is 401.
    let admin = common::Cred::Session(setup.clone());
    let dev = fx.session(t.id, &persons[2]).await;
    let dev_token = fx.token(&dev, &["assets:write", "assets:read"]).await;
    let analyst = fx.session(t.id, &persons[1]).await;
    let analyst_token = fx.token(&analyst, &["assets:read"]).await;
    let r = fx
        .send(
            Req::new("PATCH", &format!("/api/v1/members/{}", persons[2].user))
                .cred(&admin)
                .json(&json!({ "role": "auditor" })),
        )
        .await;
    assert_eq!(r.status, 200);
    let r = fx
        .send(
            Req::new("POST", "/api/v1/assets")
                .cred(&Cred::Token(dev_token))
                .json(&json!({ "type": "agent", "name": "x" })),
        )
        .await;
    assert_eq!(r.status, 403);
    forbidden += 1;
    let r = fx
        .send(Req::new("DELETE", &format!("/api/v1/members/{}", persons[1].user)).cred(&admin))
        .await;
    assert_eq!(r.status, 204);
    let r = fx
        .send(Req::new("GET", "/api/v1/assets").cred(&Cred::Token(analyst_token)))
        .await;
    assert_eq!(r.status, 401);

    // Every 403 has its authz.denied row.
    assert_eq!(
        common::audit_count(&fx.db, t.id, "authz.denied").await,
        forbidden
    );
}
