//! `atlas diff` (ADR 0007 step 2): what changed between two ATLAS files, and which rules,
//! coverage entries and ID-change entries point at a changed object.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use crate::{BUNDLE, Fail, read};

#[derive(Deserialize, Default)]
struct Lenient {
    #[serde(default)]
    tactics: BTreeMap<String, Obj>,
    #[serde(default)]
    techniques: BTreeMap<String, Obj>,
    #[serde(default)]
    mitigations: BTreeMap<String, Obj>,
    #[serde(default, rename = "case-studies")]
    case_studies: BTreeMap<String, Obj>,
    #[serde(default)]
    relationships: BTreeMap<String, BTreeMap<String, Vec<Rel>>>,
}

#[derive(Deserialize, Default, PartialEq)]
struct Obj {
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    maturity: Option<String>,
    #[serde(default)]
    platforms: Vec<String>,
}

#[derive(Deserialize)]
struct Rel {
    target: String,
}

fn load(path: &Path) -> Result<Lenient, Fail> {
    let bytes = read(path, 16 * 1024 * 1024)?;
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! { max_aliases: 0, max_anchors: 0, max_documents: 1, max_depth: 16 },
        merge_keys: serde_saphyr::MergeKeyPolicy::Error,
    };
    serde_saphyr::from_slice_with_options(&bytes, options)
        .map_err(|e| Fail::invalid(format!("{}: {}", path.display(), e.without_snippet())))
}

/// Targets of one relationship type from each source, as sets.
fn rels(f: &Lenient, kind: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (src, by_kind) in &f.relationships {
        for r in by_kind.get(kind).into_iter().flatten() {
            out.entry(src.clone()).or_default().insert(r.target.clone());
        }
    }
    out
}

/// Invert `mitigates` to technique -> mitigations.
fn mitigations_by_technique(f: &Lenient) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (m, ts) in rels(f, "mitigates") {
        for t in ts {
            out.entry(t).or_default().insert(m.clone());
        }
    }
    out
}

pub(crate) fn run(old: &Path, new: &Path) -> Result<(), Fail> {
    let (o, n) = (load(old)?, load(new)?);
    let mut changed: BTreeSet<String> = BTreeSet::new();
    let mut lines: Vec<String> = Vec::new();
    for (kind, a, b) in [
        ("tactic", &o.tactics, &n.tactics),
        ("technique", &o.techniques, &n.techniques),
        ("mitigation", &o.mitigations, &n.mitigations),
        ("case study", &o.case_studies, &n.case_studies),
    ] {
        for (id, x) in b {
            match a.get(id) {
                None => lines.push(format!("added {kind} {id} {}", x.name)),
                Some(y) => {
                    let mut note = |what: String| {
                        changed.insert(id.clone());
                        lines.push(format!("{kind} {id}: {what}"));
                    };
                    if y.name != x.name {
                        note(format!("renamed \"{}\" -> \"{}\"", y.name, x.name));
                    }
                    if y.description != x.description {
                        note("description changed".into());
                    }
                    if kind == "technique" && y.maturity != x.maturity {
                        note(format!("maturity {:?} -> {:?}", y.maturity, x.maturity));
                    }
                    if kind == "technique" && y.platforms != x.platforms {
                        note(format!("platforms {:?} -> {:?}", y.platforms, x.platforms));
                    }
                }
            }
        }
        for (id, y) in a {
            if !b.contains_key(id) {
                changed.insert(id.clone());
                lines.push(format!("removed {kind} {id} {}", y.name));
            }
        }
    }
    for (what, a, b) in [
        ("tactics", rels(&o, "achieves"), rels(&n, "achieves")),
        (
            "mitigation links",
            mitigations_by_technique(&o),
            mitigations_by_technique(&n),
        ),
    ] {
        let ids: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
        for id in ids {
            let (x, y) = (
                a.get(id).cloned().unwrap_or_default(),
                b.get(id).cloned().unwrap_or_default(),
            );
            if x != y && n.techniques.contains_key(id) && o.techniques.contains_key(id) {
                changed.insert(id.clone());
                let fmt = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>().join(", ");
                lines.push(format!(
                    "technique {id}: {what} [{}] -> [{}]",
                    fmt(&x),
                    fmt(&y)
                ));
            }
        }
    }
    for l in &lines {
        println!("{l}");
    }
    if lines.is_empty() {
        println!("no differences");
    }

    // what in the compiled bundle points at a changed or removed object
    let bundle = aegis_engine::bundled()
        .map_err(|e| Fail(BUNDLE, format!("compiled rule bundle is invalid:\n{e}")))?;
    let mut affected = Vec::new();
    for r in bundle.rules.rules() {
        let refs = r
            .techniques
            .iter()
            .chain(r.references.iter().filter_map(|x| x.atlas.as_ref()));
        let hit: BTreeSet<&String> = refs.filter(|i| changed.contains(*i)).collect();
        if !hit.is_empty() {
            affected.push(format!(
                "rule {}: {}",
                r.id,
                hit.into_iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    for id in bundle.rules.not_decidable().keys() {
        if changed.contains(id) {
            affected.push(format!("coverage entry {id}"));
        }
    }
    if let Ok(idc) = aegis_data::pinned_id_changes() {
        for c in idc.entries() {
            let ids = std::iter::once(&c.from).chain(c.to.iter());
            if ids.into_iter().any(|i| changed.contains(i.as_str())) {
                affected.push(format!("id-change entry {}", c.from.as_str()));
            }
        }
    }
    if !affected.is_empty() {
        println!("\nreferences to changed objects:");
        for a in affected {
            println!("{a}");
        }
    }
    Ok(())
}
