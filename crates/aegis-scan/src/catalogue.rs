//! The capability catalogue (handoff Part C): parse, validate, fingerprint, sign-off and matching.
//! `catalogues/capability-map.yaml` and `catalogues/signoff.yaml` are compiled in by `build.rs`.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use chrono::NaiveDate;
use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/catalogue_files.rs"));

const MAX_FILE: usize = 1024 * 1024;

/// One `catalogues/signoff.yaml` entry (the crosswalk sign-off shape, keyed by `catalogue`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Signoff {
    pub catalogue: String,
    pub version: String,
    /// Fingerprint, hex.
    pub sha256: String,
    pub atlas_release: String,
    pub approved_by: String,
    pub approved_on: NaiveDate,
    pub review_sheet: String,
}

/// What a row matches.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[allow(missing_docs)]
pub enum Match {
    /// Every token is among the tool name's tokens.
    ToolTokens { tokens: Vec<String> },
    /// A top-level key of `inputSchema.properties`, lowercased.
    SchemaProperty { name: String },
    /// Exact scope string of a provider.
    OauthScope { provider: String, scope: String },
}

/// Where a row comes from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct RowSource {
    pub title: String,
    pub url: String,
    pub locator: String,
}

/// One catalogue row.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(missing_docs)]
pub struct Row {
    pub id: String,
    #[serde(rename = "match")]
    pub matcher: Match,
    pub capability: String,
    pub confidence: String,
    pub source: RowSource,
    pub reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    catalogue: String,
    version: String,
    providers: Vec<String>,
    rows: Vec<Row>,
}

/// A validated catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalogue {
    /// `catalogue` field.
    pub id: String,
    /// Semantic version.
    pub version: String,
    /// Providers for scope rows.
    pub providers: Vec<String>,
    /// Rows, in file order.
    pub rows: Vec<Row>,
    /// ADR 0028 fingerprint, lowercase hex.
    pub fingerprint_hex: String,
    /// The matching sign-off, if any.
    pub signoff: Option<Signoff>,
}

fn from_yaml<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_aliases: 0,
            max_anchors: 0,
            max_documents: 1,
            max_depth: 8,
        },
        merge_keys: serde_saphyr::MergeKeyPolicy::Error,
        strict_booleans: true,
        reject_unsupported_tags: true,
    };
    serde_saphyr::from_slice_with_options(bytes, options).map_err(|e| {
        let at = e
            .location()
            .map(|l| format!(" (line {}, column {})", l.line(), l.column()))
            .unwrap_or_default();
        let m: String = e
            .without_snippet()
            .to_string()
            .chars()
            .take(500)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        format!("{m}{at}")
    })
}

fn normalise(b: &[u8]) -> Vec<u8> {
    String::from_utf8_lossy(b)
        .replace("\r\n", "\n")
        .into_bytes()
}

fn is_semver(v: &str) -> bool {
    let p: Vec<&str> = v.split('.').collect();
    p.len() == 3
        && p.iter().all(|x| {
            !x.is_empty()
                && x.len() <= 9
                && x.bytes().all(|c| c.is_ascii_digit())
                && (*x == "0" || !x.starts_with('0'))
        })
}

fn slug(s: &str, max: usize) -> bool {
    (1..=max).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn text(s: &str, max: usize) -> bool {
    let n = s.chars().count();
    (1..=max).contains(&n) && !s.chars().any(char::is_control)
}

/// The vocabulary's `capability` values.
fn capability_values() -> Result<BTreeSet<String>, String> {
    let b = aegis_engine::bundled().map_err(|e| format!("rule bundle is invalid: {e}"))?;
    let a = b
        .vocabulary
        .attribute("capabilities")
        .ok_or("vocabulary has no capabilities attribute")?;
    Ok(a.values.keys().cloned().collect())
}

/// Parse `catalogues/signoff.yaml` (a list; empty means none).
pub fn parse_signoffs(bytes: &[u8]) -> Result<Vec<Signoff>, String> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(Vec::new());
    }
    from_yaml(&normalise(bytes)).map_err(|m| format!("catalogues/signoff.yaml: {m}"))
}

/// Validate a catalogue file and attach the matching sign-off. Empty bytes mean no catalogue.
/// Every error is collected.
pub fn parse(
    bytes: &[u8],
    signoff_bytes: &[u8],
    atlas_sha256_hex: &str,
) -> Result<Option<Catalogue>, Vec<String>> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    if bytes.len() > MAX_FILE {
        return Err(vec![
            "capability-map.yaml: file is larger than 1 MiB".into(),
        ]);
    }
    let mut errors = Vec::new();
    let signoffs = parse_signoffs(signoff_bytes).unwrap_or_else(|e| {
        errors.push(e);
        Vec::new()
    });
    let raw: RawFile =
        from_yaml(&normalise(bytes)).map_err(|m| vec![format!("capability-map.yaml: {m}")])?;
    let caps = capability_values().map_err(|e| vec![e])?;
    let mut err = |m: String| errors.push(m);
    if !slug(&raw.catalogue, 40) {
        err("catalogue: 1 to 40 of a-z, 0-9, -".into());
    }
    if !is_semver(&raw.version) {
        err("version: must be MAJOR.MINOR.PATCH".into());
    }
    let mut seen = BTreeSet::new();
    for p in &raw.providers {
        if !slug(p, 40) || !seen.insert(p) {
            err(format!("providers: '{}' is invalid or repeated", clip(p)));
        }
    }
    let mut ids = BTreeSet::new();
    for (i, r) in raw.rows.iter().enumerate() {
        let at = format!("rows[{i}]");
        if !slug(&r.id, 60) || !ids.insert(&r.id) {
            err(format!("{at}.id: '{}' is invalid or repeated", clip(&r.id)));
        }
        match &r.matcher {
            Match::ToolTokens { tokens } => {
                if tokens.is_empty()
                    || tokens.iter().any(|t| {
                        t.is_empty()
                            || !t
                                .bytes()
                                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                    })
                {
                    err(format!("{at}.match.tokens: one or more of a-z, 0-9"));
                }
            }
            Match::SchemaProperty { name } => {
                if !text(name, 64) || name.to_lowercase() != *name {
                    err(format!("{at}.match.name: 1 to 64 characters, lowercase"));
                }
            }
            Match::OauthScope { provider, scope } => {
                if !raw.providers.contains(provider) {
                    err(format!("{at}.match.provider: not in providers"));
                }
                if !text(scope, 500) {
                    err(format!("{at}.match.scope: 1 to 500 characters"));
                }
            }
        }
        if !caps.contains(&r.capability) {
            err(format!(
                "{at}.capability: '{}' is not a vocabulary capability",
                clip(&r.capability)
            ));
        }
        if !matches!(r.confidence.as_str(), "high" | "medium" | "low") {
            err(format!("{at}.confidence: high, medium or low"));
        }
        if !text(&r.source.title, 300)
            || !text(&r.source.locator, 200)
            || !r.source.url.starts_with("https://")
            || !text(&r.source.url, 2048)
        {
            err(format!(
                "{at}.source: title, https url and locator are required"
            ));
        }
        if !text(&r.reason, 600) {
            err(format!("{at}.reason: 1 to 600 characters"));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let fingerprint_hex = aegis_engine::crosswalk::fingerprint(bytes, atlas_sha256_hex);
    let signoff = signoffs.into_iter().find(|s| {
        s.catalogue == raw.catalogue
            && s.version == raw.version
            && s.sha256.eq_ignore_ascii_case(&fingerprint_hex)
    });
    Ok(Some(Catalogue {
        id: raw.catalogue,
        version: raw.version,
        providers: raw.providers,
        rows: raw.rows,
        fingerprint_hex,
        signoff,
    }))
}

fn clip(s: &str) -> String {
    s.chars()
        .take(80)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

type Bundled = Result<Option<Catalogue>, Vec<String>>;
static BUNDLED: OnceLock<Bundled> = OnceLock::new();

/// The compiled-in catalogue, validated once. `Ok(None)` when the file is not in the build.
pub fn bundled() -> Result<Option<&'static Catalogue>, &'static [String]> {
    BUNDLED
        .get_or_init(|| {
            let atlas = aegis_data::pinned().map_err(|e| vec![e.to_string()])?;
            parse(
                CATALOGUE_FILE.as_bytes(),
                SIGNOFF_FILE.as_bytes(),
                &atlas.sha256_hex(),
            )
        })
        .as_ref()
        .map(Option::as_ref)
        .map_err(Vec::as_slice)
}

/// A tool name's tokens: split on `_ - . / space` and on lower-to-upper case changes, lowercased.
pub fn tokens(name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in name.chars() {
        if matches!(c, '_' | '-' | '.' | '/' | ' ') {
            if !cur.is_empty() {
                out.insert(std::mem::take(&mut cur));
            }
            prev_lower = false;
            continue;
        }
        if c.is_uppercase() && prev_lower && !cur.is_empty() {
            out.insert(std::mem::take(&mut cur));
        }
        prev_lower = c.is_lowercase();
        cur.extend(c.to_lowercase());
    }
    if !cur.is_empty() {
        out.insert(cur);
    }
    out
}

impl Catalogue {
    /// True when a sign-off matches.
    pub fn signed(&self) -> bool {
        self.signoff.is_some()
    }

    /// Union of every tool row matching the name or a top-level schema property.
    pub fn tool_capabilities(&self, tool_name: &str, properties: &[String]) -> BTreeSet<String> {
        let toks = tokens(tool_name);
        self.rows
            .iter()
            .filter(|r| match &r.matcher {
                Match::ToolTokens { tokens } => tokens.iter().all(|t| toks.contains(t)),
                Match::SchemaProperty { name } => properties.iter().any(|p| p == name),
                Match::OauthScope { .. } => false,
            })
            .map(|r| r.capability.clone())
            .collect()
    }

    /// Capabilities of one scope; empty when no row maps it. For `microsoft`, a leading
    /// `https://graph.microsoft.com/` (any case) is stripped first: the catalogue uses the short
    /// form such as `Mail.Send` (orchestrator addition to Part C).
    pub fn scope_capabilities(&self, provider: &str, scope: &str) -> BTreeSet<String> {
        const GRAPH: &str = "https://graph.microsoft.com/";
        let scope = match scope.get(..GRAPH.len()) {
            Some(p) if provider == "microsoft" && p.eq_ignore_ascii_case(GRAPH) => {
                &scope[GRAPH.len()..]
            }
            _ => scope,
        };
        self.rows
            .iter()
            .filter(|r| {
                matches!(&r.matcher, Match::OauthScope { provider: p, scope: s } if p == provider && s == scope)
            })
            .map(|r| r.capability.clone())
            .collect()
    }
}
