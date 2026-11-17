//! `rules sheet`: the review sheet skeleton (Part D3). The Curator completes the marked parts.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use aegis_data::Atlas;
use aegis_engine::{Bundle, Condition, ControlStates, Operator, Rule, Vocabulary};

use crate::{BUNDLE, Fail, load_dir};

const TODO: &str = "_(Curator: complete)_";

pub(crate) fn write(dir: &Path, since: Option<&Path>, out: &Path) -> Result<(), Fail> {
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    let (files, b) = load_dir(dir)?;
    let b = b.map_err(|e| Fail(BUNDLE, format!("the bundle is invalid:\n{e}")))?;
    let idc_bytes = files
        .iter()
        .find(|(p, _)| p == "data/atlas/id-changes.yaml")
        .map(|(_, b)| b.clone())
        .unwrap_or_default();
    let idc = aegis_data::parse_id_changes(&idc_bytes, atlas).map_err(Fail::runtime)?;
    let old = match since {
        Some(d) => Some(
            load_dir(d)?
                .1
                .map_err(|e| Fail(BUNDLE, format!("--since bundle is invalid:\n{e}")))?,
        ),
        None => None,
    };
    let mut s = String::new();
    let r = &b.rules;
    let tname = |id: &str| {
        id.parse()
            .ok()
            .and_then(|t| atlas.technique(&t))
            .map(|t| (t.name.clone(), format!("{:?}", t.maturity)))
            .unwrap_or_default()
    };

    // 1. Header
    let _ = writeln!(s, "# Review sheet: rule set {} {}\n", r.id(), r.version());
    let _ = writeln!(s, "| | |\n|---|---|");
    let _ = writeln!(s, "| Rule set | {} {} |", r.id(), r.version());
    let _ = writeln!(s, "| Bundle fingerprint | `{}` |", b.fingerprint_hex);
    let _ = writeln!(s, "| ATLAS release | {} |", r.atlas_release());
    let _ = writeln!(s, "| Vocabulary version | {} |", b.vocabulary.version());
    let _ = writeln!(s, "| Date | {TODO} |\n| Curator | {TODO} |\n");
    let _ = writeln!(s, "Summary: {TODO}\n");

    // 2. What changed
    let _ = writeln!(s, "## What changed\n");
    match &old {
        None => {
            let _ = writeln!(s, "First version.\n");
        }
        Some(o) => changes(&mut s, o, &b),
    }

    // 3. Numbers
    let used: BTreeSet<&str> = r
        .rules()
        .iter()
        .flat_map(|x| x.techniques.iter().map(String::as_str))
        .collect();
    let _ = writeln!(s, "## Numbers\n");
    let _ = writeln!(s, "- Active rules: {}", r.rules().len());
    let _ = writeln!(s, "- Retired rules: {}", r.retired().len());
    let _ = writeln!(
        s,
        "- Techniques and sub-techniques covered by a rule: {}",
        used.len()
    );
    let _ = writeln!(s, "- Listed as not decidable: {}", r.not_decidable().len());
    let _ = writeln!(
        s,
        "- Total in ATLAS {}: {}\n",
        atlas.release(),
        atlas.techniques().count()
    );

    // 4. Rules, grouped by mapping file
    let _ = writeln!(s, "## Rules\n");
    let mut by_file: BTreeMap<&str, Vec<&Rule>> = BTreeMap::new();
    for x in r.rules() {
        by_file.entry(&x.file).or_default().push(x);
    }
    for (file, rules) in by_file {
        let _ = writeln!(s, "### `{file}`\n");
        for x in rules {
            let _ = writeln!(s, "#### {} {}\n", x.id, x.title);
            let _ = writeln!(s, "Applies to: {}.\n", x.applies_to.join(", "));
            let _ = writeln!(s, "Condition:\n");
            aloud(&mut s, &x.when, &b.vocabulary, 0);
            let _ = writeln!(s, "\nTechniques:\n");
            for t in &x.techniques {
                let (n, m) = tname(t);
                let _ = writeln!(s, "- {t} {n} ({m})");
            }
            let _ = writeln!(s, "\nSeverity: {}. Why: {TODO}\n", x.severity.as_str());
            let _ = writeln!(
                s,
                "Rationale (shown to customers):\n\n> {}\n",
                x.rationale.replace('\n', " ")
            );
            let _ = writeln!(s, "References:\n");
            for f in &x.references {
                match (&f.atlas, &f.url, &f.title) {
                    (Some(a), _, _) => {
                        let _ = writeln!(s, "- ATLAS {a} {}", tname(a).0);
                    }
                    (_, Some(u), t) => {
                        let _ = writeln!(s, "- [{}]({u})", t.clone().unwrap_or_default());
                    }
                    _ => {}
                }
            }
            let _ = writeln!(
                s,
                "\nSource note: {}\n",
                x.notes
                    .as_deref()
                    .map_or(TODO.to_owned(), |n| n.replace('\n', " "))
            );
        }
    }
    if !r.retired().is_empty() {
        let _ = writeln!(s, "### Retired\n");
        for (id, title) in r.retired() {
            let _ = writeln!(s, "- {id} {title}");
        }
        s.push('\n');
    }

    // 5. Not decidable
    let _ = writeln!(
        s,
        "## Not decidable\n\n| Technique | Name | Reason |\n|---|---|---|"
    );
    for (id, why) in r.not_decidable() {
        let _ = writeln!(s, "| {id} | {} | {} |", tname(id).0, why.replace('|', "/"));
    }

    // 6. Vocabulary
    let _ = writeln!(s, "\n## Vocabulary (version {})\n", b.vocabulary.version());
    let _ = writeln!(
        s,
        "| Attribute | Type | Asset types | Values | Question |\n|---|---|---|---|---|"
    );
    for (name, a) in b.vocabulary.attributes() {
        let ty = serde_json::to_value(a.ty)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        let values = match (a.min, a.max) {
            (Some(lo), Some(hi)) => format!("{lo} to {hi}"),
            _ => a.values.keys().cloned().collect::<Vec<_>>().join(", "),
        };
        let q = a.question.clone().unwrap_or_else(|| "(derived)".into());
        let _ = writeln!(
            s,
            "| `{name}` | {ty} | {} | {values} | {} |",
            a.applies_to.join(", "),
            q.replace('|', "/")
        );
    }

    // 7. ID-change map
    let _ = writeln!(
        s,
        "\n## ID-change map\n\n| From | To | Release | Source | Note |\n|---|---|---|---|---|"
    );
    for c in idc.entries() {
        let to: Vec<&str> = c.to.iter().map(|t| t.as_str()).collect();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            c.from.as_str(),
            if to.is_empty() {
                "(removed)".to_owned()
            } else {
                to.join(", ")
            },
            c.release,
            c.source.replace('|', "/"),
            c.note.replace('|', "/")
        );
    }

    // 8. Reference agents
    let _ = writeln!(s, "\n## Reference agents\n");
    reference_agents(&mut s, dir, &b, atlas)?;

    // 9. Sign-off
    let _ = writeln!(s, "## Sign-off\n");
    let _ = writeln!(
        s,
        "I approve rule set {} `{}` with fingerprint `{}` for release.\n\nName: {TODO}\n\nDate: {TODO}",
        r.id(),
        r.version(),
        b.fingerprint_hex
    );
    std::fs::write(out, s).map_err(|e| Fail::runtime(format!("{}: {e}", out.display())))?;
    println!("wrote {}", out.display());
    Ok(())
}

fn op_text(op: &Operator) -> String {
    let list = |v: &Vec<String>| v.join(", ");
    match op {
        Operator::Is(v) => format!("is {v}"),
        Operator::In(v) => format!("is one of: {}", list(v)),
        Operator::Contains(v) => format!("includes {v}"),
        Operator::ContainsAny(v) => format!("includes any of: {}", list(v)),
        Operator::ContainsAll(v) => format!("includes all of: {}", list(v)),
        Operator::AtLeast(n) => format!("is at least {n}"),
        Operator::AtMost(n) => format!("is at most {n}"),
        Operator::Known(true) => "has been answered".into(),
        Operator::Known(false) => "has not been answered".into(),
    }
}

/// The condition read aloud as nested numbered lists.
fn aloud(s: &mut String, c: &Condition, v: &Vocabulary, depth: usize) {
    let pad = "   ".repeat(depth);
    match c {
        Condition::All(xs) | Condition::Any(xs) => {
            let head = if matches!(c, Condition::All(_)) {
                "all of"
            } else {
                "any of"
            };
            let _ = writeln!(s, "{pad}{head}:");
            for (i, x) in xs.iter().enumerate() {
                let _ = write!(s, "{pad}{}. ", i + 1);
                aloud_inline(s, x, v, depth + 1);
            }
        }
        _ => {
            let _ = write!(s, "{pad}");
            aloud_inline(s, c, v, depth);
        }
    }
}

fn aloud_inline(s: &mut String, c: &Condition, v: &Vocabulary, depth: usize) {
    match c {
        Condition::Attr { attr, op } => {
            let label = v
                .attribute(attr)
                .map(|a| a.label.clone())
                .unwrap_or_default();
            let _ = writeln!(
                s,
                "{label} (`{attr}`) {} (unknown when not answered)",
                op_text(op)
            );
        }
        Condition::Not(x) => {
            let _ = write!(s, "NOT: ");
            aloud_inline(s, x, v, depth);
        }
        Condition::Linked {
            rel,
            asset_type,
            filter,
        } => match filter {
            None => {
                let _ = writeln!(s, "it has a `{rel}` link to a {asset_type}");
            }
            Some(w) => {
                let _ = writeln!(s, "it has a `{rel}` link to a {asset_type} where:");
                aloud(s, w, v, depth + 1);
            }
        },
        Condition::All(_) | Condition::Any(_) => {
            s.push('\n');
            aloud(s, c, v, depth);
        }
    }
}

fn changes(s: &mut String, old: &Bundle, new: &Bundle) {
    let index = |b: &Bundle| -> BTreeMap<String, String> {
        b.rules
            .rules()
            .iter()
            .map(|r| {
                (
                    r.id.clone(),
                    format!("{r:?}").replace(&format!("file: {:?}", r.file), ""),
                )
            })
            .collect()
    };
    let (o, n) = (index(old), index(new));
    let ids = |m: &BTreeMap<String, String>, other: &BTreeMap<String, String>| -> Vec<String> {
        m.keys()
            .filter(|k| !other.contains_key(*k))
            .cloned()
            .collect()
    };
    let changed: Vec<String> = n
        .iter()
        .filter(|(k, v)| o.get(*k).is_some_and(|x| x != *v))
        .map(|(k, _)| k.clone())
        .collect();
    let _ = writeln!(s, "- Rules added: {}", ids(&n, &o).join(", "));
    let _ = writeln!(
        s,
        "- Rules removed from the active set: {}",
        ids(&o, &n).join(", ")
    );
    let _ = writeln!(
        s,
        "- Rules edited (show old and new side by side): {}",
        changed.join(", ")
    );
    let attrs = |b: &Bundle| -> BTreeMap<String, String> {
        b.vocabulary
            .attributes()
            .iter()
            .map(|(k, a)| (k.clone(), format!("{a:?}")))
            .collect()
    };
    let (oa, na) = (attrs(old), attrs(new));
    let _ = writeln!(
        s,
        "- Vocabulary attributes added: {}",
        ids(&na, &oa).join(", ")
    );
    let _ = writeln!(
        s,
        "- Vocabulary attributes changed: {}",
        na.iter()
            .filter(|(k, v)| oa.get(*k).is_some_and(|x| x != *v))
            .map(|(k, _)| k.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let cov = |b: &Bundle| b.rules.not_decidable().clone();
    let (oc, nc) = (cov(old), cov(new));
    let _ = writeln!(s, "- Not decidable added: {}", ids(&nc, &oc).join(", "));
    let _ = writeln!(s, "- Not decidable removed: {}", ids(&oc, &nc).join(", "));
    let _ = writeln!(s, "- ID-change map changes: {TODO}\n");
}

fn reference_agents(s: &mut String, dir: &Path, b: &Bundle, atlas: &Atlas) -> Result<(), Fail> {
    let root = dir.join("rules/reference-agents");
    let Ok(entries) = std::fs::read_dir(&root) else {
        let _ = writeln!(
            s,
            "No reference agents found under `rules/reference-agents`.\n"
        );
        return Ok(());
    };
    let mut cases: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    cases.sort();
    for case in cases {
        let Ok(bytes) = std::fs::read(case.join("input.yaml")) else {
            continue;
        };
        let f = aegis_engine::parse_offline_file(&bytes).map_err(Fail::invalid)?;
        let name = case
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let _ = writeln!(s, "### {name}\n");
        let mut ids: Vec<&str> = f.assets.iter().map(|a| a.id.as_str()).collect();
        ids.sort();
        for id in ids {
            let g = aegis_engine::offline_graph(&f, id).map_err(Fail::invalid)?;
            let g = aegis_engine::validate_graph(g, &b.vocabulary).map_err(Fail::invalid)?;
            let a = aegis_engine::assess(&g, b, atlas, &ControlStates::new());
            let _ = writeln!(
                s,
                "**{id}** ({}): score {} {}, potential {} {}\n",
                a.asset.asset_type,
                a.score.total,
                a.score.rating.as_str(),
                a.score.potential,
                a.score.potential_rating.as_str()
            );
            if !a.techniques.is_empty() {
                let _ = writeln!(
                    s,
                    "| Technique | Status | Severity | Score | Rules |\n|---|---|---|---|---|"
                );
                for t in &a.techniques {
                    let st = serde_json::to_value(t.status)
                        .ok()
                        .and_then(|v| v.as_str().map(str::to_owned))
                        .unwrap_or_default();
                    let _ = writeln!(
                        s,
                        "| {} {} | {st} | {} | {} | {} |",
                        t.technique_id,
                        t.name,
                        t.severity.as_str(),
                        t.score.residual,
                        t.rule_ids.join(", ")
                    );
                }
                s.push('\n');
            }
            if !a.questions.is_empty() {
                let qs: Vec<String> = a
                    .questions
                    .iter()
                    .map(|q| format!("{}.{}", q.subject.asset_id, q.attribute))
                    .collect();
                let _ = writeln!(s, "Open questions: {}\n", qs.join(", "));
            }
        }
    }
    Ok(())
}
