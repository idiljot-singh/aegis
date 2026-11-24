//! Compiles the capability catalogue and its sign-off file in (handoff Part C). Either file may be
//! missing: no catalogue means no capability proposals, no sign-off means unsigned.
#![allow(clippy::disallowed_methods)]

use std::fmt::Write as _;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
    println!("cargo:rerun-if-changed=../../catalogues");
    let mut out = String::new();
    for (name, file) in [
        ("CATALOGUE_FILE", "catalogues/capability-map.yaml"),
        ("SIGNOFF_FILE", "catalogues/signoff.yaml"),
    ] {
        let p = root.join(file);
        if p.is_file() {
            let abs = p.display().to_string();
            writeln!(
                out,
                "pub(crate) static {name}: &str = include_str!({abs:?});"
            )?;
        } else {
            writeln!(out, "pub(crate) static {name}: &str = \"\";")?;
        }
    }
    std::fs::write(
        PathBuf::from(std::env::var("OUT_DIR")?).join("catalogue_files.rs"),
        out,
    )?;
    Ok(())
}
