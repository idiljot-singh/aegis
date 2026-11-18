//! Phase 1 exit test (handoff C11): the five reference cases registered through the API in two
//! tenants, tenant isolation over every ID kind, and identical profiles apart from IDs.
//!
//! Runs the real compiled-in engine; each focus agent's profile is compared with the Curator's
//! reference result in `rules/reference-agents/*/expected.yaml` (the same file the engine's insta
//! snapshots are checked against).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeMap;

use aegis_db::authz::Scope;
use common::{Cred, Fx, Person, Req, Tenant};
use serde_json::{Value, json};

const CASES: &[&str] = &[
    "ra-1-support-inbox",
    "ra-2-coding-agent",
    "ra-3-research-summariser",
    "ra-4-payments-ops",
    "ra-5-public-chatbot",
];

fn admin(t: &Tenant) -> Person {
    Person {
        user: t.admin.user,
        sub: t.admin.sub.clone(),
        email: t.admin.email.clone(),
    }
}

/// Register every case; returns (file ID to UUID, normalised profiles by focus file ID).
async fn register(fx: &Fx, t: &Tenant) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let mut ids = BTreeMap::new();
    let mut profiles = BTreeMap::new();
    for case in CASES {
        let s = Cred::Session(fx.session(t.id, &admin(t)).await);
        let text =
            std::fs::read_to_string(format!("../../rules/reference-agents/{case}/input.yaml"))
                .unwrap();
        let doc: Value = serde_saphyr::from_str(&text).unwrap();
        let mut agents = Vec::new();
        for a in doc["assets"].as_array().unwrap() {
            let r = fx
                .send(
                    Req::new("POST", "/api/v1/assets")
                        .cred(&s)
                        .json(&json!({ "type": a["type"], "name": a["name"], "tags": [case] })),
                )
                .await;
            assert_eq!(r.status, 201, "{}", String::from_utf8_lossy(&r.body));
            let id = r.json()["id"].as_str().unwrap().to_owned();
            if let Some(attrs) = a.get("attributes") {
                let r = fx
                    .send(
                        Req::new("PATCH", &format!("/api/v1/assets/{id}/attributes"))
                            .cred(&s)
                            .json(&json!({ "attributes": attrs })),
                    )
                    .await;
                assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
            }
            let file_id = a["id"].as_str().unwrap().to_owned();
            if a["type"] == "agent" {
                agents.push(file_id.clone());
            }
            ids.insert(file_id, id);
        }
        for l in doc["links"].as_array().into_iter().flatten() {
            let r = fx
                .send(
                    Req::new("POST", "/api/v1/asset-links")
                        .cred(&s)
                        .json(&json!({
                            "from_asset_id": ids[l["from"].as_str().unwrap()],
                            "rel": l["rel"],
                            "to_asset_id": ids[l["to"].as_str().unwrap()],
                        })),
                )
                .await;
            assert_eq!(r.status, 201, "{}", String::from_utf8_lossy(&r.body));
        }
        for f in agents {
            let r = fx
                .send(Req::new("POST", &format!("/api/v1/assets/{}/assessments", ids[&f])).cred(&s))
                .await;
            assert_eq!(r.status, 201, "{}", String::from_utf8_lossy(&r.body));
            let mut p = r.json()["profile"].clone();
            p["assessment"]["id"] = json!("-");
            p["assessment"]["created_at"] = json!("-");
            let mut text = p.to_string();
            for (file_id, uuid) in &ids {
                text = text.replace(uuid.as_str(), file_id);
            }
            let got = summary(&serde_json::from_str(&text).unwrap());
            assert_eq!(
                got,
                expected(case, &f),
                "{case} {f}: profile differs from the golden result"
            );
            profiles.insert(f, text);
        }
    }
    (ids, profiles)
}

/// The handoff's compared fields of a profile (IDs already mapped back to file IDs).
fn summary(p: &Value) -> Value {
    let me = p["asset"]["id"].as_str().unwrap();
    let mut qs: Vec<String> = p["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| {
            let (id, at) = (q["subject"]["asset_id"].as_str().unwrap(), &q["attribute"]);
            let at = at.as_str().unwrap();
            if id == me {
                at.to_owned()
            } else {
                format!("{}:{id}.{at}", q["subject"]["type"].as_str().unwrap())
            }
        })
        .collect();
    qs.sort();
    let techniques: Vec<Value> = p["techniques"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            json!({ "technique": t["technique_id"], "status": t["status"],
                          "rules": t["rule_ids"], "score": t["score"]["residual"] })
        })
        .collect();
    json!({ "score": p["score"]["total"], "potential": p["score"]["potential"],
            "rating": p["score"]["rating"], "techniques": techniques, "questions": qs })
}

/// The same fields from the Curator's expected result for `asset` in `case`.
fn expected(case: &str, asset: &str) -> Value {
    let text =
        std::fs::read_to_string(format!("../../rules/reference-agents/{case}/expected.yaml"))
            .unwrap();
    let all: Vec<Value> = serde_saphyr::from_str(&text).unwrap();
    let e = all.into_iter().find(|e| e["asset"] == asset).unwrap();
    let mut qs: Vec<String> = e["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|q| q.as_str().unwrap().to_owned())
        .collect();
    qs.sort();
    let techniques: Vec<Value> = e["techniques"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| {
            json!({ "technique": t["technique"], "status": t["status"],
                          "rules": t["rules"], "score": t["score"] })
        })
        .collect();
    json!({ "score": e["score"], "potential": e["potential"], "rating": e["rating"],
            "techniques": techniques, "questions": qs })
}

#[tokio::test]
async fn phase1_exit() {
    let fx = common::setup_with(aegis_api::engine::handle().unwrap()).await;
    let a = fx.tenant("a").await;
    let b = fx.tenant("b").await;
    let a_s = fx.session(a.id, &admin(&a)).await;
    let b_s = fx.session(b.id, &admin(&b)).await;
    let all: Vec<&str> = Scope::ALL.iter().map(|s| s.as_str()).collect();
    let a_tok = fx.token(&a_s, &all).await;
    let b_tok = fx.token(&b_s, &all).await;
    let mut secrets = vec![
        a_s.cookie.clone(),
        a_s.csrf.clone(),
        b_s.cookie.clone(),
        a_tok.clone(),
        b_tok.clone(),
    ];

    let (a_ids, a_profiles) = register(&fx, &a).await;
    assert!(
        a_profiles.len() == 6,
        "every agent of the five cases assessed"
    );

    // A's IDs of every kind.
    let ac = Cred::Session(fx.session(a.id, &admin(&a)).await);
    let get = |p: String, c: &Cred| Req::new("GET", &p).cred(c);
    let asset = a_ids.values().next().unwrap().clone();
    let agent = a_ids[a_profiles.keys().next().unwrap()].clone();
    let link = fx
        .send(get(format!("/api/v1/assets/{agent}/links"), &ac))
        .await
        .json()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let assessment = fx
        .send(get(format!("/api/v1/assets/{agent}/assessments"), &ac))
        .await
        .json()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let r = fx
        .send(
            Req::new("POST", "/api/v1/invitations")
                .cred(&ac)
                .json(&json!({ "email": "x@example.test", "role": "auditor" })),
        )
        .await;
    let invitation = r.json()["id"].as_str().unwrap().to_owned();
    let token = fx.send(get("/api/v1/tokens".into(), &ac)).await.json()["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let member = a.admin.user.to_string();
    let a_secret_ids = [
        &asset,
        &agent,
        &link,
        &assessment,
        &invitation,
        &token,
        &member,
    ];

    // As B, by session and by token: every route on A's IDs is 404.
    let b_asset = fx
        .send(
            Req::new("POST", "/api/v1/assets")
                .cred(&Cred::Session(b_s.clone()))
                .json(&json!({ "type": "agent", "name": "b" })),
        )
        .await
        .json()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for bc in [Cred::Session(b_s.clone()), Cred::Token(b_tok.clone())] {
        let session = matches!(bc, Cred::Session(_));
        let mut reqs = vec![
            get(format!("/api/v1/assets/{asset}"), &bc),
            Req::new("PATCH", &format!("/api/v1/assets/{asset}"))
                .cred(&bc)
                .json(&json!({ "name": "x" })),
            Req::new("PATCH", &format!("/api/v1/assets/{asset}/attributes"))
                .cred(&bc)
                .json(&json!({ "attributes": { "autonomy": "autonomous" } })),
            get(format!("/api/v1/assets/{asset}/links"), &bc),
            Req::new("POST", &format!("/api/v1/assets/{agent}/assessments")).cred(&bc),
            get(format!("/api/v1/assets/{agent}/assessments"), &bc),
            get(format!("/api/v1/assets/{agent}/profile"), &bc),
            get(format!("/api/v1/assessments/{assessment}"), &bc),
            Req::new("DELETE", &format!("/api/v1/asset-links/{link}")).cred(&bc),
            Req::new("DELETE", &format!("/api/v1/assets/{asset}")).cred(&bc),
            Req::new("POST", "/api/v1/asset-links")
                .cred(&bc)
                .json(&json!({ "from_asset_id": b_asset, "rel": "uses", "to_asset_id": agent })),
        ];
        if session {
            reqs.extend([
                Req::new("DELETE", &format!("/api/v1/invitations/{invitation}")).cred(&bc),
                Req::new("PATCH", &format!("/api/v1/members/{member}"))
                    .cred(&bc)
                    .json(&json!({ "role": "auditor" })),
                Req::new("DELETE", &format!("/api/v1/members/{member}")).cred(&bc),
                Req::new("DELETE", &format!("/api/v1/tokens/{token}")).cred(&bc),
                Req::new("DELETE", &format!("/api/v1/admin/tokens/{token}")).cred(&bc),
            ]);
        }
        for r in reqs {
            let (m, p) = (r.method.clone(), r.path.clone());
            assert_eq!(fx.send(r).await.status, 404, "{m} {p} as B");
        }
        // Lists show none of A's records.
        let mut lists = vec![
            "/api/v1/assets",
            "/api/v1/findings",
            "/api/v1/snapshots",
            "/api/v1/audit-log",
        ];
        if session {
            lists.extend([
                "/api/v1/members",
                "/api/v1/invitations",
                "/api/v1/tokens",
                "/api/v1/admin/tokens",
            ]);
        }
        for l in lists {
            let r = fx.send(get(l.into(), &bc)).await;
            assert_eq!(r.status, 200, "{l}");
            let text = String::from_utf8_lossy(&r.body).into_owned();
            for id in a_secret_ids
                .iter()
                .chain(a_ids.values().collect::<Vec<_>>().iter())
            {
                assert!(!text.contains(id.as_str()), "{l} as B shows an A record");
            }
        }
    }
    // A is untouched.
    assert_eq!(
        fx.send(get(format!("/api/v1/assets/{asset}"), &ac))
            .await
            .status,
        200
    );
    assert_eq!(
        fx.send(get(format!("/api/v1/assets/{agent}/profile"), &ac))
            .await
            .status,
        200
    );

    // Same cases in B: identical profiles apart from IDs.
    let (_, b_profiles) = register(&fx, &b).await;
    assert_eq!(a_profiles, b_profiles);

    secrets.push(b_s.csrf.clone());
    common::assert_no_secrets(&secrets);
}
