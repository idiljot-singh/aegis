//! The attribute vocabulary (ADR 0009, ADR 0016; handoff A3).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::rules::{RuleError, RuleErrorCode};
use crate::{is_snake, len_in};

pub(crate) const VOCABULARY_FILE: &str = "rules/vocabulary.yaml";

/// The nine asset types (ADR 0016).
pub(crate) const ASSET_TYPES: [&str; 9] = [
    "agent",
    "application",
    "model",
    "dataset",
    "tool",
    "mcp_server",
    "knowledge_base",
    "pipeline",
    "ml_platform",
];

/// The allowed (from, rel, to) set (A3 item 3). Changing it needs an ADR.
const LINKS: &[(&str, &str, &[&str])] = &[
    (
        "agent",
        "uses",
        &["model", "tool", "mcp_server", "knowledge_base", "agent"],
    ),
    (
        "application",
        "uses",
        &["model", "agent", "tool", "mcp_server", "knowledge_base"],
    ),
    ("mcp_server", "provides", &["tool"]),
    ("model", "trained_on", &["dataset"]),
    ("knowledge_base", "built_from", &["dataset"]),
    ("pipeline", "produces", &["model", "knowledge_base"]),
    ("pipeline", "consumes", &["dataset", "model"]),
    ("pipeline", "runs_on", &["ml_platform"]),
    ("model", "stored_in", &["ml_platform"]),
    ("dataset", "stored_in", &["ml_platform"]),
];

/// Names reserved by ADR 0009 with their type and `applies_to` (`None` = all nine types).
const RESERVED: &[(&str, &str, Option<&[&str]>)] = &[
    ("environment", "enum", None),
    ("hosting", "enum", None),
    ("internet_exposed", "bool", None),
    ("data_sensitivity", "enum", None),
    ("handles_personal_data", "bool", None),
    ("supplier", "enum", None),
    ("autonomy", "enum", Some(&["agent"])),
    (
        "reads_untrusted_input",
        "bool",
        Some(&["agent", "application"]),
    ),
    ("input_channels", "set", Some(&["agent", "application"])),
    ("output_handling", "set", Some(&["agent", "application"])),
    (
        "capabilities",
        "set",
        Some(&["agent", "tool", "mcp_server"]),
    ),
    ("effective_capabilities", "set", Some(&["agent"])),
    ("has_persistent_memory", "bool", Some(&["agent"])),
    ("credential_access", "enum", Some(&["agent"])),
    ("can_change_own_configuration", "bool", Some(&["agent"])),
    ("audience", "enum", Some(&["application"])),
    ("model_kind", "enum", Some(&["model"])),
    ("weights_source", "enum", Some(&["model"])),
    ("artifact_format", "enum", Some(&["model"])),
    ("inference_api_exposure", "enum", Some(&["model"])),
    ("returns_confidence_scores", "bool", Some(&["model"])),
    ("learns_from_production_data", "bool", Some(&["model"])),
    ("origins", "set", Some(&["dataset"])),
    ("used_for", "set", Some(&["dataset"])),
    ("provenance_verified", "bool", Some(&["dataset"])),
    ("write_access", "enum", Some(&["dataset", "knowledge_base"])),
    ("requires_human_approval", "bool", Some(&["tool"])),
    ("sandboxed", "bool", Some(&["tool"])),
    ("transport", "enum", Some(&["mcp_server"])),
    ("authentication", "enum", Some(&["mcp_server"])),
    ("tool_definitions_pinned", "bool", Some(&["mcp_server"])),
    ("content_sources", "set", Some(&["knowledge_base"])),
    (
        "retrieval_access_control",
        "bool",
        Some(&["knowledge_base"]),
    ),
];

pub(crate) const DATA_SENSITIVITY: &str = "data_sensitivity";
pub(crate) const CAPABILITIES: &str = "capabilities";
pub(crate) const EFFECTIVE_CAPABILITIES: &str = "effective_capabilities";
pub(crate) const SENSITIVITY_VALUES: [&str; 4] =
    ["public", "internal", "confidential", "restricted"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVocabulary {
    version: i64,
    asset_types: BTreeMap<String, RawText>,
    links: Vec<RawLink>,
    #[serde(default)]
    value_sets: BTreeMap<String, BTreeMap<String, RawText>>,
    attributes: BTreeMap<String, RawAttribute>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct RawText {
    label: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLink {
    from: String,
    rel: String,
    to: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAttribute {
    #[serde(rename = "type")]
    ty: String,
    values: Option<RawValues>,
    min: Option<i64>,
    max: Option<i64>,
    applies_to: Vec<String>,
    label: String,
    question: Option<String>,
    help: Option<String>,
    derived: Option<bool>,
    deprecated: Option<bool>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawValues {
    Named(String),
    Inline(BTreeMap<String, RawText>),
}

/// Attribute type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttrType {
    /// `true` / `false`.
    Bool,
    /// One value from a list.
    Enum,
    /// Several values from a list.
    Set,
    /// An integer in `min..=max`.
    Integer,
}

/// One allowed value of an enum or set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VocabularyValue {
    /// Label.
    pub label: String,
    /// Description.
    pub description: String,
}

/// One attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attribute {
    /// Type.
    #[serde(rename = "type")]
    pub ty: AttrType,
    /// Name of the value set, when `values` names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_set: Option<String>,
    /// Allowed values (enum and set).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, VocabularyValue>,
    /// Minimum (integer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    /// Maximum (integer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Asset types it applies to.
    pub applies_to: Vec<String>,
    /// Label.
    pub label: String,
    /// The question shown in the inventory form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// Longer help text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    /// Computed by the engine, never accepted from input.
    pub derived: bool,
    /// Retired: hidden in forms, not usable in active rules.
    pub deprecated: bool,
}

/// One allowed link.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct LinkType {
    /// From type.
    pub from: String,
    /// Link type.
    pub rel: String,
    /// To type.
    pub to: String,
}

/// A validated vocabulary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vocabulary {
    version: u32,
    asset_types: BTreeMap<String, VocabularyValue>,
    links: Vec<LinkType>,
    value_sets: BTreeMap<String, BTreeMap<String, VocabularyValue>>,
    attributes: BTreeMap<String, Attribute>,
}

/// The serialisable vocabulary for `GET /api/v1/vocabulary`.
pub type VocabularyDoc = Vocabulary;

/// Why an attribute value was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AttributeError {
    /// `unknown_attribute`, `not_applicable`, `derived` or `bad_value`.
    pub code: &'static str,
    /// Plain message.
    pub message: String,
}

fn attr_err(code: &'static str, message: String) -> AttributeError {
    AttributeError { code, message }
}

impl Vocabulary {
    /// The vocabulary version.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Look up an attribute.
    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.get(name)
    }

    /// All attributes, by name.
    pub fn attributes(&self) -> &BTreeMap<String, Attribute> {
        &self.attributes
    }

    /// Asset types with label and description.
    pub fn asset_types(&self) -> &BTreeMap<String, VocabularyValue> {
        &self.asset_types
    }

    /// True for one of the nine asset types.
    pub fn has_type(&self, t: &str) -> bool {
        self.asset_types.contains_key(t)
    }

    /// The allowed links.
    pub fn link_allowed(&self, from_type: &str, rel: &str, to_type: &str) -> bool {
        self.links
            .iter()
            .any(|l| l.from == from_type && l.rel == rel && l.to == to_type)
    }

    /// The serialisable form for the API.
    pub fn to_api(&self) -> VocabularyDoc {
        self.clone()
    }

    /// Check a value for `name` on an asset of `asset_type` and return it normalised (sets sorted).
    pub fn validate_attribute(
        &self,
        asset_type: &str,
        name: &str,
        value: &Value,
    ) -> Result<Value, AttributeError> {
        let Some(a) = self.attributes.get(name) else {
            return Err(attr_err(
                "unknown_attribute",
                format!("unknown attribute '{}'", clip(name)),
            ));
        };
        if !a.applies_to.iter().any(|t| t == asset_type) {
            return Err(attr_err(
                "not_applicable",
                format!(
                    "attribute '{name}' does not apply to type '{}'",
                    clip(asset_type)
                ),
            ));
        }
        if a.derived {
            return Err(attr_err(
                "derived",
                format!("attribute '{name}' is computed by AEGIS and cannot be set"),
            ));
        }
        let bad = |m: &str| Err(attr_err("bad_value", format!("attribute '{name}': {m}")));
        match a.ty {
            AttrType::Bool if value.is_boolean() => Ok(value.clone()),
            AttrType::Bool => bad("expected true or false"),
            AttrType::Enum => match value.as_str() {
                Some(s) if a.values.contains_key(s) => Ok(value.clone()),
                Some(s) => bad(&format!("'{}' is not an allowed value", clip(s))),
                None => bad("expected one value as text"),
            },
            AttrType::Integer => match value.as_i64() {
                Some(n) if a.min.is_none_or(|m| n >= m) && a.max.is_none_or(|m| n <= m) => {
                    Ok(value.clone())
                }
                Some(n) => bad(&format!("{n} is outside the allowed range")),
                None => bad("expected an integer"),
            },
            AttrType::Set => {
                let Some(items) = value.as_array() else {
                    return bad("expected a list of values");
                };
                if items.len() > 64 {
                    return bad("more than 64 values");
                }
                let mut seen = BTreeSet::new();
                for v in items {
                    match v.as_str() {
                        Some(s) if !a.values.contains_key(s) => {
                            return bad(&format!("'{}' is not an allowed value", clip(s)));
                        }
                        Some(s) => {
                            if !seen.insert(s.to_owned()) {
                                return bad(&format!("'{s}' is listed twice"));
                            }
                        }
                        None => return bad("expected a list of text values"),
                    }
                }
                Ok(Value::Array(seen.into_iter().map(Value::String).collect()))
            }
        }
    }
}

/// Untrusted text in messages is cut short and stripped of control characters.
pub(crate) fn clip(s: &str) -> String {
    s.chars()
        .take(80)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// Parse and validate `rules/vocabulary.yaml` (A3), collecting all errors.
pub(crate) fn parse_vocabulary(bytes: &[u8]) -> Result<Vocabulary, Vec<RuleError>> {
    let mut errors = Vec::new();
    let mut err = |path: String, message: String| {
        errors.push(RuleError::new(
            VOCABULARY_FILE,
            None,
            path,
            RuleErrorCode::Vocabulary,
            message,
        ));
    };
    if bytes.len() > 1024 * 1024 {
        return Err(vec![RuleError::new(
            VOCABULARY_FILE,
            None,
            String::new(),
            RuleErrorCode::TooLarge,
            "file is larger than 1 MiB".into(),
        )]);
    }
    let raw: RawVocabulary = match crate::from_yaml(bytes, 16) {
        Ok(r) => r,
        Err((code, m)) => {
            return Err(vec![RuleError::new(
                VOCABULARY_FILE,
                None,
                String::new(),
                code,
                m,
            )]);
        }
    };

    // 1. version
    let version = u32::try_from(raw.version).unwrap_or(0);
    if version < 1 {
        err(
            "version".into(),
            "version must be an integer of at least 1".into(),
        );
    }
    // 2. asset types
    let found: BTreeSet<&str> = raw.asset_types.keys().map(String::as_str).collect();
    let want: BTreeSet<&str> = ASSET_TYPES.into_iter().collect();
    if found != want {
        err(
            "asset_types".into(),
            format!("asset types must be exactly {}", ASSET_TYPES.join(", ")),
        );
    }
    let mut asset_types = BTreeMap::new();
    for (k, t) in &raw.asset_types {
        check_text(&mut err, &format!("asset_types.{k}"), t);
        asset_types.insert(k.clone(), text(t));
    }
    // 3. links
    let mut links = BTreeSet::new();
    for (i, l) in raw.links.iter().enumerate() {
        for to in &l.to {
            if !links.insert(LinkType {
                from: l.from.clone(),
                rel: l.rel.clone(),
                to: to.clone(),
            }) {
                err(
                    format!("links[{i}]"),
                    format!("duplicate link {} {} {}", l.from, l.rel, clip(to)),
                );
            }
        }
    }
    let expected: BTreeSet<LinkType> = LINKS
        .iter()
        .flat_map(|(f, r, tos)| {
            tos.iter().map(|t| LinkType {
                from: (*f).to_owned(),
                rel: (*r).to_owned(),
                to: (*t).to_owned(),
            })
        })
        .collect();
    if links != expected {
        err(
            "links".into(),
            "the link set differs from the one fixed by ADR 0009 and ADR 0016".into(),
        );
    }
    // 4. value sets
    let mut value_sets = BTreeMap::new();
    for (name, values) in &raw.value_sets {
        let path = format!("value_sets.{name}");
        if !is_snake(name) {
            err(path.clone(), "name must be snake_case".into());
        }
        value_sets.insert(name.clone(), check_values(&mut err, &path, values));
    }
    // 5. attributes
    let mut attributes = BTreeMap::new();
    for (name, a) in &raw.attributes {
        let path = format!("attributes.{name}");
        if !is_snake(name) {
            err(path.clone(), "name must be snake_case".into());
        }
        let ty = match a.ty.as_str() {
            "bool" => AttrType::Bool,
            "enum" => AttrType::Enum,
            "set" => AttrType::Set,
            "integer" => AttrType::Integer,
            other => {
                err(
                    format!("{path}.type"),
                    format!("unknown type '{}'", clip(other)),
                );
                continue;
            }
        };
        let (mut value_set, mut values) = (None, BTreeMap::new());
        match (ty, &a.values) {
            (AttrType::Enum | AttrType::Set, Some(RawValues::Named(n))) => {
                match value_sets.get(n) {
                    Some(v) => values = v.clone(),
                    None => err(
                        format!("{path}.values"),
                        format!("unknown value set '{}'", clip(n)),
                    ),
                }
                value_set = Some(n.clone());
            }
            (AttrType::Enum | AttrType::Set, Some(RawValues::Inline(m))) => {
                values = check_values(&mut err, &format!("{path}.values"), m);
            }
            (AttrType::Enum | AttrType::Set, None) => {
                err(format!("{path}.values"), "enum and set need values".into());
            }
            (_, Some(_)) => err(
                format!("{path}.values"),
                "only enum and set have values".into(),
            ),
            _ => {}
        }
        match ty {
            AttrType::Integer => match (a.min, a.max) {
                (Some(lo), Some(hi)) if lo <= hi => {}
                _ => err(
                    path.clone(),
                    "integer needs min and max with min <= max".into(),
                ),
            },
            _ if a.min.is_some() || a.max.is_some() => {
                err(path.clone(), "only integer has min and max".into());
            }
            _ => {}
        }
        if a.applies_to.is_empty() {
            err(format!("{path}.applies_to"), "applies_to is empty".into());
        }
        let mut seen = BTreeSet::new();
        for t in &a.applies_to {
            if !ASSET_TYPES.contains(&t.as_str()) {
                err(
                    format!("{path}.applies_to"),
                    format!("unknown asset type '{}'", clip(t)),
                );
            }
            if !seen.insert(t) {
                err(
                    format!("{path}.applies_to"),
                    format!("'{}' listed twice", clip(t)),
                );
            }
        }
        if !len_in(&a.label, 1, 80) {
            err(
                format!("{path}.label"),
                "label must be 1 to 80 characters".into(),
            );
        }
        let derived = a.derived.unwrap_or(false);
        match &a.question {
            Some(q) if !len_in(q, 1, 300) => err(
                format!("{path}.question"),
                "question must be 1 to 300 characters".into(),
            ),
            None if !derived => err(
                format!("{path}.question"),
                "question is required unless the attribute is derived".into(),
            ),
            _ => {}
        }
        if a.help.as_ref().is_some_and(|h| h.chars().count() > 1000) {
            err(
                format!("{path}.help"),
                "help must be at most 1,000 characters".into(),
            );
        }
        attributes.insert(
            name.clone(),
            Attribute {
                ty,
                value_set,
                values,
                min: a.min,
                max: a.max,
                applies_to: a.applies_to.clone(),
                label: a.label.clone(),
                question: a.question.clone(),
                help: a.help.clone(),
                derived,
                deprecated: a.deprecated.unwrap_or(false),
            },
        );
    }
    // 6. the derived attribute and `capabilities`
    let derived: Vec<&String> = attributes
        .iter()
        .filter(|(_, a)| a.derived)
        .map(|(n, _)| n)
        .collect();
    let eff_ok = attributes.get(EFFECTIVE_CAPABILITIES).is_some_and(|a| {
        a.ty == AttrType::Set
            && a.value_set.as_deref() == Some("capability")
            && a.applies_to == ["agent"]
    });
    if derived.len() != 1
        || derived.first().map(|s| s.as_str()) != Some(EFFECTIVE_CAPABILITIES)
        || !eff_ok
    {
        err(
            "attributes".into(),
            "exactly one derived attribute is allowed: effective_capabilities, set of capability, applies to agent".into(),
        );
    }
    let caps_ok = attributes.get(CAPABILITIES).is_some_and(|a| {
        a.ty == AttrType::Set
            && a.value_set.as_deref() == Some("capability")
            && ["agent", "tool", "mcp_server"]
                .iter()
                .all(|t| a.applies_to.iter().any(|x| x == t))
    });
    if !caps_ok {
        err(
            format!("attributes.{CAPABILITIES}"),
            "capabilities must be a set of capability applying to agent, tool and mcp_server"
                .into(),
        );
    }
    // 7. reserved names
    for (name, ty, applies) in RESERVED {
        let want: BTreeSet<&str> = applies.unwrap_or(&ASSET_TYPES).iter().copied().collect();
        let ok = attributes.get(*name).is_some_and(|a| {
            let found: BTreeSet<&str> = a.applies_to.iter().map(String::as_str).collect();
            type_name(a.ty) == *ty && found == want
        });
        if !ok {
            err(
                format!("attributes.{name}"),
                format!(
                    "reserved attribute '{name}' must exist as {ty} with the applies_to of ADR 0009"
                ),
            );
        }
    }
    let ds_ok = attributes.get(DATA_SENSITIVITY).is_some_and(|a| {
        a.ty == AttrType::Enum
            && a.values.keys().map(String::as_str).collect::<BTreeSet<_>>()
                == SENSITIVITY_VALUES.into_iter().collect()
    });
    if !ds_ok {
        err(
            format!("attributes.{DATA_SENSITIVITY}"),
            "data_sensitivity must be an enum with exactly public, internal, confidential, restricted".into(),
        );
    }

    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Vocabulary {
        version,
        asset_types,
        links: links.into_iter().collect(),
        value_sets,
        attributes,
    })
}

fn type_name(t: AttrType) -> &'static str {
    match t {
        AttrType::Bool => "bool",
        AttrType::Enum => "enum",
        AttrType::Set => "set",
        AttrType::Integer => "integer",
    }
}

fn text(t: &RawText) -> VocabularyValue {
    VocabularyValue {
        label: t.label.clone(),
        description: t.description.clone(),
    }
}

fn check_text(err: &mut impl FnMut(String, String), path: &str, t: &RawText) {
    if !len_in(&t.label, 1, 80) {
        err(
            format!("{path}.label"),
            "label must be 1 to 80 characters".into(),
        );
    }
    if !len_in(&t.description, 1, 500) {
        err(
            format!("{path}.description"),
            "description must be 1 to 500 characters".into(),
        );
    }
}

fn check_values(
    err: &mut impl FnMut(String, String),
    path: &str,
    values: &BTreeMap<String, RawText>,
) -> BTreeMap<String, VocabularyValue> {
    if values.len() > 64 {
        err(path.to_owned(), "more than 64 values".into());
    }
    if values.is_empty() {
        err(path.to_owned(), "no values".into());
    }
    let mut out = BTreeMap::new();
    for (k, v) in values {
        if !is_snake(k) {
            err(
                format!("{path}.{}", clip(k)),
                "value must be snake_case".into(),
            );
        }
        check_text(err, &format!("{path}.{}", clip(k)), v);
        out.insert(k.clone(), text(v));
    }
    out
}
