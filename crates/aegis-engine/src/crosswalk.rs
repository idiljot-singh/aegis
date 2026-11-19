//! Crosswalk files: parse, validate, fingerprint, sign-off (ADR 0028; handoff Part X).
//! One file per framework in `crosswalks/<id>.yaml`, compiled into the programs by `build.rs`.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::OnceLock;

use aegis_data::{Atlas, AtlasId, AtlasKind, IdChanges, Resolution};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::bundle::normalise;
use crate::len_in;
use crate::rules::RuleErrorCode;
use crate::vocabulary::clip;

include!(concat!(env!("OUT_DIR"), "/crosswalk_files.rs"));

const MAX_FILE: usize = 1024 * 1024;
const SIGNOFF_PATH: &str = "crosswalks/signoff.yaml";

/// What kind of problem a validation error is (X2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum CrosswalkErrorCode {
    Yaml,
    TooLarge,
    UnknownField,
    Header,
    Source,
    Item,
    AtlasId,
    UnknownItem,
    Relation,
    Confidence,
    SourceRef,
    Note,
    DuplicateEntry,
    Coverage,
    Signoff,
}

impl fmt::Display for CrosswalkErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        f.write_str(&s)
    }
}

/// One validation error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CrosswalkError {
    /// Repository path of the file.
    pub file: String,
    /// Index into `entries`, when the problem is in an entry.
    pub entry: Option<usize>,
    /// Path inside the file, like `entries[3].note`.
    pub path: String,
    /// Code.
    pub code: CrosswalkErrorCode,
    /// Plain message.
    pub message: String,
}

/// Every error found in a file (all are collected).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CrosswalkErrors {
    /// The errors, in the order found.
    pub errors: Vec<CrosswalkError>,
}

impl fmt::Display for CrosswalkErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for e in &self.errors {
            writeln!(f, "{} {} [{}]: {}", e.file, e.path, e.code, e.message)?;
        }
        Ok(())
    }
}

impl std::error::Error for CrosswalkErrors {}

/// The framework a crosswalk maps to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Framework {
    /// Name.
    pub name: String,
    /// Edition.
    pub version: String,
    /// `https://` link.
    pub url: String,
}

/// A source a row can cite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// ID within the file.
    pub id: String,
    /// Title.
    pub title: String,
    /// `https://` link.
    pub url: String,
}

/// A framework item (risk, control, article).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// Official identifier.
    pub id: String,
    /// Title.
    pub title: String,
    /// Optional grouping for screens.
    #[serde(default)]
    pub group: Option<String>,
}

/// How an ATLAS object relates to an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Relation {
    Equivalent,
    Related,
    Supports,
}

/// Curator's confidence (ADR 0028).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

/// Where a link comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum SourceKind {
    Published,
    Curator,
}

/// The source of one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntrySource {
    /// `published` or `curator`.
    pub kind: SourceKind,
    /// A source ID of the file.
    #[serde(rename = "ref")]
    pub source_ref: String,
    /// Section, table or page.
    pub locator: String,
}

/// One row: an ATLAS technique or mitigation linked to an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// Technique or mitigation ID.
    pub atlas: String,
    /// Item ID.
    pub item: String,
    /// Relation.
    pub relation: Relation,
    /// Confidence.
    pub confidence: Confidence,
    /// Source.
    pub source: EntrySource,
    /// The reason in plain words.
    pub note: String,
}

/// An item with no row, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unmapped {
    /// Item ID.
    pub item: String,
    /// Reason, 20 to 600 characters.
    pub reason: String,
}

/// A matching `crosswalks/signoff.yaml` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrosswalkSignoff {
    /// Crosswalk ID.
    pub crosswalk: String,
    /// Version.
    pub version: String,
    /// Fingerprint, hex.
    pub sha256: String,
    /// ATLAS release.
    pub atlas_release: String,
    /// Who approved.
    pub approved_by: String,
    /// When.
    pub approved_on: NaiveDate,
    /// Review sheet path.
    pub review_sheet: String,
}

/// A validated crosswalk. `entries` are sorted by (`item`, `atlas`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Crosswalk {
    /// ID (equals the file stem).
    pub id: String,
    /// Semantic version.
    pub version: String,
    /// Title.
    pub title: String,
    /// Pinned ATLAS release it was written for.
    pub atlas_release: String,
    /// Framework.
    pub framework: Framework,
    /// Licence finding.
    pub licence: String,
    /// Sources.
    pub sources: Vec<Source>,
    /// Items, in file order.
    pub items: Vec<Item>,
    /// Rows, sorted.
    pub entries: Vec<Entry>,
    /// Items without rows.
    pub unmapped: Vec<Unmapped>,
    /// Fingerprint, lowercase hex.
    pub fingerprint_hex: String,
    /// The matching sign-off, if any.
    pub signoff: Option<CrosswalkSignoff>,
}

impl Crosswalk {
    /// Attach the entry of `signoffs` that matches this crosswalk's ID, version and fingerprint.
    #[must_use]
    pub fn with_signoffs(mut self, signoffs: &[CrosswalkSignoff]) -> Crosswalk {
        self.signoff = signoffs
            .iter()
            .find(|s| {
                s.crosswalk == self.id
                    && s.version == self.version
                    && s.sha256.eq_ignore_ascii_case(&self.fingerprint_hex)
            })
            .cloned();
        self
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    schema: u32,
    id: String,
    version: String,
    title: String,
    atlas_release: String,
    framework: Framework,
    licence: String,
    sources: Vec<Source>,
    items: Vec<Item>,
    entries: Vec<RawEntry>,
    #[serde(default)]
    unmapped: Vec<Unmapped>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
    atlas: String,
    item: String,
    relation: String,
    confidence: String,
    source: RawSource,
    note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    kind: String,
    #[serde(rename = "ref")]
    source_ref: String,
    locator: String,
}

/// Fingerprint of one crosswalk (X3, orchestrator decision): SHA-256 over the file bytes with
/// every `\r\n` replaced by `\n`, immediately followed by the 64-character lowercase hex SHA-256
/// of the pinned ATLAS file (as `Atlas::sha256_hex`, which the rule bundle also uses). No header
/// line, no separator. Returned as lowercase hex.
pub fn fingerprint(bytes: &[u8], atlas_sha256_hex: &str) -> String {
    let mut h = Sha256::new();
    h.update(normalise(bytes));
    h.update(atlas_sha256_hex.as_bytes());
    crate::hex(&h.finalize())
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

fn pattern(s: &str, min: usize, max: usize, extra: &[u8]) -> bool {
    (min..=max).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(&c))
}

fn item_id_ok(s: &str) -> bool {
    (1..=40).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._():-".contains(&c))
}

fn https(s: &str) -> bool {
    s.starts_with("https://") && s.chars().count() <= 2048
}

/// Validate one crosswalk file. `path` is the repository path (`crosswalks/<id>.yaml`); its stem
/// must equal `id`. Every error is collected (X2). Sign-off is not matched here; see
/// [`Crosswalk::with_signoffs`].
pub fn validate_crosswalk(
    path: &str,
    bytes: &[u8],
    atlas: &Atlas,
    id_changes: &IdChanges,
) -> Result<Crosswalk, CrosswalkErrors> {
    let mut errors: Vec<CrosswalkError> = Vec::new();
    let mut err = |entry: Option<usize>, p: String, code, message: String| {
        errors.push(CrosswalkError {
            file: path.to_owned(),
            entry,
            path: p,
            code,
            message,
        });
    };
    if bytes.len() > MAX_FILE {
        err(
            None,
            String::new(),
            CrosswalkErrorCode::TooLarge,
            "file is larger than 1 MiB".into(),
        );
        return Err(CrosswalkErrors { errors });
    }
    let raw: RawFile = match crate::from_yaml(&normalise(bytes), 12) {
        Ok(r) => r,
        Err((code, m)) => {
            let code = match code {
                RuleErrorCode::UnknownField => CrosswalkErrorCode::UnknownField,
                _ => CrosswalkErrorCode::Yaml,
            };
            err(None, String::new(), code, m);
            return Err(CrosswalkErrors { errors });
        }
    };

    // 2 header
    let h = CrosswalkErrorCode::Header;
    let stem = path
        .rsplit('/')
        .next()
        .and_then(|f| f.strip_suffix(".yaml"))
        .unwrap_or("");
    if raw.schema != 1 {
        err(None, "schema".into(), h, "schema must be 1".into());
    }
    if !pattern(&raw.id, 3, 40, b"-") {
        err(
            None,
            "id".into(),
            h,
            "id must match ^[a-z0-9-]{3,40}$".into(),
        );
    } else if raw.id != stem {
        err(
            None,
            "id".into(),
            h,
            format!("id '{}' must equal the file name '{stem}'", raw.id),
        );
    }
    if !is_semver(&raw.version) {
        err(
            None,
            "version".into(),
            h,
            "version must be semantic, like 1.0.0".into(),
        );
    }
    if raw.atlas_release != atlas.release() {
        err(
            None,
            "atlas_release".into(),
            h,
            format!(
                "atlas_release must equal the pinned release {}",
                atlas.release()
            ),
        );
    }
    if !len_in(&raw.title, 1, 120) {
        err(
            None,
            "title".into(),
            h,
            "title must be 1 to 120 characters".into(),
        );
    }
    if !len_in(&raw.framework.name, 1, 200) {
        err(
            None,
            "framework.name".into(),
            h,
            "must be 1 to 200 characters".into(),
        );
    }
    if !len_in(&raw.framework.version, 1, 40) {
        err(
            None,
            "framework.version".into(),
            h,
            "must be 1 to 40 characters".into(),
        );
    }
    if !https(&raw.framework.url) {
        err(
            None,
            "framework.url".into(),
            h,
            "must start with https:// and be at most 2,048 characters".into(),
        );
    }
    if !len_in(&raw.licence, 1, 300) {
        err(
            None,
            "licence".into(),
            h,
            "licence must be 1 to 300 characters".into(),
        );
    }

    // 3 sources
    let mut source_ids: BTreeSet<&str> = BTreeSet::new();
    if raw.sources.is_empty() {
        err(
            None,
            "sources".into(),
            CrosswalkErrorCode::Source,
            "at least one source is required".into(),
        );
    }
    for (i, s) in raw.sources.iter().enumerate() {
        let c = CrosswalkErrorCode::Source;
        if !pattern(&s.id, 1, 40, b"-") {
            err(
                None,
                format!("sources[{i}].id"),
                c,
                "id must match ^[a-z0-9-]{1,40}$".into(),
            );
        } else if !source_ids.insert(s.id.as_str()) {
            err(
                None,
                format!("sources[{i}].id"),
                c,
                format!("duplicate source id '{}'", s.id),
            );
        }
        if !len_in(&s.title, 1, 200) {
            err(
                None,
                format!("sources[{i}].title"),
                c,
                "title must be 1 to 200 characters".into(),
            );
        }
        if !https(&s.url) {
            err(
                None,
                format!("sources[{i}].url"),
                c,
                "url must start with https:// and be at most 2,048 characters".into(),
            );
        }
    }

    // 4 items
    let mut item_ids: BTreeSet<&str> = BTreeSet::new();
    if raw.items.is_empty() {
        err(
            None,
            "items".into(),
            CrosswalkErrorCode::Item,
            "at least one item is required".into(),
        );
    }
    for (i, it) in raw.items.iter().enumerate() {
        let c = CrosswalkErrorCode::Item;
        if !item_id_ok(&it.id) {
            err(
                None,
                format!("items[{i}].id"),
                c,
                "id must match ^[A-Za-z0-9._():-]{1,40}$".into(),
            );
        } else if !item_ids.insert(it.id.as_str()) {
            err(
                None,
                format!("items[{i}].id"),
                c,
                format!("duplicate item id '{}'", it.id),
            );
        }
        if !len_in(&it.title, 1, 200) {
            err(
                None,
                format!("items[{i}].title"),
                c,
                "title must be 1 to 200 characters".into(),
            );
        }
        if it.group.as_deref().is_some_and(|g| !len_in(g, 1, 80)) {
            err(
                None,
                format!("items[{i}].group"),
                c,
                "group must be 1 to 80 characters".into(),
            );
        }
    }

    // 5 to 11 entries
    let mut entries: Vec<Entry> = Vec::new();
    let mut seen: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut mapped: BTreeSet<&str> = BTreeSet::new();
    for (i, e) in raw.entries.iter().enumerate() {
        let at = |f: &str| format!("entries[{i}].{f}");
        let mut ok = true;
        let kind = match id_changes.resolve(&e.atlas, atlas) {
            Resolution::Current(id) => match id.kind() {
                k @ (AtlasKind::Technique | AtlasKind::Mitigation) => Some(k),
                _ => {
                    err(
                        Some(i),
                        at("atlas"),
                        CrosswalkErrorCode::AtlasId,
                        format!("{} is not a technique or mitigation ID", clip(&e.atlas)),
                    );
                    ok = false;
                    None
                }
            },
            Resolution::Replaced { original, by, .. } => {
                let by: Vec<&str> = by.iter().map(AtlasId::as_str).collect();
                err(
                    Some(i),
                    at("atlas"),
                    CrosswalkErrorCode::AtlasId,
                    format!(
                        "{original} was replaced by {} in ATLAS {}",
                        by.join(", "),
                        atlas.release()
                    ),
                );
                ok = false;
                None
            }
            Resolution::Removed { original, .. } => {
                err(
                    Some(i),
                    at("atlas"),
                    CrosswalkErrorCode::AtlasId,
                    format!(
                        "{original} was removed in ATLAS {} with no successor",
                        atlas.release()
                    ),
                );
                ok = false;
                None
            }
            _ => {
                err(
                    Some(i),
                    at("atlas"),
                    CrosswalkErrorCode::AtlasId,
                    format!("{} is not an ATLAS technique or mitigation", clip(&e.atlas)),
                );
                ok = false;
                None
            }
        };
        if !item_ids.contains(e.item.as_str()) {
            err(
                Some(i),
                at("item"),
                CrosswalkErrorCode::UnknownItem,
                format!("item '{}' is not defined in items", clip(&e.item)),
            );
            ok = false;
        }
        let relation = match (e.relation.as_str(), kind) {
            ("equivalent", Some(AtlasKind::Technique)) => Some(Relation::Equivalent),
            ("related", Some(AtlasKind::Technique)) => Some(Relation::Related),
            ("supports", Some(AtlasKind::Mitigation)) => Some(Relation::Supports),
            (r, k) => {
                if k.is_some() {
                    err(
                        Some(i),
                        at("relation"),
                        CrosswalkErrorCode::Relation,
                        format!(
                            "relation '{}' is not allowed here; technique rows use equivalent or related, mitigation rows use supports",
                            clip(r)
                        ),
                    );
                }
                ok = false;
                None
            }
        };
        let source_kind = match e.source.kind.as_str() {
            "published" => Some(SourceKind::Published),
            "curator" => Some(SourceKind::Curator),
            k => {
                err(
                    Some(i),
                    at("source.kind"),
                    CrosswalkErrorCode::SourceRef,
                    format!("source.kind '{}' must be published or curator", clip(k)),
                );
                ok = false;
                None
            }
        };
        let confidence = match e.confidence.as_str() {
            "high" if source_kind == Some(SourceKind::Published) => Some(Confidence::High),
            "high" => {
                if source_kind.is_some() {
                    err(
                        Some(i),
                        at("confidence"),
                        CrosswalkErrorCode::Confidence,
                        "high confidence needs source.kind published".into(),
                    );
                }
                ok = false;
                None
            }
            "medium" => Some(Confidence::Medium),
            "low" => Some(Confidence::Low),
            c => {
                err(
                    Some(i),
                    at("confidence"),
                    CrosswalkErrorCode::Confidence,
                    format!("confidence '{}' must be high, medium or low", clip(c)),
                );
                ok = false;
                None
            }
        };
        if !source_ids.contains(e.source.source_ref.as_str()) {
            err(
                Some(i),
                at("source.ref"),
                CrosswalkErrorCode::SourceRef,
                format!("source '{}' is not in sources", clip(&e.source.source_ref)),
            );
            ok = false;
        }
        if !len_in(&e.source.locator, 1, 200) {
            err(
                Some(i),
                at("source.locator"),
                CrosswalkErrorCode::SourceRef,
                "locator must be 1 to 200 characters".into(),
            );
            ok = false;
        }
        let note = e.note.trim();
        if !len_in(note, 20, 600) || note.contains(['\n', '\r']) {
            err(
                Some(i),
                at("note"),
                CrosswalkErrorCode::Note,
                "note must be 20 to 600 characters on one line".into(),
            );
            ok = false;
        }
        if !seen.insert((e.atlas.as_str(), e.item.as_str())) {
            err(
                Some(i),
                format!("entries[{i}]"),
                CrosswalkErrorCode::DuplicateEntry,
                format!(
                    "{} and {} are already linked",
                    clip(&e.atlas),
                    clip(&e.item)
                ),
            );
            ok = false;
        }
        mapped.insert(e.item.as_str());
        if let (true, Some(relation), Some(confidence), Some(kind)) =
            (ok, relation, confidence, source_kind)
        {
            entries.push(Entry {
                atlas: e.atlas.clone(),
                item: e.item.clone(),
                relation,
                confidence,
                source: EntrySource {
                    kind,
                    source_ref: e.source.source_ref.clone(),
                    locator: e.source.locator.clone(),
                },
                note: note.to_owned(),
            });
        }
    }

    // 12 coverage
    let mut unmapped_items: BTreeSet<&str> = BTreeSet::new();
    for (i, u) in raw.unmapped.iter().enumerate() {
        let c = CrosswalkErrorCode::Coverage;
        if !item_ids.contains(u.item.as_str()) {
            err(
                None,
                format!("unmapped[{i}].item"),
                c,
                format!("item '{}' is not defined in items", clip(&u.item)),
            );
        } else if mapped.contains(u.item.as_str()) {
            err(
                None,
                format!("unmapped[{i}].item"),
                c,
                format!(
                    "item '{}' has entries and cannot be unmapped",
                    clip(&u.item)
                ),
            );
        } else if !unmapped_items.insert(u.item.as_str()) {
            err(
                None,
                format!("unmapped[{i}].item"),
                c,
                format!("item '{}' is listed twice", clip(&u.item)),
            );
        }
        if !len_in(u.reason.trim(), 20, 600) {
            err(
                None,
                format!("unmapped[{i}].reason"),
                c,
                "reason must be 20 to 600 characters".into(),
            );
        }
    }
    for (i, it) in raw.items.iter().enumerate() {
        if !mapped.contains(it.id.as_str()) && !unmapped_items.contains(it.id.as_str()) {
            err(
                None,
                format!("items[{i}]"),
                CrosswalkErrorCode::Coverage,
                format!(
                    "item '{}' has no entry and is not listed in unmapped",
                    clip(&it.id)
                ),
            );
        }
    }

    if !errors.is_empty() {
        return Err(CrosswalkErrors { errors });
    }
    entries.sort_by(|a, b| a.item.cmp(&b.item).then_with(|| a.atlas.cmp(&b.atlas)));
    Ok(Crosswalk {
        id: raw.id,
        version: raw.version,
        title: raw.title,
        atlas_release: raw.atlas_release,
        framework: raw.framework,
        licence: raw.licence,
        sources: raw.sources,
        items: raw.items,
        entries,
        unmapped: raw.unmapped,
        fingerprint_hex: fingerprint(bytes, &atlas.sha256_hex()),
        signoff: None,
    })
}

/// Parse `crosswalks/signoff.yaml` (a list; empty or missing file means no sign-offs).
pub fn parse_signoffs(bytes: &[u8]) -> Result<Vec<CrosswalkSignoff>, CrosswalkErrors> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(Vec::new());
    }
    crate::from_yaml::<Vec<CrosswalkSignoff>>(&normalise(bytes), 8).map_err(|(_, m)| {
        CrosswalkErrors {
            errors: vec![CrosswalkError {
                file: SIGNOFF_PATH.to_owned(),
                entry: None,
                path: String::new(),
                code: CrosswalkErrorCode::Signoff,
                message: m,
            }],
        }
    })
}

/// Validate a set of crosswalk files (repository path, bytes) and match sign-offs. Sorted by ID.
/// Errors from every file are returned together.
pub fn validate_crosswalks(
    files: &[(String, Vec<u8>)],
    signoff_bytes: &[u8],
    atlas: &Atlas,
    id_changes: &IdChanges,
) -> Result<Vec<Crosswalk>, CrosswalkErrors> {
    let mut errors = Vec::new();
    let signoffs = match parse_signoffs(signoff_bytes) {
        Ok(s) => s,
        Err(e) => {
            errors.extend(e.errors);
            Vec::new()
        }
    };
    let mut out: Vec<Crosswalk> = Vec::new();
    for (path, bytes) in files {
        match validate_crosswalk(path, bytes, atlas, id_changes) {
            Ok(c) => out.push(c.with_signoffs(&signoffs)),
            Err(e) => errors.extend(e.errors),
        }
    }
    if errors.is_empty() {
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    } else {
        Err(CrosswalkErrors { errors })
    }
}

static BUNDLED: OnceLock<Result<Vec<Crosswalk>, CrosswalkErrors>> = OnceLock::new();

/// The compiled-in crosswalks, validated against the pinned ATLAS release, built once. An invalid
/// file returns the errors; programs refuse to start, as for rules.
pub fn bundled_crosswalks() -> Result<&'static [Crosswalk], &'static CrosswalkErrors> {
    BUNDLED
        .get_or_init(|| {
            let atlas_err = |m: String| CrosswalkErrors {
                errors: vec![CrosswalkError {
                    file: "data/atlas".into(),
                    entry: None,
                    path: String::new(),
                    code: CrosswalkErrorCode::Yaml,
                    message: m,
                }],
            };
            let atlas = aegis_data::pinned().map_err(|e| atlas_err(e.to_string()))?;
            let idc = aegis_data::pinned_id_changes().map_err(|e| atlas_err(e.to_string()))?;
            let files: Vec<(String, Vec<u8>)> = CROSSWALK_FILES
                .iter()
                .map(|(p, c)| ((*p).to_owned(), c.as_bytes().to_vec()))
                .collect();
            validate_crosswalks(&files, CROSSWALK_SIGNOFF_FILE.as_bytes(), atlas, idc)
        })
        .as_ref()
        .map(Vec::as_slice)
}
