//! The offline commands, run as a process from the repository root.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aegis-cli"))
        .args(args)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .env_remove("AEGIS_ALLOW_UNSIGNED_RULES")
        .output()
        .expect("run")
}

#[test]
fn fingerprint_matches_reference() {
    let o = cli(&["rules", "fingerprint"]);
    assert_eq!(o.status.code(), Some(0));
    let out = String::from_utf8(o.stdout).expect("utf8");
    assert_eq!(
        out.lines().next(),
        Some("cf0b5f70433df4d2239945470f4e222d0aec3516d3b756deafc4c5a72be0b628")
    );
}

#[test]
fn rules_check_passes() {
    assert_eq!(cli(&["rules", "check"]).status.code(), Some(0));
}

#[test]
fn assess_refuses_unsigned_and_runs_with_flag() {
    let file = "rules/reference-agents/ra-1-support-inbox/input.yaml";
    let fp = String::from_utf8(cli(&["rules", "fingerprint"]).stdout).expect("utf8");
    let unsigned = fp.lines().nth(1).is_some_and(|l| l.starts_with("unsigned"));
    let want = if unsigned { 3 } else { 0 };
    assert_eq!(cli(&["assess", file]).status.code(), Some(want));
    let o = cli(&["assess", file, "--allow-unsigned", "--format", "json"]);
    assert_eq!(o.status.code(), Some(0));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).expect("json");
    let a = v["assessments"].as_array().expect("array");
    assert_eq!(a.len(), 5);
    assert_eq!(a[0]["asset"]["id"], "ra1-agent");
    assert_eq!(a[0]["score"]["total"], 693);
    assert_eq!(a[0]["rule_set"]["signed"], !unsigned);
    let one = cli(&[
        "assess",
        file,
        "--allow-unsigned",
        "--asset",
        "ra1-kb",
        "--format",
        "yaml",
    ]);
    assert_eq!(one.status.code(), Some(0));
}

#[test]
fn bad_input_exits_2() {
    let o = cli(&["assess", "Cargo.toml", "--allow-unsigned"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn assess_adds_review_to_json_and_text() {
    let file = "rules/reference-agents/ra-1-support-inbox/input.yaml";
    let o = cli(&[
        "assess",
        file,
        "--allow-unsigned",
        "--asset",
        "ra1-agent",
        "--format",
        "json",
    ]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).expect("json");
    let a = &v["assessments"][0];
    assert_eq!(a["score"]["total"], 693, "assessment fields stay in place");
    assert_eq!(a["review"]["decision"]["review_version"], 1);
    assert!(a["review"]["decision"]["verdict"].is_string());
    assert!(
        a["review"]["fixes"]
            .as_array()
            .is_some_and(|f| !f.is_empty())
    );
    assert!(a["review"]["clearing_facts"].is_array());
    let t = cli(&["assess", file, "--allow-unsigned", "--asset", "ra1-agent"]);
    let t = String::from_utf8(t.stdout).expect("utf8");
    assert!(t.contains("  decision: "), "{t}");
    assert!(t.contains("fix first"), "{t}");
}

/// A scratch folder holding `crosswalks/<name>.yaml`.
fn crosswalk_dir(tag: &str, name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("aegis-cli-test-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("crosswalks")).expect("mkdir");
    std::fs::write(dir.join("crosswalks").join(name), text).expect("write");
    dir
}

const FIXTURE: &str = include_str!("../../aegis-engine/tests/fixtures/crosswalks/fixture-llm.yaml");

#[test]
fn crosswalks_check_fingerprint_and_sheet() {
    let dir = crosswalk_dir("ok", "fixture-llm.yaml", FIXTURE);
    let d = dir.to_str().expect("utf8");
    let o = cli(&["crosswalks", "check", "--dir", d]);
    assert_eq!(o.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&o.stdout)
            .contains("crosswalk fixture-llm 1.0.0: 4 items, 4 entries, 1 unmapped")
    );
    let o = cli(&["crosswalks", "fingerprint", "--dir", d]);
    let out = String::from_utf8(o.stdout).expect("utf8");
    let fp = out.split_whitespace().nth(2).expect("fingerprint");
    assert_eq!(fp.len(), 64);
    assert!(out.contains("unsigned"));
    let sheet = dir.join("sheet.md");
    let s = sheet.to_str().expect("utf8");
    let o = cli(&[
        "crosswalks",
        "sheet",
        "--id",
        "fixture-llm",
        "--dir",
        d,
        "--out",
        s,
    ]);
    assert_eq!(o.status.code(), Some(0));
    let md = std::fs::read_to_string(&sheet).expect("sheet");
    assert!(md.contains(&format!(
        "I approve crosswalk `fixture-llm` `1.0.0` with fingerprint `{fp}`."
    )));
    assert!(md.contains("### F04: Item nobody mapped"));
    let o = cli(&[
        "crosswalks",
        "sheet",
        "--id",
        "nope",
        "--dir",
        d,
        "--out",
        s,
    ]);
    assert_eq!(o.status.code(), Some(2));
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn crosswalks_check_exits_3_on_errors_and_passes_with_none() {
    let bad = FIXTURE.replace("schema: 1", "schema: 2");
    let dir = crosswalk_dir("bad", "fixture-llm.yaml", &bad);
    let o = cli(&["crosswalks", "check", "--dir", dir.to_str().expect("utf8")]);
    assert_eq!(o.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&o.stdout).contains("[header]"));
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(cli(&["crosswalks", "check"]).status.code(), Some(0));
}

#[test]
fn import_then_assess() {
    let dir = std::env::temp_dir().join(format!("aegis-cli-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let canary = "AEGIS-CANARY-cli42";
    std::fs::write(
        dir.join(".mcp.json"),
        format!(
            r#"{{"mcpServers": {{"github": {{"command": "npx", "args": ["--token", "{canary}"],
                 "env": {{"GITHUB_TOKEN": "{canary}"}}}},
               "docs": {{"type": "http", "url": "https://d.test", "headers": {{"Authorization": "Bearer ${{input:t}}"}}}}}}}}"#
        ),
    )
    .expect("write");
    std::fs::write(
        dir.join("github.tools.json"),
        r#"{"tools": [{"name": "execute_command", "inputSchema": {"properties": {"command": {}}}}]}"#,
    )
    .expect("write");
    let p = |n: &str| dir.join(n).to_str().expect("utf8").to_owned();
    let o = cli(&[
        "import",
        &p(".mcp.json"),
        &p("github.tools.json"),
        "--agent-name",
        "my-agent",
    ]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let out = String::from_utf8(o.stdout).expect("utf8");
    let err = String::from_utf8(o.stderr).expect("utf8");
    assert!(!out.contains(canary) && !err.contains(canary));
    assert!(
        err.contains("secret value found in env.GITHUB_TOKEN, not stored"),
        "{err}"
    );
    assert!(out.contains("credentials_in_configuration: true"), "{out}");
    assert!(out.contains("transport: stdio"));
    assert!(out.contains("rel: provides"), "{out}");
    std::fs::write(dir.join("assets.yaml"), &out).expect("write");
    let o = cli(&[
        "assess",
        &p("assets.yaml"),
        "--allow-unsigned",
        "--asset",
        "agent-my-agent",
        "--format",
        "json",
    ]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    // Refusals carry no file content.
    std::fs::write(dir.join("bad.json"), format!("{{\"x\": \"{canary}\",}}")).expect("write");
    let o = cli(&["import", &p("bad.json")]);
    assert_eq!(o.status.code(), Some(2));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("invalid_json") && !err.contains(canary),
        "{err}"
    );
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn catalogue_check_and_fingerprint() {
    let o = cli(&["catalogue", "check"]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
    assert!(String::from_utf8_lossy(&o.stdout).contains("catalogue capability-map"));
    let o = cli(&["catalogue", "fingerprint"]);
    let out = String::from_utf8(o.stdout).expect("utf8");
    assert_eq!(out.split_whitespace().nth(2).map(str::len), Some(64));
}
