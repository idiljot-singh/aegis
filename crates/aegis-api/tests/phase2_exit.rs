//! Phase 2 exit test, API form (handoff Z1): RA-1 registered and assessed with the real engine,
//! a control closed with evidence by a developer and verified by an analyst, the heatmap and
//! verdict follow, an auditor exports the report and downloads the evidence, and tenant B sees
//! nothing of it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use aegis_db::authz::{Role, Scope};
use common::{Cred, Fx, Person, Req, Tenant};
use serde_json::{Value, json};

fn admin(t: &Tenant) -> Person {
    Person {
        user: t.admin.user,
        sub: t.admin.sub.clone(),
        email: t.admin.email.clone(),
    }
}

fn body(r: &common::Resp) -> String {
    String::from_utf8_lossy(&r.body).into_owned()
}

/// Register RA-1 and assess its agent; returns the agent's ID.
async fn register_ra1(fx: &Fx, s: &Cred) -> String {
    let text =
        std::fs::read_to_string("../../rules/reference-agents/ra-1-support-inbox/input.yaml")
            .unwrap();
    let doc: Value = serde_saphyr::from_str(&text).unwrap();
    let mut ids = std::collections::BTreeMap::new();
    let mut agent = None;
    for a in doc["assets"].as_array().unwrap() {
        let r = fx
            .send(
                Req::new("POST", "/api/v1/assets")
                    .cred(s)
                    .json(&json!({ "type": a["type"], "name": a["name"] })),
            )
            .await;
        assert_eq!(r.status, 201, "{}", body(&r));
        let id = r.json()["id"].as_str().unwrap().to_owned();
        if let Some(attrs) = a.get("attributes") {
            let r = fx
                .send(
                    Req::new("PATCH", &format!("/api/v1/assets/{id}/attributes"))
                        .cred(s)
                        .json(&json!({ "attributes": attrs })),
                )
                .await;
            assert_eq!(r.status, 200, "{}", body(&r));
        }
        if a["type"] == "agent" && agent.is_none() {
            agent = Some(id.clone());
        }
        ids.insert(a["id"].as_str().unwrap().to_owned(), id);
    }
    for l in doc["links"].as_array().into_iter().flatten() {
        let r = fx
            .send(
                Req::new("POST", "/api/v1/asset-links")
                    .cred(s)
                    .json(&json!({
                        "from_asset_id": ids[l["from"].as_str().unwrap()],
                        "rel": l["rel"],
                        "to_asset_id": ids[l["to"].as_str().unwrap()],
                    })),
            )
            .await;
        assert_eq!(r.status, 201, "{}", body(&r));
    }
    let agent = agent.unwrap();
    let r = fx
        .send(Req::new("POST", &format!("/api/v1/assets/{agent}/assessments")).cred(s))
        .await;
    assert_eq!(r.status, 201, "{}", body(&r));
    agent
}

fn cell<'a>(h: &'a Value, t: &str) -> &'a Value {
    h["cells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["technique_id"] == t)
        .unwrap()
}

const BOUNDARY: &str = "z1-boundary-91af";

fn pdf_upload(path: &str, c: &Cred, pdf: &[u8]) -> Req {
    let mut b = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\nPolicy\r\n\
         --{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"policy.pdf\"\r\n\r\n"
    )
    .into_bytes();
    b.extend_from_slice(pdf);
    b.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    Req::new("POST", path)
        .cred(c)
        .raw(&format!("multipart/form-data; boundary={BOUNDARY}"), b)
}

#[tokio::test]
async fn phase2_exit() {
    let fx = common::setup_with(aegis_api::engine::handle().unwrap()).await;
    let a = fx.tenant("a").await;
    let b = fx.tenant("b").await;
    let adm = Cred::Session(fx.session(a.id, &admin(&a)).await);
    let analyst = fx.member(&a, "analyst", Role::SecurityAnalyst).await;
    let dev = fx.member(&a, "developer", Role::Developer).await;
    let aud = fx.member(&a, "auditor", Role::Auditor).await;
    let an = Cred::Session(fx.session(a.id, &analyst).await);
    let de = Cred::Session(fx.session(a.id, &dev).await);
    let au = Cred::Session(fx.session(a.id, &aud).await);
    let get = |p: &str, c: &Cred| Req::new("GET", p).cred(c);

    // 1. RA-1 and its review.
    let agent = register_ra1(&fx, &adm).await;
    let r = fx
        .send(get(&format!("/api/v1/assets/{agent}/review"), &an))
        .await;
    assert_eq!(r.status, 200, "{}", body(&r));
    let rv = r.json();
    let verdict0 = rv["decision"]["verdict"].as_str().unwrap().to_owned();
    assert_ne!(verdict0, "not_assessed");
    let fix = rv["fixes"][0].clone();
    let m = fix["mitigation_id"].as_str().unwrap().to_owned();
    let t = fix["effects"][0]["technique_id"]
        .as_str()
        .unwrap()
        .to_owned();

    // 2. The control for the top fix; the technique is exposed and undefended.
    let r = fx
        .send(get(
            &format!("/api/v1/controls?asset_id={agent}&mitigation_id={m}"),
            &de,
        ))
        .await;
    assert_eq!(r.status, 200, "{}", body(&r));
    let c = r.json()["items"][0]["id"].as_str().unwrap().to_owned();
    let h = fx.send(get("/api/v1/heatmap", &an)).await.json();
    assert!(cell(&h, &t)["applies"].as_i64().unwrap() >= 1);
    let defended0 = cell(&h, &t)["defended"].as_i64().unwrap();
    let ha = fx
        .send(get(&format!("/api/v1/heatmap?asset_id={agent}"), &an))
        .await
        .json();
    assert_eq!(cell(&ha, &t)["f"], 4);
    let residual0 = cell(&ha, &t)["residual"].as_i64().unwrap();

    // 3. Developer: evidence first, then implemented.
    let progress = |s: &str, cr: &Cred| {
        Req::new("POST", &format!("/api/v1/controls/{c}/progress"))
            .cred(cr)
            .json(&json!({ "status": s }))
    };
    let r = fx.send(progress("implemented", &de)).await;
    assert_eq!((r.status, r.code().as_str()), (409, "evidence_required"));
    let pdf = b"%PDF-1.4\n% z1 evidence\n%%EOF\n".to_vec();
    let r = fx
        .send(pdf_upload(
            &format!("/api/v1/controls/{c}/evidence/file"),
            &de,
            &pdf,
        ))
        .await;
    assert_eq!(r.status, 201, "{}", body(&r));
    let ev = r.json()["id"].as_str().unwrap().to_owned();
    let r = fx
        .send(
            Req::new("POST", &format!("/api/v1/controls/{c}/evidence/link"))
                .cred(&de)
                .json(&json!({ "title": "Ticket", "url": "https://tickets.example.test/T-1" })),
        )
        .await;
    assert_eq!(r.status, 201, "{}", body(&r));
    let r = fx.send(progress("implemented", &de)).await;
    assert_eq!(r.status, 200, "{}", body(&r));
    let r = fx
        .send(get(&format!("/api/v1/assets/{agent}/assessments"), &an))
        .await
        .json();
    assert!(
        r["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["trigger"] == "control_change"),
        "a control_change assessment"
    );
    let h = fx.send(get("/api/v1/heatmap", &an)).await.json();
    assert_eq!(cell(&h, &t)["defended"].as_i64().unwrap(), defended0 + 1);
    let ha = fx
        .send(get(&format!("/api/v1/heatmap?asset_id={agent}"), &an))
        .await
        .json();
    assert_eq!(cell(&ha, &t)["f"], 2);
    assert!(cell(&ha, &t)["residual"].as_i64().unwrap() < residual0);
    let s = fx.send(get("/api/v1/snapshots?limit=1", &an)).await.json();
    assert!(s["items"][0]["controls_implemented"].as_i64().unwrap() >= 1);

    // 4. Verify: developer 403, analyst 200, f = 1.
    let verify = |cr: &Cred| {
        Req::new("PATCH", &format!("/api/v1/controls/{c}"))
            .cred(cr)
            .json(&json!({ "status": "verified" }))
    };
    assert_eq!(fx.send(verify(&de)).await.status, 403);
    let r = fx.send(verify(&an)).await;
    assert_eq!(r.status, 200, "{}", body(&r));
    let ha = fx
        .send(get(&format!("/api/v1/heatmap?asset_id={agent}"), &an))
        .await
        .json();
    assert_eq!(cell(&ha, &t)["f"], 1);

    // 5. A remaining blocker is accepted: developer requests, analyst approves.
    let rv = fx
        .send(get(&format!("/api/v1/assets/{agent}/review"), &an))
        .await
        .json();
    if let Some(bl) = rv["decision"]["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["code"] == "blocker")
    {
        let tech = bl["technique_id"].as_str().unwrap();
        let exp = (chrono::Utc::now().date_naive() + chrono::Duration::days(30)).to_string();
        let r = fx
            .send(
                Req::new("POST", "/api/v1/risk-acceptances")
                    .cred(&de)
                    .json(&json!({
                        "asset_id": agent, "technique_id": tech, "expires_on": exp,
                        "reason": "Compensating manual review until the fix ships.",
                    })),
            )
            .await;
        assert_eq!(r.status, 201, "{}", body(&r));
        let ra = r.json()["id"].as_str().unwrap().to_owned();
        let approve = |cr: &Cred| {
            Req::new("POST", &format!("/api/v1/risk-acceptances/{ra}/approve"))
                .cred(cr)
                .json(&json!({}))
        };
        assert_eq!(fx.send(approve(&de)).await.status, 403);
        let r = fx.send(approve(&an)).await;
        assert_eq!(r.status, 200, "{}", body(&r));
        let rv = fx
            .send(get(&format!("/api/v1/assets/{agent}/review"), &an))
            .await
            .json();
        let reasons = rv["decision"]["reasons"].as_array().unwrap();
        assert!(reasons.iter().any(|x| x["code"] == "accepted_blocker"));
        if !reasons.iter().any(|x| x["code"] == "blocker") {
            assert_eq!(rv["decision"]["verdict"], "conditional");
        }
    }

    // 6. Auditor exports; developer cannot.
    let r = fx.send(get("/api/v1/reports/organisation.pdf", &au)).await;
    assert_eq!(r.status, 200, "{}", body(&r));
    assert!(r.body.starts_with(b"%PDF-"));
    assert_eq!(common::audit_count(&fx.db, a.id, "report.export").await, 1);
    let r = fx.send(get("/api/v1/exports/controls.csv", &au)).await;
    assert_eq!(r.status, 200);
    let csv = body(&r);
    assert!(
        csv.lines()
            .any(|l| l.starts_with(&c) && l.contains(",verified,"))
    );
    assert_eq!(
        fx.send(get("/api/v1/reports/organisation.pdf", &de))
            .await
            .status,
        403
    );
    assert_eq!(
        fx.send(get("/api/v1/exports/controls.csv", &de))
            .await
            .status,
        403
    );

    // 7. Auditor downloads the evidence.
    let r = fx
        .send(get(&format!("/api/v1/evidence/{ev}/content"), &au))
        .await;
    assert_eq!(r.status, 200);
    assert_eq!(r.body, pdf);
    assert_eq!(r.header("content-type").as_deref(), Some("application/pdf"));
    assert_eq!(
        r.header("content-disposition").as_deref(),
        Some("attachment; filename=\"policy.pdf\"; filename*=UTF-8''policy.pdf")
    );
    assert_eq!(
        r.header("x-content-type-options").as_deref(),
        Some("nosniff")
    );
    assert_eq!(
        r.header("content-security-policy").as_deref(),
        Some("sandbox; default-src 'none'")
    );
    assert_eq!(r.header("cache-control").as_deref(), Some("no-store"));
    assert_eq!(
        common::audit_count(&fx.db, a.id, "evidence.download").await,
        1
    );

    // 8. Tenant B (session and token) sees nothing of A's.
    let bs = fx.session(b.id, &admin(&b)).await;
    let all: Vec<&str> = Scope::ALL.iter().map(|s| s.as_str()).collect();
    let bt = Cred::Token(fx.token(&bs, &all).await);
    let bs = Cred::Session(bs);
    for cr in [&bs, &bt] {
        for p in [
            format!("/api/v1/controls/{c}"),
            format!("/api/v1/controls/{c}/evidence"),
            format!("/api/v1/evidence/{ev}/content"),
            format!("/api/v1/assets/{agent}/review"),
            format!("/api/v1/heatmap?asset_id={agent}"),
        ] {
            assert_eq!(fx.send(get(&p, cr)).await.status, 404, "{p}");
        }
        for p in [
            "/api/v1/controls",
            "/api/v1/risk-acceptances",
            "/api/v1/review",
            "/api/v1/trends",
            "/api/v1/exports/navigator-layer.json",
            "/api/v1/exports/assets.csv",
            "/api/v1/exports/controls.csv",
        ] {
            let r = fx.send(get(p, cr)).await;
            assert!(r.status == 200 || r.status == 429, "{p}: {}", r.status);
            let text = body(&r);
            assert!(!text.contains(&agent) && !text.contains(&c), "{p} leaks A");
        }
    }
}
