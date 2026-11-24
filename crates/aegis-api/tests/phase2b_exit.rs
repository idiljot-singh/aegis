//! Phase 2b exit test, API form (handoff Part Z) with the canary check (Part G): an MCP client
//! config and a `tools/list` result, imported and confirmed, change the agent's profile; every new
//! fact carries the file's name and SHA-256; no canary value reaches a table, an API reply or a
//! `trace`-level log line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::collections::BTreeSet;

use common::{Cred, Person, Req};
use serde_json::{Value, json};
use sha2::Digest;

const BOUNDARY: &str = "aegis-import-boundary-3c7d";

/// A multipart body with text parts and one file part.
fn upload(c: &Cred, file_name: &str, bytes: &[u8], parts: &[(&str, &str)]) -> Req {
    let mut b = Vec::new();
    for (k, v) in parts {
        b.extend_from_slice(
            format!("--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n")
                .as_bytes(),
        );
    }
    b.extend_from_slice(
        format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n\r\n"
        )
        .as_bytes(),
    );
    b.extend_from_slice(bytes);
    b.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    Req::new("POST", "/api/v1/imports")
        .cred(c)
        .raw(&format!("multipart/form-data; boundary={BOUNDARY}"), b)
}

/// Technique IDs of findings that apply, anywhere in the profile.
fn applies(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(o) => {
            if o.get("status").and_then(Value::as_str) == Some("applies")
                && let Some(t) = o.get("technique_id").and_then(Value::as_str)
            {
                out.insert(t.to_owned());
            }
            o.values().for_each(|x| applies(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| applies(x, out)),
        _ => {}
    }
}

fn sha(b: &[u8]) -> String {
    aegis_db::hex(&sha2::Sha256::digest(b))
}

#[tokio::test]
async fn phase2b_exit_and_canary() {
    let fx = common::setup_with(aegis_api::engine::handle().unwrap()).await;
    let a = fx.tenant("a").await;
    let b = fx.tenant("b").await;
    let adm = |t: &common::Tenant| Person {
        user: t.admin.user,
        sub: t.admin.sub.clone(),
        email: t.admin.email.clone(),
    };
    let s = Cred::Session(fx.session(a.id, &adm(&a)).await);
    let sb = Cred::Session(fx.session(b.id, &adm(&b)).await);
    let canary = format!("AEGIS-CANARY-{}", common::uuid().simple());
    let mut replies = String::new();
    macro_rules! send {
        ($r:expr, $status:expr) => {{
            let r = fx.send($r).await;
            let text = String::from_utf8_lossy(&r.body).into_owned();
            assert_eq!(r.status, $status, "{text}");
            replies.push_str(&text);
            r.json()
        }};
    }

    // 1. The agent and its profile before.
    let agent = send!(
        Req::new("POST", "/api/v1/assets")
            .cred(&s)
            .json(&json!({ "type": "agent", "name": "exit-agent" })),
        201
    )["id"]
        .as_str()
        .unwrap()
        .to_owned();
    // Agent rules on effective_capabilities also need untrusted input (R-0001).
    send!(
        Req::new("PATCH", &format!("/api/v1/assets/{agent}/attributes"))
            .cred(&s)
            .json(&json!({ "attributes": { "reads_untrusted_input": true, "autonomy": "autonomous" } })),
        200
    );
    send!(
        Req::new("POST", &format!("/api/v1/assets/{agent}/assessments")).cred(&s),
        201
    );
    let mut before = BTreeSet::new();
    applies(
        &send!(
            Req::new("GET", &format!("/api/v1/assets/{agent}/profile")).cred(&s),
            200
        ),
        &mut before,
    );

    let config = format!(
        r#"{{"mcpServers": {{
          "local-shell": {{"command": "npx", "args": ["-y", "shell-server", "--token", "{canary}", "--label", "{canary}"],
                           "env": {{"SHELL_API_TOKEN": "{canary}", "LOG_DIR": "{canary}"}}}},
          "remote-docs": {{"type": "http", "url": "https://docs.example.test/mcp",
                           "headers": {{"Authorization": "Bearer ${{input:docs_token}}", "X-Trace": "{canary}"}}}}
        }}}}"#
    );
    let r = send!(
        upload(
            &s,
            ".mcp.json",
            config.as_bytes(),
            &[("target_asset_id", &agent)]
        ),
        201
    );
    let run1 = r["id"].as_str().unwrap().to_owned();
    assert_eq!(r["kind"], "mcp_config");
    assert_eq!(r["file_sha256"], sha(config.as_bytes()));
    let secret_notes: Vec<&Value> = r["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|p| p["notes"].as_array().unwrap())
        .collect();
    assert!(
        secret_notes.contains(&&json!({ "code": "secret_found", "key": "env.SHELL_API_TOKEN" }))
    );
    let d = send!(
        Req::new("POST", &format!("/api/v1/imports/{run1}/decide"))
            .cred(&s)
            .json(&json!({ "all": "confirm" })),
        200
    );
    assert!(d["reassessed"].as_array().unwrap().contains(&json!(agent)));
    let server_id = |d: &Value, name: &str| {
        d["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["op"] == "create_asset" && p["payload"]["name"] == name)
            .unwrap()["matched_asset_id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let shell = server_id(&d, "local-shell");
    let docs = server_id(&d, "remote-docs");

    // 2. The tools/list of the stdio server.
    let tools = br#"{"jsonrpc": "2.0", "id": 1, "result": {"tools": [
      {"name": "execute_command", "description": "Run a command. <script>alert(1)</script>",
       "inputSchema": {"type": "object", "properties": {"command": {"type": "string"}}},
       "annotations": {"destructiveHint": true}},
      {"name": "get_weather", "inputSchema": {"properties": {"city": {}}}}
    ]}}"#;
    let r = send!(
        upload(
            &s,
            "local-shell.tools.json",
            tools,
            &[("target_asset_id", &shell)]
        ),
        201
    );
    let run2 = r["id"].as_str().unwrap().to_owned();
    let signed = aegis_scan::catalogue::bundled()
        .unwrap()
        .is_some_and(aegis_scan::Catalogue::signed);
    assert_eq!(
        r["notes"]
            .as_array()
            .unwrap()
            .contains(&json!({ "code": "catalogue_unsigned" })),
        !signed
    );
    let d = send!(
        Req::new("POST", &format!("/api/v1/imports/{run2}/decide"))
            .cred(&s)
            .json(&json!({ "all": "confirm" })),
        200
    );
    let tool = server_id(&d, "execute_command");

    // 3. Facts with provenance; the profile changed.
    let attr = |a: &Value, n: &str| {
        a["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["name"] == n)
            .cloned()
            .unwrap_or(Value::Null)
    };
    let ref1 = format!(".mcp.json sha256:{}", sha(config.as_bytes()));
    let sh = send!(
        Req::new("GET", &format!("/api/v1/assets/{shell}")).cred(&s),
        200
    );
    assert_eq!(sh["origin"], "scan");
    for (n, v) in [
        ("credentials_in_configuration", json!(true)),
        ("transport", json!("stdio")),
    ] {
        let x = attr(&sh, n);
        assert_eq!((&x["value"], &x["source"]), (&v, &json!("import")), "{n}");
        assert_eq!(x["source_ref"], ref1.as_str());
    }
    let dc = send!(
        Req::new("GET", &format!("/api/v1/assets/{docs}")).cred(&s),
        200
    );
    assert_eq!(attr(&dc, "credentials_in_configuration")["value"], false);
    assert_eq!(attr(&dc, "transport")["value"], "streamable_http");
    assert_eq!(attr(&dc, "authentication"), Value::Null);
    let tl = send!(
        Req::new("GET", &format!("/api/v1/assets/{tool}")).cred(&s),
        200
    );
    assert_eq!(
        tl["description"],
        "Run a command. <script>alert(1)</script>"
    );
    if signed {
        let caps = attr(&tl, "capabilities");
        assert!(
            caps["value"]
                .as_array()
                .unwrap()
                .contains(&json!("shell_exec"))
        );
        assert_eq!(
            caps["source_ref"],
            format!("local-shell.tools.json sha256:{}", sha(tools)).as_str()
        );
        assert!(
            attr(&sh, "capabilities").is_null() || attr(&sh, "capabilities")["source"] == "import"
        );
    }
    send!(
        Req::new("POST", &format!("/api/v1/assets/{agent}/assessments")).cred(&s),
        201
    );
    let mut after = BTreeSet::new();
    let prof = send!(
        Req::new("GET", &format!("/api/v1/assets/{agent}/profile")).cred(&s),
        200
    );
    applies(&prof, &mut after);
    assert!(after.is_superset(&before), "{before:?} {after:?}");
    // Capabilities come only from a signed catalogue (2b.2b); unsigned, the
    // profile must not change.
    if signed {
        assert!(
            after.len() > before.len(),
            "the profile gained no technique: {after:?}"
        );
    } else {
        assert_eq!(after, before);
    }

    // Lists, isolation and limits.
    let l = send!(Req::new("GET", "/api/v1/imports").cred(&s), 200);
    assert_eq!(l["items"][0]["id"], run2.as_str());
    assert_eq!(l["items"][1]["open_count"], 0);
    send!(
        Req::new("GET", &format!("/api/v1/imports/{run1}")).cred(&s),
        200
    );
    send!(
        Req::new("GET", &format!("/api/v1/imports/{run1}")).cred(&sb),
        404
    );
    send!(
        Req::new("POST", &format!("/api/v1/imports/{run1}/decide"))
            .cred(&sb)
            .json(&json!({ "all": "ignore" })),
        404
    );
    let big = vec![b' '; aegis_scan::MAX_FILE + 1];
    send!(upload(&s, "big.json", &big, &[]), 413);
    let r = send!(
        upload(
            &s,
            "x.json",
            format!("{{\"a\": \"{canary}\",}}").as_bytes(),
            &[]
        ),
        422
    );
    assert_eq!(r["code"], "invalid_json");
    let r = send!(upload(&s, "x.json", br#"{"tools": []}"#, &[]), 422);
    assert_eq!(r["code"], "missing_target");
    let r = send!(upload(&s, "x.json", br#"{"other": 1}"#, &[]), 422);
    assert_eq!(r["code"], "unsupported_file");
    let audits = common::audit_count(&fx.db, a.id, "import.decide").await;
    assert_eq!(audits, 2);

    // No canary in any table, any reply or any log line.
    use testcontainers_modules::testcontainers::core::ExecCommand;
    let mut dump = fx
        .pg
        .exec(ExecCommand::new([
            "pg_dump",
            "-U",
            "postgres",
            "-d",
            "aegis",
            "--data-only",
        ]))
        .await
        .unwrap();
    let dump = String::from_utf8_lossy(&dump.stdout_to_vec().await.unwrap()).into_owned();
    assert!(dump.contains("exit-agent"), "the dump is empty");
    assert!(!dump.contains(&canary), "a canary value is stored");
    assert!(
        !replies.contains(&canary),
        "a canary value is in an API reply"
    );
    common::assert_no_secrets(std::slice::from_ref(&canary));
}
