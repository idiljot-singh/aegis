//! Compiles the rule bundle into the crate (ADR 0008, "Delivery into programs").
#![allow(clippy::disallowed_methods)]

use std::fmt::Write as _;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
    println!("cargo:rerun-if-changed=../../rules");
    let mut files = vec![
        "rules/ruleset.yaml".to_owned(),
        "rules/vocabulary.yaml".to_owned(),
        "rules/coverage.yaml".to_owned(),
    ];
    let mut mapping = Vec::new();
    for e in std::fs::read_dir(root.join("rules/mapping"))? {
        let name = e?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".yaml") {
            mapping.push(format!("rules/mapping/{name}"));
        }
    }
    mapping.sort();
    files.extend(mapping);
    let mut out = String::from("pub(crate) static BUNDLE_FILES: &[(&str, &str)] = &[\n");
    for f in &files {
        let abs = root.join(f).display().to_string();
        writeln!(out, "    ({f:?}, include_str!({abs:?})),")?;
    }
    out.push_str("];\n");
    let signoff = root.join("rules/signoff.yaml").display().to_string();
    writeln!(
        out,
        "pub(crate) static SIGNOFF_FILE: &str = include_str!({signoff:?});"
    )?;
    std::fs::write(
        PathBuf::from(std::env::var("OUT_DIR")?).join("bundle_files.rs"),
        out,
    )?;
    Ok(())
}
