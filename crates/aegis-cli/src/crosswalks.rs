//! `crosswalks check|fingerprint|sheet` (ADR 0028; handoff X5, X7). Exit codes as `rules`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use aegis_data::Atlas;
use aegis_engine::crosswalk::{Crosswalk, Relation, validate_crosswalks};

use crate::{BUNDLE, Fail, read};

const TODO: &str = "_(Curator: complete)_";

/// Validate `<dir>/crosswalks/*.yaml` with `<dir>/crosswalks/signoff.yaml`. A directory without a
/// `crosswalks` folder has no crosswalks.
fn load(dir: &Path) -> Result<Vec<Crosswalk>, Fail> {
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    let idc = aegis_data::pinned_id_changes().map_err(Fail::runtime)?;
    let folder = dir.join("crosswalks");
    let mut files = Vec::new();
    let mut signoff = Vec::new();
    if folder.is_dir() {
        let entries = std::fs::read_dir(&folder)
            .map_err(|e| Fail::invalid(format!("{}: {e}", folder.display())))?;
        for e in entries {
            let e = e.map_err(Fail::runtime)?;
            let name = e.file_name().to_string_lossy().into_owned();
            if name == "signoff.yaml" {
                signoff = read(&e.path(), 1024 * 1024)?;
            } else if name.ends_with(".yaml") {
                files.push((
                    format!("crosswalks/{name}"),
                    read(&e.path(), 2 * 1024 * 1024)?,
                ));
            }
        }
    } else if !dir.is_dir() {
        return Err(Fail::invalid(format!("{}: not a directory", dir.display())));
    }
    files.sort();
    validate_crosswalks(&files, &signoff, atlas, idc).map_err(|e| {
        print!("{e}");
        Fail(BUNDLE, format!("{} errors", e.errors.len()))
    })
}

fn status(c: &Crosswalk) -> String {
    match &c.signoff {
        Some(s) => format!("signed, approved by {} on {}", s.approved_by, s.approved_on),
        None => "unsigned".to_owned(),
    }
}

pub(crate) fn check(dir: &Path) -> Result<(), Fail> {
    let all = load(dir)?;
    if all.is_empty() {
        println!("no crosswalk files, no errors");
    }
    for c in &all {
        println!(
            "crosswalk {} {}: {} items, {} entries, {} unmapped, no errors ({})",
            c.id,
            c.version,
            c.items.len(),
            c.entries.len(),
            c.unmapped.len(),
            status(c)
        );
    }
    Ok(())
}

pub(crate) fn fingerprint(dir: &Path) -> Result<(), Fail> {
    for c in load(dir)? {
        println!(
            "{} {} {} {}",
            c.id,
            c.version,
            c.fingerprint_hex,
            status(&c)
        );
    }
    Ok(())
}

pub(crate) fn sheet(id: &str, dir: &Path, out: &Path) -> Result<(), Fail> {
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    let all = load(dir)?;
    let c = all
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| Fail::invalid(format!("no crosswalk '{id}' under {}", dir.display())))?;
    std::fs::write(out, render(c, atlas))
        .map_err(|e| Fail::invalid(format!("{}: {e}", out.display())))
}

fn atlas_name(atlas: &Atlas, id: &str) -> String {
    let tech = id
        .parse()
        .ok()
        .and_then(|t| atlas.technique(&t).map(|x| x.name.clone()));
    tech.or_else(|| {
        id.parse()
            .ok()
            .and_then(|m| atlas.mitigation(&m).map(|x| x.name.clone()))
    })
    .unwrap_or_default()
}

fn render(c: &Crosswalk, atlas: &Atlas) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# Review sheet: crosswalk {} {}\n", c.id, c.version);
    let _ = writeln!(s, "| | |\n|---|---|");
    let _ = writeln!(s, "| Crosswalk | {} {} |", c.id, c.version);
    let _ = writeln!(s, "| Fingerprint | `{}` |", c.fingerprint_hex);
    let _ = writeln!(
        s,
        "| Framework and edition | {} {} |",
        c.framework.name, c.framework.version
    );
    let _ = writeln!(s, "| ATLAS release | {} |", c.atlas_release);
    let _ = writeln!(s, "| Licence finding | {} |", c.licence);
    let _ = writeln!(s, "| Date | {TODO} |\n| Curator | {TODO} |\n");
    let _ = writeln!(s, "Summary: {TODO}\n");

    let mut by_conf: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    for e in &c.entries {
        *by_conf.entry(json_name(&e.confidence)).or_default() += 1;
        *by_kind.entry(json_name(&e.source.kind)).or_default() += 1;
    }
    let _ = writeln!(s, "## Numbers\n");
    let _ = writeln!(s, "- Items: {}", c.items.len());
    let _ = writeln!(s, "- Entries: {}", c.entries.len());
    for (k, n) in &by_conf {
        let _ = writeln!(s, "  - confidence {k}: {n}");
    }
    for (k, n) in &by_kind {
        let _ = writeln!(s, "  - source {k}: {n}");
    }
    let _ = writeln!(s, "- Unmapped items: {}\n", c.unmapped.len());

    let _ = writeln!(s, "## Items\n");
    let title = |sid: &str| {
        c.sources
            .iter()
            .find(|x| x.id == sid)
            .map_or_else(|| sid.to_owned(), |x| x.title.clone())
    };
    for it in &c.items {
        let group = it
            .group
            .as_deref()
            .map_or(String::new(), |g| format!(" ({g})"));
        let _ = writeln!(s, "### {}: {}{group}\n", it.id, it.title);
        let rows: Vec<_> = c.entries.iter().filter(|e| e.item == it.id).collect();
        if rows.is_empty() {
            let why = c
                .unmapped
                .iter()
                .find(|u| u.item == it.id)
                .map_or("", |u| u.reason.as_str());
            let _ = writeln!(s, "Not mapped. Reason: {why}\n");
            continue;
        }
        for e in rows {
            let rel = match e.relation {
                Relation::Equivalent => "equivalent",
                Relation::Related => "related",
                Relation::Supports => "supports",
            };
            let _ = writeln!(
                s,
                "- `{}` {} ({rel}, {} confidence)\n  - Source: {}, {} ({})\n  - Note: {}",
                e.atlas,
                atlas_name(atlas, &e.atlas),
                json_name(&e.confidence),
                title(&e.source.source_ref),
                e.source.locator,
                json_name(&e.source.kind),
                e.note
            );
        }
        s.push('\n');
    }

    let _ = writeln!(s, "## Unmapped items\n");
    if c.unmapped.is_empty() {
        let _ = writeln!(s, "None.\n");
    }
    for u in &c.unmapped {
        let _ = writeln!(s, "- {}: {}", u.item, u.reason);
    }
    let _ = writeln!(s, "\n## Sign-off\n");
    let _ = writeln!(
        s,
        "I approve crosswalk `{}` `{}` with fingerprint `{}`.",
        c.id, c.version, c.fingerprint_hex
    );
    s
}

fn json_name<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|x| x.as_str().map(str::to_owned))
        .unwrap_or_default()
}
