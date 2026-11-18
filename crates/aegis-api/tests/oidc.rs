//! Sign-in flow against a fake identity provider (handoff C11), with the no-secrets-in-logs check.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::type_complexity
)]

mod common;

use std::sync::atomic::Ordering;

use aegis_db::authz::Role;
use common::{Cred, Fx, Req, Resp, Session};
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::{Value, json};

struct Login {
    cookie: String,
    state: String,
    nonce: String,
}

fn param(url: &str, k: &str) -> String {
    url.split(['?', '&'])
        .find_map(|kv| kv.strip_prefix(&format!("{k}=")))
        .unwrap_or_default()
        .to_owned()
}

async fn login(fx: &Fx, return_to: &str) -> Login {
    let r = fx
        .send(Req::new(
            "GET",
            &format!(
                "/api/v1/auth/login?return_to={}",
                aegis_api::oidc::enc(return_to)
            ),
        ))
        .await;
    assert_eq!(r.status, 302);
    let location = r.header("location").unwrap();
    assert!(location.starts_with(&format!("{}/auth?", fx.idp.issuer)));
    assert_eq!(param(&location, "code_challenge_method"), "S256");
    assert_eq!(param(&location, "scope"), "openid%20email%20profile");
    let lc = r.set_cookies().join(";");
    assert!(lc.contains("Secure") && lc.contains("HttpOnly") && lc.contains("SameSite=Lax"));
    Login {
        cookie: r.cookie("__Host-aegis_login").unwrap(),
        state: param(&location, "state"),
        nonce: param(&location, "nonce"),
    }
}

async fn callback(fx: &Fx, l: &Login, state: &str, token: Option<String>) -> Resp {
    *fx.idp.next.lock().unwrap() = token;
    fx.send(
        Req::new(
            "GET",
            &format!(
                "/api/v1/auth/callback?code=dev-only-code-{}&state={state}",
                common::uuid()
            ),
        )
        .h("cookie", &format!("__Host-aegis_login={}", l.cookie)),
    )
    .await
}

fn hs256(claims: &Value) -> String {
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        claims,
        &EncodingKey::from_secret(b"dev-only-hmac-key").unwrap(),
    )
    .unwrap()
}

fn alg_none(claims: &Value) -> String {
    use base64::Engine as _;
    let e = |v: &Value| {
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::to_vec(v).unwrap())
    };
    format!(
        "{}.{}.",
        e(&json!({ "alg": "none", "typ": "JWT" })),
        e(claims)
    )
}

fn sign_with(key: &EncodingKey, kid: &str, claims: &Value) -> String {
    let mut h = Header::new(Algorithm::ES256);
    h.kid = Some(kid.into());
    jsonwebtoken::encode(&h, claims, key).unwrap()
}

#[tokio::test]
async fn sign_in_flow() {
    let fx = common::setup().await;
    let t = fx.tenant("a").await;
    let mut secrets: Vec<String> = vec![common::CLIENT_SECRET.into()];
    let idp = fx.idp.clone();

    // Happy path.
    let l = login(&fx, "/assets").await;
    let tok = idp.sign(&idp.claims(&t.admin.sub, &t.admin.email, &l.nonce));
    let r = callback(&fx, &l, &l.state, Some(tok.clone())).await;
    assert_eq!(r.status, 302);
    assert_eq!(r.header("location").as_deref(), Some("/assets"));
    let cookie = r.cookie("__Host-aegis_session").unwrap();
    let form = idp.token_forms.lock().unwrap().last().cloned().unwrap();
    assert!(form.contains("code_verifier=") && form.contains("grant_type=authorization_code"));
    let s = fx
        .send(
            Req::new("GET", "/api/v1/session")
                .h("cookie", &format!("__Host-aegis_session={cookie}")),
        )
        .await;
    assert_eq!(s.status, 200);
    assert_eq!(s.json()["auth"], "session");
    assert_eq!(s.json()["rules"]["signed"], false);
    secrets.extend([
        l.cookie.clone(),
        l.state.clone(),
        l.nonce.clone(),
        tok,
        cookie.clone(),
    ]);
    secrets.push(s.json()["csrf_token"].as_str().unwrap().into());
    secrets.push(param(&form, "code_verifier"));
    secrets.push(param(&form, "code"));
    // The attempt is single-use.
    let r = callback(&fx, &l, &l.state, None).await;
    assert_eq!(
        r.header("location").as_deref(),
        Some("/sign-in?error=expired")
    );

    // State mismatch; unknown or missing attempt.
    let l = login(&fx, "/").await;
    let r = callback(&fx, &l, "wrong-state", None).await;
    assert_eq!(
        r.header("location").as_deref(),
        Some("/sign-in?error=invalid")
    );
    let r = fx
        .send(Req::new("GET", "/api/v1/auth/callback?code=x&state=y"))
        .await;
    assert_eq!(
        r.header("location").as_deref(),
        Some("/sign-in?error=expired")
    );

    // IdP error is recorded, never echoed.
    let l = login(&fx, "/").await;
    let r = fx
        .send(
            Req::new(
                "GET",
                &format!(
                    "/api/v1/auth/callback?error=access_denied&error_description=evil&state={}",
                    l.state
                ),
            )
            .h("cookie", &format!("__Host-aegis_login={}", l.cookie)),
        )
        .await;
    assert_eq!(r.header("location").as_deref(), Some("/sign-in?error=idp"));

    // Bad tokens: wrong iss, aud, nonce, azp; expired; iat in the future or over 10 minutes old;
    // several audiences without azp; alg none; HS256.
    let now = chrono::Utc::now().timestamp();
    let edits: Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
        ("iss", Box::new(|c| c["iss"] = json!("http://evil.example"))),
        ("aud", Box::new(|c| c["aud"] = json!("someone-else"))),
        ("nonce", Box::new(|c| c["nonce"] = json!("other-nonce"))),
        ("azp", Box::new(|c| c["azp"] = json!("someone-else"))),
        ("exp", Box::new(move |c| c["exp"] = json!(now - 120))),
        ("iat", Box::new(move |c| c["iat"] = json!(now + 600))),
        ("iat age", Box::new(move |c| c["iat"] = json!(now - 1200))),
        (
            "aud list without azp",
            Box::new(|c| c["aud"] = json!([common::CLIENT_ID, "other"])),
        ),
    ];
    for (name, edit) in &edits {
        let l = login(&fx, "/").await;
        let mut c = idp.claims(&t.admin.sub, &t.admin.email, &l.nonce);
        edit(&mut c);
        let r = callback(&fx, &l, &l.state, Some(idp.sign(&c))).await;
        assert_eq!(
            r.header("location").as_deref(),
            Some("/sign-in?error=invalid"),
            "{name}"
        );
    }
    for forge in [hs256 as fn(&Value) -> String, alg_none] {
        let l = login(&fx, "/").await;
        let c = idp.claims(&t.admin.sub, &t.admin.email, &l.nonce);
        let r = callback(&fx, &l, &l.state, Some(forge(&c))).await;
        assert_eq!(
            r.header("location").as_deref(),
            Some("/sign-in?error=invalid")
        );
    }

    // Unknown kid: one refresh picks up a rotated key; a second unknown kid within 60 s does not.
    let k2 = common::es256_key();
    let mut j2 = Jwk::from_encoding_key(&k2, Algorithm::ES256).unwrap();
    j2.common.key_id = Some("k2".into());
    idp.jwks.lock().unwrap().keys.push(j2);
    let hits = idp.jwks_hits.load(Ordering::SeqCst);
    let l = login(&fx, "/").await;
    let c = idp.claims(&t.admin.sub, &t.admin.email, &l.nonce);
    let r = callback(&fx, &l, &l.state, Some(sign_with(&k2, "k2", &c))).await;
    assert_eq!(r.header("location").as_deref(), Some("/"));
    assert_eq!(idp.jwks_hits.load(Ordering::SeqCst), hits + 1);
    let k3 = common::es256_key();
    let l = login(&fx, "/").await;
    let c = idp.claims(&t.admin.sub, &t.admin.email, &l.nonce);
    let r = callback(&fx, &l, &l.state, Some(sign_with(&k3, "k3", &c))).await;
    assert_eq!(
        r.header("location").as_deref(),
        Some("/sign-in?error=invalid")
    );
    assert_eq!(idp.jwks_hits.load(Ordering::SeqCst), hits + 1);

    // Unverified e-mail with an open invitation: no access, a NULL-tenant login_denied row.
    let mut tx = fx.db.begin_tenant(t.id).await.unwrap();
    aegis_db::tenancy::create_invitation(
        &mut tx,
        &common::actor(t.admin.user),
        "new@example.test",
        Role::Developer,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let l = login(&fx, "/").await;
    let mut c = idp.claims("new", "new@example.test", &l.nonce);
    c["email_verified"] = json!(false);
    let r = callback(&fx, &l, &l.state, Some(idp.sign(&c))).await;
    assert_eq!(
        r.header("location").as_deref(),
        Some("/sign-in?error=no_access")
    );
    assert_eq!(
        common::sql(&fx.pg, "SELECT count(*) FROM audit_log WHERE tenant_id IS NULL AND action = 'auth.login_denied' AND details->>'reason' = 'email_not_verified'").await,
        "1"
    );

    // Two memberships: the picker; a tenant outside the list is 404.
    let b = fx.tenant("b").await;
    for tenant in [&t, &b] {
        let mut tx = fx.db.begin_tenant(tenant.id).await.unwrap();
        aegis_db::tenancy::create_invitation(
            &mut tx,
            &common::actor(tenant.admin.user),
            "two@example.test",
            Role::Auditor,
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }
    let l = login(&fx, "/reports").await;
    let c = idp.claims("two", "two@example.test", &l.nonce);
    let r = callback(&fx, &l, &l.state, Some(idp.sign(&c))).await;
    assert_eq!(r.header("location").as_deref(), Some("/choose-tenant"));
    let lc = format!("__Host-aegis_login={}", l.cookie);
    let r = fx
        .send(Req::new("GET", "/api/v1/auth/tenants").h("cookie", &lc))
        .await;
    assert_eq!(r.json()["items"].as_array().unwrap().len(), 2);
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/auth/tenants"))
            .await
            .status,
        401
    );
    let pick = |id: String, origin: &'static str| {
        Req::new("POST", "/api/v1/auth/select-tenant")
            .h("cookie", &lc)
            .h("origin", origin)
            .json(&json!({ "tenant_id": id }))
    };
    let other = fx.tenant("c").await;
    assert_eq!(
        fx.send(pick(other.id.to_string(), common::PUBLIC))
            .await
            .status,
        404
    );
    let r = fx.send(pick(b.id.to_string(), "http://evil.example")).await;
    assert_eq!((r.status, r.code().as_str()), (403, "csrf_failed"));
    let r = fx.send(pick(b.id.to_string(), common::PUBLIC)).await;
    assert_eq!(r.status, 200);
    assert_eq!(r.json()["redirect_to"], "/reports");
    let picked = r.cookie("__Host-aegis_session").unwrap();
    let s = fx
        .send(
            Req::new("GET", "/api/v1/session")
                .h("cookie", &format!("__Host-aegis_session={picked}")),
        )
        .await;
    assert_eq!(s.json()["tenant"]["id"], json!(b.id));
    secrets.push(picked);

    // Open redirects land on /.
    for bad in ["//evil.example", "/\\evil.example", "https://evil.example"] {
        let l = login(&fx, bad).await;
        let c = idp.claims(&t.admin.sub, &t.admin.email, &l.nonce);
        let r = callback(&fx, &l, &l.state, Some(idp.sign(&c))).await;
        assert_eq!(r.header("location").as_deref(), Some("/"), "{bad}");
    }

    // Logout returns the IdP end-session URL and kills the session.
    let csrf = s.json()["csrf_token"].as_str().unwrap().to_owned();
    let me = Session {
        cookie: cookie.clone(),
        csrf: fx
            .send(
                Req::new("GET", "/api/v1/session")
                    .h("cookie", &format!("__Host-aegis_session={cookie}")),
            )
            .await
            .json()["csrf_token"]
            .as_str()
            .unwrap()
            .to_owned(),
    };
    secrets.push(csrf);
    let r = fx
        .send(Req::new("POST", "/api/v1/auth/logout").cred(&Cred::Session(me.clone())))
        .await;
    assert_eq!(r.status, 200);
    assert!(
        r.json()["redirect_to"]
            .as_str()
            .unwrap()
            .starts_with(&format!("{}/logout?client_id=", idp.issuer))
    );
    assert_eq!(
        fx.send(Req::new("GET", "/api/v1/session").cred(&Cred::Session(me)))
            .await
            .status,
        401
    );

    common::assert_no_secrets(&secrets);
}
