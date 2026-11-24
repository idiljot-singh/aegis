#![forbid(unsafe_code)]
//! Config import parsers (phase 2b handoff, Part I; ADR 0030, 0031).
//!
//! Pure (ADR 0002): takes the bytes of one file, returns typed proposals. No I/O, no clock.
//! Secret values never leave this crate: the parsers read `env`, `headers` and `args` values only
//! to decide whether a literal secret is there, and the output types have no field that could
//! hold such a value. Argument lists are not returned at all.

pub mod catalogue;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::{Map, Value, json};

pub use catalogue::Catalogue;

/// Largest accepted file (Part A).
pub const MAX_FILE: usize = 1024 * 1024;
const MAX_SERVERS: usize = 200;
const MAX_TOOLS: usize = 500;
const MAX_SCOPES: usize = 1000;
/// Most proposals per run (Part A).
pub const MAX_PROPOSALS: usize = 2000;
const MAX_NAME: usize = 200;
const MAX_DESCRIPTION: usize = 5000;

/// The three file kinds of phase 2b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum Kind {
    McpConfig,
    ToolsList,
    OauthScopes,
}

impl Kind {
    /// Stored spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::McpConfig => "mcp_config",
            Self::ToolsList => "tools_list",
            Self::OauthScopes => "oauth_scopes",
        }
    }

    /// `mcp_config` or `mcp-config` and so on.
    pub fn parse(s: &str) -> Option<Kind> {
        match s.replace('-', "_").as_str() {
            "mcp_config" => Some(Self::McpConfig),
            "tools_list" => Some(Self::ToolsList),
            "oauth_scopes" => Some(Self::OauthScopes),
            _ => None,
        }
    }
}

/// Why a file was refused. Messages never contain file content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// Over 1 MiB.
    TooLarge,
    /// Not strict JSON; the line of the first error.
    InvalidJson {
        /// 1-based line.
        line: usize,
    },
    /// No known shape, or not the shape of the requested kind.
    UnsupportedFile,
    /// A required target or server name is absent or of the wrong type.
    MissingTarget(&'static str),
    /// Past a per-run limit.
    TooManyItems(&'static str),
    /// `provider` is absent or not one of the catalogue's providers.
    UnknownProvider,
}

impl ScanError {
    /// The problem code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooLarge => "too_large",
            Self::InvalidJson { .. } => "invalid_json",
            Self::UnsupportedFile => "unsupported_file",
            Self::MissingTarget(_) => "missing_target",
            Self::TooManyItems(_) => "too_many_items",
            Self::UnknownProvider => "unknown_provider",
        }
    }
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("files are limited to 1 MiB"),
            Self::InvalidJson { line } => write!(
                f,
                "the file is not strict JSON (line {line}); comments and trailing commas are not accepted"
            ),
            Self::UnsupportedFile => {
                f.write_str("not an MCP client config, a tools/list result or an OAuth scope list")
            }
            Self::MissingTarget(m) | Self::TooManyItems(m) => f.write_str(m),
            Self::UnknownProvider => {
                f.write_str("provider must be one of the catalogue's providers")
            }
        }
    }
}

/// One MCP server entry of a client config, without any value from `env`, `headers` or `args`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Server {
    /// The entry's key.
    pub name: String,
    /// `stdio`, `streamable_http` or `sse`, when the entry shows it.
    pub transport: Option<&'static str>,
    /// A header held a literal secret.
    pub static_secret: bool,
    /// Where literal secrets were found, such as `env.GITHUB_TOKEN` (names only).
    pub secret_keys: BTreeSet<String>,
}

/// One tool of a `tools/list` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// Name, cleaned and truncated.
    pub name: String,
    /// Description, plain text, truncated.
    pub description: String,
    /// Top-level `inputSchema.properties` keys, lowercased.
    pub properties: Vec<String>,
    /// Annotations as `name: value` text, shown only.
    pub annotations: Vec<String>,
}

/// A parsed file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Parsed {
    McpConfig(Vec<Server>),
    ToolsList(Vec<Tool>),
    OauthScopes(Vec<String>),
}

impl Parsed {
    /// The kind of the file.
    pub fn kind(&self) -> Kind {
        match self {
            Self::McpConfig(_) => Kind::McpConfig,
            Self::ToolsList(_) => Kind::ToolsList,
            Self::OauthScopes(_) => Kind::OauthScopes,
        }
    }
}

/// The asset a fact or link is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetRef {
    /// The run's target asset.
    Target,
    /// The asset of the `create_asset` proposal at this index.
    Seq(usize),
}

impl AssetRef {
    fn json(self) -> Value {
        match self {
            Self::Target => json!("target"),
            Self::Seq(n) => json!({ "seq": n }),
        }
    }
}

/// A fact an import may set (Part I). Values are fixed spellings or catalogue capabilities.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Fact {
    Transport(&'static str),
    CredentialsInConfiguration(bool),
    Authentication(&'static str),
    Capabilities(BTreeSet<String>),
}

impl Fact {
    /// Attribute name.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Transport(_) => "transport",
            Self::CredentialsInConfiguration(_) => "credentials_in_configuration",
            Self::Authentication(_) => "authentication",
            Self::Capabilities(_) => "capabilities",
        }
    }

    /// Attribute value (ADR 0009 encoding).
    pub fn value(&self) -> Value {
        match self {
            Self::Transport(s) | Self::Authentication(s) => json!(s),
            Self::CredentialsInConfiguration(b) => json!(b),
            Self::Capabilities(c) => json!(c),
        }
    }
}

/// What a proposal does.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Op {
    CreateAsset {
        asset_type: &'static str,
        name: String,
        description: String,
        annotations: Vec<String>,
    },
    SetAttribute {
        asset: AssetRef,
        fact: Fact,
    },
    AddLink {
        from: AssetRef,
        rel: &'static str,
        to: AssetRef,
    },
}

/// A note for the review queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// The catalogue is missing or not signed: no capabilities were proposed.
    CatalogueUnsigned,
    /// No catalogue row matched; the item is the unknown scope, if any.
    NotMapped(Option<String>),
    /// A literal secret was found under this key name; the value was not kept.
    SecretFound(String),
}

impl Note {
    /// `{ code, ... }`.
    pub fn json(&self) -> Value {
        match self {
            Self::CatalogueUnsigned => json!({ "code": "catalogue_unsigned" }),
            Self::NotMapped(None) => json!({ "code": "not_mapped" }),
            Self::NotMapped(Some(i)) => json!({ "code": "not_mapped", "item": i }),
            Self::SecretFound(k) => json!({ "code": "secret_found", "key": k }),
        }
    }
}

/// One proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    /// What it does.
    pub op: Op,
    /// Notes.
    pub notes: Vec<Note>,
}

impl Proposal {
    /// `create_asset`, `set_attribute` or `add_link`.
    pub fn op_name(&self) -> &'static str {
        match self.op {
            Op::CreateAsset { .. } => "create_asset",
            Op::SetAttribute { .. } => "set_attribute",
            Op::AddLink { .. } => "add_link",
        }
    }

    /// The stored payload. Asset references are `"target"` or `{ "seq": n }`.
    pub fn payload(&self) -> Value {
        match &self.op {
            Op::CreateAsset {
                asset_type,
                name,
                description,
                annotations,
            } => json!({ "type": asset_type, "name": name, "description": description,
                         "annotations": annotations }),
            Op::SetAttribute { asset, fact } => {
                json!({ "asset": asset.json(), "name": fact.name(), "value": fact.value() })
            }
            Op::AddLink { from, rel, to } => {
                json!({ "from": from.json(), "rel": rel, "to": to.json() })
            }
        }
    }

    /// The `create_asset` this depends on (the asset a fact is on, a link's new end).
    pub fn parent(&self) -> Option<usize> {
        match self.op {
            Op::CreateAsset { .. } => None,
            Op::SetAttribute {
                asset: AssetRef::Seq(n),
                ..
            } => Some(n),
            Op::SetAttribute { .. } => None,
            Op::AddLink { from, to, .. } => match (to, from) {
                (AssetRef::Seq(n), _) | (_, AssetRef::Seq(n)) => Some(n),
                _ => None,
            },
        }
    }

    /// Notes as a JSON array.
    pub fn notes_json(&self) -> Value {
        Value::Array(self.notes.iter().map(Note::json).collect())
    }
}

/// The result of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    /// The detected or given kind.
    pub kind: Kind,
    /// Parents before children.
    pub proposals: Vec<Proposal>,
    /// Run-level notes.
    pub notes: Vec<Note>,
}

impl Scan {
    /// Run notes as a JSON array.
    pub fn notes_json(&self) -> Value {
        Value::Array(self.notes.iter().map(Note::json).collect())
    }
}

/// What the caller knows besides the bytes.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options<'a> {
    /// `None` is `kind=auto`.
    pub kind: Option<Kind>,
    /// The target asset's type, when a target is given.
    pub target_type: Option<&'a str>,
    /// For `tools_list` without an `mcp_server` target.
    pub server_name: Option<&'a str>,
    /// For `oauth_scopes`.
    pub provider: Option<&'a str>,
}

/// Bidirectional formatting and zero-width characters, dropped from names and text.
fn invisible(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// Drop control and invisible characters (keeping `\n` and `\t` when `multiline`), trim, truncate.
pub fn clean(s: &str, max: usize, multiline: bool) -> String {
    let s: String = s
        .chars()
        .filter(|c| !invisible(*c) && (!c.is_control() || (multiline && matches!(c, '\n' | '\t'))))
        .collect();
    s.trim().chars().take(max).collect()
}

/// Parse strict JSON. A leading UTF-8 byte order mark is skipped.
fn json(bytes: &[u8]) -> Result<Value, ScanError> {
    if bytes.len() > MAX_FILE {
        return Err(ScanError::TooLarge);
    }
    let b = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    serde_json::from_slice(b).map_err(|e| ScanError::InvalidJson { line: e.line() })
}

fn server_maps(v: &Value) -> Vec<&Map<String, Value>> {
    let mut out = Vec::new();
    for k in ["mcpServers", "servers"] {
        if let Some(m) = v.get(k).and_then(Value::as_object) {
            out.push(m);
        }
    }
    if let Some(p) = v.get("projects").and_then(Value::as_object) {
        out.extend(
            p.values()
                .filter_map(|x| x.get("mcpServers").and_then(Value::as_object)),
        );
    }
    out
}

fn tools_array(v: &Value) -> Option<&Vec<Value>> {
    v.get("tools")
        .and_then(Value::as_array)
        .or_else(|| v.pointer("/result/tools").and_then(Value::as_array))
}

fn scopes_array(v: &Value) -> Option<&Vec<Value>> {
    let a = v
        .as_array()
        .or_else(|| v.get("scopes").and_then(Value::as_array))?;
    a.iter().all(Value::is_string).then_some(a)
}

fn fits(kind: Kind, v: &Value) -> bool {
    v.is_object() && kind == Kind::McpConfig && !server_maps(v).is_empty()
        || v.is_object() && kind == Kind::ToolsList && tools_array(v).is_some()
        || kind == Kind::OauthScopes && scopes_array(v).is_some()
}

/// `kind=auto` (Part I): the first kind whose shape fits, in table order.
pub fn detect(v: &Value) -> Option<Kind> {
    [Kind::McpConfig, Kind::ToolsList, Kind::OauthScopes]
        .into_iter()
        .find(|k| fits(*k, v))
}

/// I4: the env or header name suggests a secret.
fn secret_key(k: &str) -> bool {
    let k = k.to_lowercase();
    [
        "key",
        "token",
        "secret",
        "passw",
        "credential",
        "auth",
        "bearer",
    ]
    .iter()
    .any(|w| k.contains(w))
}

/// I4: `api-key`, `token`, `secret`, `password` or `auth` (lowercased, dashes stripped by caller).
fn secret_flag_name(n: &str) -> bool {
    matches!(
        n.to_lowercase().as_str(),
        "apikey" | "api-key" | "api_key" | "token" | "secret" | "password" | "auth"
    )
}

/// `^--?(api[-_]?key|token|secret|password|auth)$`.
fn secret_flag(a: &str) -> bool {
    let rest = a.strip_prefix("--").or_else(|| a.strip_prefix('-'));
    rest.is_some_and(secret_flag_name)
}

fn placeholder(t: &str) -> bool {
    let ident = |s: &str| {
        !s.is_empty()
            && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !s.starts_with(|c: char| c.is_ascii_digit())
    };
    (t.starts_with("${") && t.ends_with('}'))
        || (t.starts_with("{{") && t.ends_with("}}"))
        || (t.len() >= 2 && t.starts_with('<') && t.ends_with('>'))
        || (t.len() > 2 && t.starts_with('%') && t.ends_with('%') && ident(&t[1..t.len() - 1]))
        || t.strip_prefix('$').is_some_and(ident)
}

/// I4: a non-empty value that is not a placeholder. `Bearer ${X}` and the like count as
/// placeholders too.
pub fn literal_secret(v: &str) -> bool {
    let t = v.trim();
    if t.is_empty() || placeholder(t) {
        return false;
    }
    match t.split_once(' ') {
        Some((scheme, rest))
            if ["bearer", "basic", "token"].contains(&scheme.to_lowercase().as_str()) =>
        {
            let r = rest.trim();
            !r.is_empty() && !placeholder(r)
        }
        _ => true,
    }
}

fn server(name: String, o: &Map<String, Value>) -> Server {
    let mut s = Server {
        name,
        ..Server::default()
    };
    s.transport = if o.contains_key("command") {
        Some("stdio")
    } else {
        match o.get("type").and_then(Value::as_str) {
            Some("http" | "streamable-http" | "streamableHttp") => Some("streamable_http"),
            Some("sse") => Some("sse"),
            _ => None,
        }
    };
    let key_name = |prefix: &str, k: &str| format!("{prefix}.{}", clean(k, 100, false));
    for (field, is_header) in [("env", false), ("headers", true)] {
        for (k, v) in o
            .get(field)
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if secret_key(k) && v.as_str().is_some_and(literal_secret) {
                s.secret_keys.insert(key_name(field, k));
                s.static_secret |= is_header;
            }
        }
    }
    let mut prev: Option<&str> = None;
    for a in o
        .get("args")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let cur = a.as_str();
        if let Some(c) = cur {
            if prev.is_some_and(secret_flag) && literal_secret(c) {
                s.secret_keys
                    .insert(key_name("args", prev.unwrap_or_default()));
            } else if let Some((n, v)) = c.split_once('=')
                && secret_flag_name(n.trim_start_matches('-'))
                && literal_secret(v)
            {
                s.secret_keys.insert(key_name("args", n));
            }
        }
        prev = cur;
    }
    s
}

fn parse_servers(v: &Value) -> Result<Vec<Server>, ScanError> {
    let maps = server_maps(v);
    if maps.iter().map(|m| m.len()).sum::<usize>() > MAX_SERVERS {
        return Err(ScanError::TooManyItems("at most 200 servers per file"));
    }
    let mut out: BTreeMap<String, Server> = BTreeMap::new();
    for (k, e) in maps.into_iter().flatten() {
        let (name, Some(o)) = (clean(k, MAX_NAME, false), e.as_object()) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let s = server(name.clone(), o);
        match out.get_mut(&name) {
            None => {
                out.insert(name, s);
            }
            Some(old) => {
                old.transport = old.transport.or(s.transport);
                old.static_secret |= s.static_secret;
                old.secret_keys.extend(s.secret_keys);
            }
        }
    }
    Ok(out.into_values().collect())
}

fn parse_tools(v: &Value) -> Result<Vec<Tool>, ScanError> {
    let arr = tools_array(v).ok_or(ScanError::UnsupportedFile)?;
    if arr.len() > MAX_TOOLS {
        return Err(ScanError::TooManyItems("at most 500 tools per file"));
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for t in arr {
        let Some(name) = t.get("name").and_then(Value::as_str) else {
            continue;
        };
        let name = clean(name, MAX_NAME, false);
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        let description = t
            .get("description")
            .and_then(Value::as_str)
            .map(|d| clean(d, MAX_DESCRIPTION, true))
            .unwrap_or_default();
        let properties: BTreeSet<String> = t
            .pointer("/inputSchema/properties")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .map(|(k, _)| clean(k, 64, false).to_lowercase())
            .collect();
        let annotations = t
            .get("annotations")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .take(20)
            .map(|(k, v)| {
                let v = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
                format!("{}: {}", clean(k, 64, false), clean(&v, 200, false))
            })
            .collect();
        out.push(Tool {
            name,
            description,
            properties: properties.into_iter().collect(),
            annotations,
        });
    }
    Ok(out)
}

fn parse_scopes(v: &Value) -> Result<Vec<String>, ScanError> {
    let arr = scopes_array(v).ok_or(ScanError::UnsupportedFile)?;
    if arr.len() > MAX_SCOPES {
        return Err(ScanError::TooManyItems("at most 1000 scopes per file"));
    }
    let set: BTreeSet<String> = arr
        .iter()
        .filter_map(Value::as_str)
        .map(|s| clean(s, 500, false))
        .filter(|s| !s.is_empty())
        .collect();
    Ok(set.into_iter().collect())
}

/// Detect (or check) the kind and parse the file.
pub fn parse(bytes: &[u8], kind: Option<Kind>) -> Result<Parsed, ScanError> {
    let v = json(bytes)?;
    let kind = match kind {
        Some(k) if fits(k, &v) => k,
        Some(_) => return Err(ScanError::UnsupportedFile),
        None => detect(&v).ok_or(ScanError::UnsupportedFile)?,
    };
    Ok(match kind {
        Kind::McpConfig => Parsed::McpConfig(parse_servers(&v)?),
        Kind::ToolsList => Parsed::ToolsList(parse_tools(&v)?),
        Kind::OauthScopes => Parsed::OauthScopes(parse_scopes(&v)?),
    })
}

fn push(out: &mut Vec<Proposal>, op: Op, notes: Vec<Note>) -> usize {
    out.push(Proposal { op, notes });
    out.len() - 1
}

fn set(asset: AssetRef, fact: Fact) -> Op {
    Op::SetAttribute { asset, fact }
}

/// Parse one file and turn it into proposals (Part I). Capabilities are proposed only with a
/// signed catalogue.
pub fn scan(
    bytes: &[u8],
    opts: &Options<'_>,
    catalogue: Option<&Catalogue>,
) -> Result<Scan, ScanError> {
    let parsed = parse(bytes, opts.kind)?;
    let signed = catalogue.filter(|c| c.signed());
    let mut notes = Vec::new();
    if signed.is_none() {
        notes.push(Note::CatalogueUnsigned);
    }
    let mut p = Vec::new();
    let kind = match parsed {
        Parsed::McpConfig(servers) => {
            let agent = match opts.target_type {
                None => false,
                Some("agent") => true,
                Some(_) => return Err(ScanError::MissingTarget("the target must be an agent")),
            };
            for s in servers {
                let i = push(
                    &mut p,
                    Op::CreateAsset {
                        asset_type: "mcp_server",
                        name: s.name,
                        description: String::new(),
                        annotations: Vec::new(),
                    },
                    Vec::new(),
                );
                let me = AssetRef::Seq(i);
                if let Some(t) = s.transport {
                    push(&mut p, set(me, Fact::Transport(t)), Vec::new());
                }
                let found: Vec<Note> = s.secret_keys.into_iter().map(Note::SecretFound).collect();
                let creds = Fact::CredentialsInConfiguration(!found.is_empty());
                push(&mut p, set(me, creds), found);
                if s.static_secret {
                    push(
                        &mut p,
                        set(me, Fact::Authentication("static_secret")),
                        Vec::new(),
                    );
                }
                if agent {
                    let link = Op::AddLink {
                        from: AssetRef::Target,
                        rel: "uses",
                        to: me,
                    };
                    push(&mut p, link, Vec::new());
                }
            }
            Kind::McpConfig
        }
        Parsed::ToolsList(tools) => {
            let srv = match (
                opts.target_type,
                opts.server_name.map(|n| clean(n, MAX_NAME, false)),
            ) {
                (Some("mcp_server"), _) => AssetRef::Target,
                (None, Some(n)) if !n.is_empty() => AssetRef::Seq(push(
                    &mut p,
                    Op::CreateAsset {
                        asset_type: "mcp_server",
                        name: n,
                        description: String::new(),
                        annotations: Vec::new(),
                    },
                    Vec::new(),
                )),
                _ => {
                    return Err(ScanError::MissingTarget(
                        "a tools/list file needs an mcp_server target or a server name",
                    ));
                }
            };
            let mut union = BTreeSet::new();
            for t in tools {
                let caps = signed.map(|c| c.tool_capabilities(&t.name, &t.properties));
                let unmapped = caps.as_ref().is_some_and(BTreeSet::is_empty);
                let j = push(
                    &mut p,
                    Op::CreateAsset {
                        asset_type: "tool",
                        name: t.name,
                        description: t.description,
                        annotations: t.annotations,
                    },
                    if unmapped {
                        vec![Note::NotMapped(None)]
                    } else {
                        Vec::new()
                    },
                );
                let link = Op::AddLink {
                    from: srv,
                    rel: "provides",
                    to: AssetRef::Seq(j),
                };
                push(&mut p, link, Vec::new());
                if let Some(c) = caps.filter(|c| !c.is_empty()) {
                    union.extend(c.iter().cloned());
                    push(
                        &mut p,
                        set(AssetRef::Seq(j), Fact::Capabilities(c)),
                        Vec::new(),
                    );
                }
            }
            if !union.is_empty() {
                push(&mut p, set(srv, Fact::Capabilities(union)), Vec::new());
            }
            Kind::ToolsList
        }
        Parsed::OauthScopes(scopes) => {
            let provider = opts
                .provider
                .filter(|pr| catalogue.is_some_and(|c| c.providers.iter().any(|x| x == pr)))
                .ok_or(ScanError::UnknownProvider)?;
            let ty = opts.target_type;
            if !matches!(ty, Some("agent" | "tool" | "mcp_server")) {
                return Err(ScanError::MissingTarget(
                    "an OAuth scope list needs an agent, tool or mcp_server target",
                ));
            }
            if let Some(c) = signed {
                let mut union = BTreeSet::new();
                for s in scopes {
                    let caps = c.scope_capabilities(provider, &s);
                    if caps.is_empty() {
                        notes.push(Note::NotMapped(Some(s)));
                    }
                    union.extend(caps);
                }
                if !union.is_empty() {
                    push(
                        &mut p,
                        set(AssetRef::Target, Fact::Capabilities(union)),
                        Vec::new(),
                    );
                }
            }
            if ty == Some("mcp_server") {
                push(
                    &mut p,
                    set(AssetRef::Target, Fact::Authentication("oauth")),
                    Vec::new(),
                );
            }
            Kind::OauthScopes
        }
    };
    if p.len() > MAX_PROPOSALS {
        return Err(ScanError::TooManyItems("at most 2000 proposals per file"));
    }
    Ok(Scan {
        kind,
        proposals: p,
        notes,
    })
}
