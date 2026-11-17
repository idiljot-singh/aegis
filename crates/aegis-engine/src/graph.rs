//! The asset graph given to the engine (handoff A5).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::len_in;
use crate::vocabulary::{Vocabulary, clip};

/// One asset and its two-step outgoing neighbourhood.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetGraphInput {
    /// Must be 1.
    pub format: u32,
    /// The asset being assessed.
    pub focus: String,
    /// Assets.
    pub assets: Vec<AssetInput>,
    /// Links.
    pub links: Vec<LinkInput>,
}

/// One asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetInput {
    /// UUID, or `^[a-z0-9][a-z0-9-]{0,63}$` in offline files.
    pub id: String,
    /// Asset type.
    #[serde(rename = "type")]
    pub asset_type: String,
    /// Display name, never tested by rules.
    pub name: String,
    /// Attributes with provenance.
    #[serde(default)]
    pub attributes: BTreeMap<String, AttributeInput>,
}

/// One attribute value with its provenance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeInput {
    /// Value, encoded per ADR 0009.
    pub value: Value,
    /// Where it came from.
    pub source: Source,
    /// Reference such as a scan run.
    pub source_ref: Option<String>,
    /// User or token ID.
    pub set_by: Option<String>,
    /// RFC 3339 UTC time given by the caller.
    pub set_at: Option<String>,
}

/// Where an attribute value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Source {
    Manual,
    Scan,
    Discovery,
    Import,
    Mcp,
    Api,
}

/// A link.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkInput {
    /// From asset ID.
    pub from: String,
    /// Link type.
    pub rel: String,
    /// To asset ID.
    pub to: String,
}

/// One input problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphError {
    /// Like `assets[3].attributes.autonomy`.
    pub path: String,
    /// Machine code.
    pub code: &'static str,
    /// Plain message.
    pub message: String,
}

/// Every problem found in an input graph or offline file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
pub struct GraphErrors {
    /// The problems.
    pub errors: Vec<GraphError>,
}

impl fmt::Display for GraphErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for e in &self.errors {
            writeln!(f, "{}: {}: {}", e.path, e.code, e.message)?;
        }
        Ok(())
    }
}

fn one(path: impl Into<String>, code: &'static str, message: impl Into<String>) -> GraphErrors {
    GraphErrors {
        errors: vec![GraphError {
            path: path.into(),
            code,
            message: message.into(),
        }],
    }
}

/// A graph that passed [`validate_graph`]. Normalised: assets and links sorted, sets sorted.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedAssetGraph {
    pub(crate) input: AssetGraphInput,
    /// Index into `input.assets` by asset ID.
    pub(crate) index: BTreeMap<String, usize>,
    /// Outgoing links per asset, sorted by (rel, to).
    pub(crate) out: BTreeMap<String, Vec<(String, String)>>,
}

impl ValidatedAssetGraph {
    /// The normalised input, as stored with the assessment.
    pub fn input(&self) -> &AssetGraphInput {
        &self.input
    }

    pub(crate) fn asset(&self, id: &str) -> Option<&AssetInput> {
        self.index.get(id).and_then(|i| self.input.assets.get(*i))
    }

    pub(crate) fn focus(&self) -> Option<&AssetInput> {
        self.asset(&self.input.focus)
    }

    /// Targets of outgoing links of `rel` from `id`, ascending.
    pub(crate) fn targets<'a>(
        &'a self,
        id: &str,
        rel: &'a str,
    ) -> impl Iterator<Item = &'a AssetInput> {
        self.out
            .get(id)
            .into_iter()
            .flatten()
            .filter(move |(r, _)| r == rel)
            .filter_map(|(_, to)| self.asset(to))
    }
}

fn id_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let offline = !b.is_empty()
        && b.len() <= 64
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-');
    let uuid = b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit(),
        });
    offline || uuid
}

/// Check an input graph against the vocabulary and normalise it (A5).
pub fn validate_graph(
    input: AssetGraphInput,
    vocabulary: &Vocabulary,
) -> Result<ValidatedAssetGraph, GraphErrors> {
    let mut errors = Vec::new();
    let mut err = |path: String, code: &'static str, message: String| {
        errors.push(GraphError {
            path,
            code,
            message,
        });
    };
    if input.assets.len() > 20_000 || input.links.len() > 50_000 {
        return Err(one(
            "",
            "too_large",
            "at most 20,000 assets and 50,000 links per graph",
        ));
    }
    if input.format != 1 {
        err("format".into(), "format", "format must be 1".into());
    }
    let mut input = input;
    let mut index = BTreeMap::new();
    for (i, a) in input.assets.iter_mut().enumerate() {
        let p = format!("assets[{i}]");
        if !id_ok(&a.id) {
            err(
                format!("{p}.id"),
                "bad_id",
                format!("asset ID '{}' is not well formed", clip(&a.id)),
            );
        } else if index.insert(a.id.clone(), i).is_some() {
            err(
                format!("{p}.id"),
                "duplicate_id",
                format!("asset ID '{}' is used twice", a.id),
            );
        }
        if !vocabulary.has_type(&a.asset_type) {
            err(
                format!("{p}.type"),
                "bad_type",
                format!("unknown asset type '{}'", clip(&a.asset_type)),
            );
        }
        if !len_in(&a.name, 1, 200) {
            err(
                format!("{p}.name"),
                "bad_name",
                "name must be 1 to 200 characters".into(),
            );
        }
        if a.attributes.len() > 64 {
            err(
                format!("{p}.attributes"),
                "too_many_attributes",
                "at most 64 attributes per asset".into(),
            );
        }
        for (name, attr) in &mut a.attributes {
            let ap = format!("{p}.attributes.{}", clip(name));
            match vocabulary.validate_attribute(&a.asset_type, name, &attr.value) {
                Ok(v) => attr.value = v,
                Err(e) => err(ap.clone(), e.code, e.message),
            }
            if attr
                .source_ref
                .as_ref()
                .is_some_and(|s| s.chars().count() > 200)
            {
                err(
                    format!("{ap}.source_ref"),
                    "bad_provenance",
                    "source_ref is longer than 200 characters".into(),
                );
            }
            if attr.set_by.as_ref().is_some_and(|s| s.chars().count() > 64) {
                err(
                    format!("{ap}.set_by"),
                    "bad_provenance",
                    "set_by is longer than 64 characters".into(),
                );
            }
            if attr.set_at.as_ref().is_some_and(|s| {
                chrono::DateTime::parse_from_rfc3339(s)
                    .map_or(true, |t| t.offset().local_minus_utc() != 0)
            }) {
                err(
                    format!("{ap}.set_at"),
                    "bad_provenance",
                    "set_at must be an RFC 3339 UTC time".into(),
                );
            }
        }
    }
    let focus = input.focus.clone();
    if !index.contains_key(&focus) {
        err(
            "focus".into(),
            "bad_focus",
            "focus does not name an asset in assets".into(),
        );
    }
    let type_of = |id: &str| {
        index
            .get(id)
            .and_then(|i| input.assets.get(*i))
            .map(|a| a.asset_type.as_str())
    };
    let mut seen = BTreeSet::new();
    let mut out: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (i, l) in input.links.iter().enumerate() {
        let p = format!("links[{i}]");
        let (Some(ft), Some(tt)) = (type_of(&l.from), type_of(&l.to)) else {
            err(
                p,
                "bad_link",
                "both ends of a link must be assets in the graph".into(),
            );
            continue;
        };
        if l.from == l.to {
            err(p, "bad_link", "a link cannot point to its own asset".into());
        } else if !vocabulary.link_allowed(ft, &l.rel, tt) {
            err(
                p,
                "bad_link",
                format!("the vocabulary does not allow {ft} {} {tt}", clip(&l.rel)),
            );
        } else if !seen.insert(l.clone()) {
            err(p, "duplicate_link", "the same link is listed twice".into());
        } else {
            out.entry(l.from.clone())
                .or_default()
                .push((l.rel.clone(), l.to.clone()));
        }
    }
    // reachability: exactly the two-step outgoing neighbourhood of the focus
    let step1: BTreeSet<&str> = out
        .get(&focus)
        .into_iter()
        .flatten()
        .map(|(_, t)| t.as_str())
        .collect();
    let mut reach: BTreeSet<&str> = step1.clone();
    reach.insert(focus.as_str());
    for s in &step1 {
        reach.extend(out.get(*s).into_iter().flatten().map(|(_, t)| t.as_str()));
    }
    if index.contains_key(&focus) {
        for (i, l) in input.links.iter().enumerate() {
            if l.from != focus && !step1.contains(l.from.as_str()) {
                err(
                    format!("links[{i}]"),
                    "not_in_neighbourhood",
                    "link does not start at the focus or one step from it".into(),
                );
            }
        }
        for (i, a) in input.assets.iter().enumerate() {
            if !reach.contains(a.id.as_str()) {
                err(
                    format!("assets[{i}]"),
                    "not_in_neighbourhood",
                    format!(
                        "asset '{}' is not within two outgoing links of the focus",
                        clip(&a.id)
                    ),
                );
            }
        }
    }
    if !errors.is_empty() {
        return Err(GraphErrors { errors });
    }
    for v in out.values_mut() {
        v.sort();
    }
    input.assets.sort_by(|a, b| a.id.cmp(&b.id));
    input.links.sort();
    let index = input
        .assets
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id.clone(), i))
        .collect();
    Ok(ValidatedAssetGraph { input, index, out })
}

// ---------- offline files ----------

/// An offline file for `aegis-cli assess` and golden tests: plain attribute values.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfflineFile {
    /// Must be 1.
    pub format: u32,
    /// Assets.
    pub assets: Vec<OfflineAsset>,
    /// Links.
    #[serde(default)]
    pub links: Vec<LinkInput>,
}

/// An asset in an offline file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfflineAsset {
    /// ID.
    pub id: String,
    /// Type.
    #[serde(rename = "type")]
    pub asset_type: String,
    /// Name.
    pub name: String,
    /// Plain values.
    #[serde(default)]
    pub attributes: BTreeMap<String, Value>,
}

/// Parse an offline YAML file (limit 4 MiB, 2,000 assets, 10,000 links).
pub fn parse_offline_file(bytes: &[u8]) -> Result<OfflineFile, GraphErrors> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(one("", "too_large", "file is larger than 4 MiB"));
    }
    let f: OfflineFile = crate::from_yaml(bytes, 16).map_err(|(_, m)| one("", "yaml", m))?;
    if f.format != 1 {
        return Err(one("format", "format", "format must be 1"));
    }
    if f.assets.len() > 2000 || f.links.len() > 10_000 {
        return Err(one(
            "",
            "too_large",
            "at most 2,000 assets and 10,000 links",
        ));
    }
    let mut ids = BTreeSet::new();
    for (i, a) in f.assets.iter().enumerate() {
        if !ids.insert(a.id.as_str()) {
            return Err(one(
                format!("assets[{i}].id"),
                "duplicate_id",
                format!("asset ID '{}' is used twice", clip(&a.id)),
            ));
        }
    }
    Ok(f)
}

/// Build the graph for one asset of an offline file: the asset and its two-step outgoing
/// neighbourhood, attributes marked `source: import`.
pub fn offline_graph(file: &OfflineFile, focus: &str) -> Result<AssetGraphInput, GraphErrors> {
    if !file.assets.iter().any(|a| a.id == focus) {
        return Err(one(
            "focus",
            "bad_focus",
            format!("no asset '{}' in the file", clip(focus)),
        ));
    }
    let from = |ids: &BTreeSet<&str>| -> BTreeSet<&str> {
        file.links
            .iter()
            .filter(|l| ids.contains(l.from.as_str()))
            .map(|l| l.to.as_str())
            .collect()
    };
    let start: BTreeSet<&str> = [focus].into_iter().collect();
    let step1 = from(&start);
    let mut keep: BTreeSet<&str> = from(&step1);
    keep.extend(&step1);
    keep.insert(focus);
    let mut sources = step1;
    sources.insert(focus);
    Ok(AssetGraphInput {
        format: 1,
        focus: focus.to_owned(),
        assets: file
            .assets
            .iter()
            .filter(|a| keep.contains(a.id.as_str()))
            .map(|a| AssetInput {
                id: a.id.clone(),
                asset_type: a.asset_type.clone(),
                name: a.name.clone(),
                attributes: a
                    .attributes
                    .iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            AttributeInput {
                                value: v.clone(),
                                source: Source::Import,
                                source_ref: None,
                                set_by: None,
                                set_at: None,
                            },
                        )
                    })
                    .collect(),
            })
            .collect(),
        links: file
            .links
            .iter()
            .filter(|l| sources.contains(l.from.as_str()))
            .cloned()
            .collect(),
    })
}
