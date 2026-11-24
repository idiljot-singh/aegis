//! `import` and `catalogue check|fingerprint` (phase 2b handoff, Part L). Offline, no database.
//! File content is never printed: notes name files, assets and key names only.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use aegis_scan::{AssetRef, Fact, Kind, Note, Op, Options};
use serde_json::Value;

use crate::{BUNDLE, Fail, read};

type Key = (String, String);

#[derive(Default)]
struct Model {
    assets: BTreeMap<Key, BTreeMap<String, Value>>,
    links: BTreeSet<(Key, &'static str, Key)>,
}

fn key(t: &str, n: &str) -> Key {
    (t.to_owned(), n.to_owned())
}

fn set_fact(attrs: &mut BTreeMap<String, Value>, fact: &Fact) {
    let name = fact.name().to_owned();
    let merged = match (fact, attrs.get(&name)) {
        // Sets only grow; a secret in any file keeps the flag.
        (Fact::Capabilities(new), Some(Value::Array(old))) => {
            let mut s: BTreeSet<String> = old
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            s.extend(new.iter().cloned());
            serde_json::json!(s)
        }
        (Fact::CredentialsInConfiguration(false), Some(Value::Bool(true))) => Value::Bool(true),
        _ => fact.value(),
    };
    attrs.insert(name, merged);
}

/// `<server>.tools.json` gives the server name.
fn server_from_file(p: &Path) -> Option<String> {
    let n = p.file_name()?.to_str()?;
    n.strip_suffix(".tools.json")
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// `^[a-z0-9][a-z0-9-]{0,63}$`, unique within the file.
fn offline_id(k: &Key, used: &mut BTreeSet<String>) -> String {
    let raw = format!("{}-{}", k.0, k.1).to_lowercase();
    let mut s = String::new();
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    let base: String = s.trim_matches('-').chars().take(56).collect();
    let base = base.trim_end_matches('-').to_owned();
    let mut id = base.clone();
    let mut n = 2;
    while !used.insert(id.clone()) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

pub(crate) struct ImportArgs {
    pub files: Vec<PathBuf>,
    pub kind: Option<Kind>,
    pub provider: Option<String>,
    pub server_name: Option<String>,
    pub agent_name: Option<String>,
}

pub(crate) fn import(a: &ImportArgs) -> Result<(), Fail> {
    let cat = aegis_scan::catalogue::bundled().map_err(|e| {
        Fail(
            BUNDLE,
            format!("compiled catalogue is invalid:\n{}", e.join("\n")),
        )
    })?;
    let mut m = Model::default();
    let agent = a.agent_name.as_deref().map(|n| {
        let k = key("agent", &aegis_scan::clean(n, 200, false));
        m.assets.entry(k.clone()).or_default();
        k
    });
    let mut unsigned = false;
    for f in &a.files {
        let label = f.display();
        let bytes = read(f, aegis_scan::MAX_FILE as u64)?;
        let fail = |e: aegis_scan::ScanError| Fail::invalid(format!("{label}: {}: {e}", e.code()));
        let kind = aegis_scan::parse(&bytes, a.kind).map_err(fail)?.kind();
        let server = a.server_name.clone().or_else(|| server_from_file(f));
        let opts = Options {
            kind: Some(kind),
            target_type: match kind {
                Kind::ToolsList => None,
                _ => agent.as_ref().map(|_| "agent"),
            },
            server_name: server.as_deref(),
            provider: a.provider.as_deref(),
        };
        let scan = aegis_scan::scan(&bytes, &opts, cat).map_err(fail)?;
        drop(bytes);
        let mut seqs: Vec<Option<Key>> = Vec::new();
        let resolve = |r: AssetRef, seqs: &[Option<Key>]| match r {
            AssetRef::Target => agent.clone(),
            AssetRef::Seq(n) => seqs.get(n).cloned().flatten(),
        };
        for p in &scan.proposals {
            let mut this = None;
            match &p.op {
                Op::CreateAsset {
                    asset_type, name, ..
                } => {
                    let k = key(asset_type, name);
                    m.assets.entry(k.clone()).or_default();
                    this = Some(k);
                }
                Op::SetAttribute { asset, fact } => {
                    if let Some(k) = resolve(*asset, &seqs) {
                        set_fact(m.assets.entry(k).or_default(), fact);
                    }
                }
                Op::AddLink { from, rel, to } => {
                    if let (Some(x), Some(y)) = (resolve(*from, &seqs), resolve(*to, &seqs)) {
                        m.links.insert((x, rel, y));
                    }
                }
            }
            for n in &p.notes {
                match n {
                    Note::SecretFound(k) => {
                        eprintln!("{label}: secret value found in {k}, not stored");
                    }
                    Note::NotMapped(_) => {
                        if let Op::CreateAsset { name, .. } = &p.op {
                            eprintln!(
                                "{label}: tool {name}: not_mapped, answer its capabilities by hand"
                            );
                        }
                    }
                    Note::CatalogueUnsigned => {}
                }
            }
            seqs.push(this);
        }
        for n in &scan.notes {
            match n {
                Note::CatalogueUnsigned => unsigned = true,
                Note::NotMapped(Some(s)) => eprintln!("{label}: scope {s}: not_mapped"),
                _ => {}
            }
        }
    }
    if unsigned {
        eprintln!("catalogue_unsigned: no capabilities were proposed");
    }
    let mut used = BTreeSet::new();
    let ids: BTreeMap<&Key, String> = m
        .assets
        .keys()
        .map(|k| (k, offline_id(k, &mut used)))
        .collect();
    #[derive(serde::Serialize)]
    struct A<'a> {
        id: &'a str,
        #[serde(rename = "type")]
        asset_type: &'a str,
        name: &'a str,
        attributes: &'a BTreeMap<String, Value>,
    }
    #[derive(serde::Serialize)]
    struct L<'a> {
        from: &'a str,
        rel: &'a str,
        to: &'a str,
    }
    #[derive(serde::Serialize)]
    struct Out<'a> {
        format: u32,
        assets: Vec<A<'a>>,
        links: Vec<L<'a>>,
    }
    let doc = Out {
        format: 1,
        assets: m
            .assets
            .iter()
            .map(|(k, attrs)| A {
                id: &ids[k],
                asset_type: &k.0,
                name: &k.1,
                attributes: attrs,
            })
            .collect(),
        links: m
            .links
            .iter()
            .map(|(f, rel, t)| L {
                from: &ids[f],
                rel,
                to: &ids[t],
            })
            .collect(),
    };
    print!("{}", serde_saphyr::to_string(&doc).map_err(Fail::runtime)?);
    Ok(())
}

fn load(dir: &Path) -> Result<Option<aegis_scan::Catalogue>, Fail> {
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    if !dir.is_dir() {
        return Err(Fail::invalid(format!("{}: not a directory", dir.display())));
    }
    let opt = |p: &str| -> Result<Vec<u8>, Fail> {
        let f = dir.join(p);
        if f.is_file() {
            read(&f, 1024 * 1024 + 1)
        } else {
            Ok(Vec::new())
        }
    };
    let c = opt("catalogues/capability-map.yaml")?;
    let s = opt("catalogues/signoff.yaml")?;
    aegis_scan::catalogue::parse(&c, &s, &atlas.sha256_hex()).map_err(|e| {
        for m in &e {
            println!("{m}");
        }
        Fail(BUNDLE, format!("{} errors", e.len()))
    })
}

fn status(c: &aegis_scan::Catalogue) -> String {
    match &c.signoff {
        Some(s) => format!("signed, approved by {} on {}", s.approved_by, s.approved_on),
        None => "unsigned".to_owned(),
    }
}

pub(crate) fn check(dir: &Path) -> Result<(), Fail> {
    match load(dir)? {
        None => println!("no catalogue file, no errors"),
        Some(c) => println!(
            "catalogue {} {}: {} rows, {} providers, no errors ({})",
            c.id,
            c.version,
            c.rows.len(),
            c.providers.len(),
            status(&c)
        ),
    }
    Ok(())
}

pub(crate) fn fingerprint(dir: &Path) -> Result<(), Fail> {
    if let Some(c) = load(dir)? {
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
