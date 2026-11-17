//! Rule files, condition grammar and validation (ADR 0008, ADR 0019; handoff A4).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use aegis_data::{Atlas, AtlasId, IdChanges, Resolution, TechniqueId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::len_in;
use crate::vocabulary::{AttrType, Vocabulary, clip};

const MAX_FILE: usize = 1024 * 1024;

/// What kind of problem a validation error is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum RuleErrorCode {
    Yaml,
    TooLarge,
    UnknownField,
    MissingFile,
    Header,
    RuleId,
    DuplicateId,
    Title,
    Rationale,
    AppliesTo,
    Condition,
    TooDeep,
    TooManyNodes,
    UnknownAttribute,
    DeprecatedAttribute,
    NotApplicable,
    BadOperator,
    BadValue,
    BadLink,
    NestedLinked,
    Technique,
    Reference,
    DuplicateRule,
    Coverage,
    DerivedInLinked,
    Severity,
    Vocabulary,
    Signoff,
}

impl fmt::Display for RuleErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        f.write_str(&s)
    }
}

/// One validation problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleError {
    /// Repository path of the file.
    pub file: String,
    /// Rule ID, when the problem is inside a rule.
    pub rule: Option<String>,
    /// Path inside the rule or file, like `when.all[2].not.attr`.
    pub path: String,
    /// Code.
    pub code: RuleErrorCode,
    /// Plain message.
    pub message: String,
}

impl RuleError {
    pub(crate) fn new(
        file: &str,
        rule: Option<&str>,
        path: String,
        code: RuleErrorCode,
        message: String,
    ) -> RuleError {
        RuleError {
            file: file.to_owned(),
            rule: rule.map(str::to_owned),
            path,
            code,
            message,
        }
    }
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}: {}",
            self.file,
            self.rule.as_deref().unwrap_or(""),
            self.path,
            self.code,
            self.message
        )
    }
}

/// Every problem found in a bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
pub struct RuleErrors {
    /// The problems, in the order found.
    pub errors: Vec<RuleError>,
}

impl fmt::Display for RuleErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for e in &self.errors {
            writeln!(f, "{e}")?;
        }
        Ok(())
    }
}

/// Rule severity, ordered from lowest to highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    fn parse(s: &str) -> Option<Severity> {
        Some(match s {
            "info" => Severity::Info,
            "low" => Severity::Low,
            "medium" => Severity::Medium,
            "high" => Severity::High,
            "critical" => Severity::Critical,
            _ => return None,
        })
    }

    /// Weight `S` (ADR 0017).
    pub fn weight(self) -> u32 {
        match self {
            Severity::Info => 1,
            Severity::Low => 2,
            Severity::Medium => 3,
            Severity::High => 4,
            Severity::Critical => 5,
        }
    }

    /// Lowercase name.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
            Severity::Critical => "critical",
        }
    }
}

/// Rule status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum RuleStatus {
    #[default]
    Active,
    Retired,
}

/// A rule reference: an ATLAS ID, or an `https` URL with a title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleReference {
    /// ATLAS ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atlas: Option<String>,
    /// URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Title of the URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// An operator with its value from the rule.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub enum Operator {
    Is(Value),
    In(Vec<String>),
    Contains(String),
    ContainsAny(Vec<String>),
    ContainsAll(Vec<String>),
    AtLeast(i64),
    AtMost(i64),
    Known(bool),
}

impl Operator {
    /// The operator name as written in rules.
    pub fn name(&self) -> &'static str {
        match self {
            Operator::Is(_) => "is",
            Operator::In(_) => "in",
            Operator::Contains(_) => "contains",
            Operator::ContainsAny(_) => "contains_any",
            Operator::ContainsAll(_) => "contains_all",
            Operator::AtLeast(_) => "at_least",
            Operator::AtMost(_) => "at_most",
            Operator::Known(_) => "known",
        }
    }

    /// The value given in the rule.
    pub fn expected(&self) -> Value {
        let list = |v: &Vec<String>| Value::from(v.clone());
        match self {
            Operator::Is(v) => v.clone(),
            Operator::In(v) | Operator::ContainsAny(v) | Operator::ContainsAll(v) => list(v),
            Operator::Contains(v) => Value::from(v.clone()),
            Operator::AtLeast(n) | Operator::AtMost(n) => Value::from(*n),
            Operator::Known(b) => Value::from(*b),
        }
    }
}

/// A validated condition.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub enum Condition {
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
    Attr {
        attr: String,
        op: Operator,
    },
    Linked {
        rel: String,
        asset_type: String,
        filter: Option<Box<Condition>>,
    },
}

/// An active, validated rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// `R-0000`.
    pub id: String,
    /// Title.
    pub title: String,
    /// Asset types it is evaluated for.
    pub applies_to: Vec<String>,
    /// Condition.
    pub when: Condition,
    /// ATLAS techniques, in file order.
    pub techniques: Vec<String>,
    /// Severity.
    pub severity: Severity,
    /// Customer-facing reason, trimmed.
    pub rationale: String,
    /// References.
    pub references: Vec<RuleReference>,
    /// Curator notes.
    pub notes: Option<String>,
    /// The mapping file it came from.
    pub file: String,
}

/// A rule set that passed every check. Only this can be evaluated.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedRuleSet {
    pub(crate) id: String,
    pub(crate) version: String,
    pub(crate) title: String,
    pub(crate) atlas_release: String,
    pub(crate) rules: Vec<Rule>,
    pub(crate) retired: Vec<(String, String)>,
    pub(crate) not_decidable: BTreeMap<String, String>,
}

impl ValidatedRuleSet {
    /// Rule set ID.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Version.
    pub fn version(&self) -> &str {
        &self.version
    }
    /// Title.
    pub fn title(&self) -> &str {
        &self.title
    }
    /// ATLAS release.
    pub fn atlas_release(&self) -> &str {
        &self.atlas_release
    }
    /// Active rules, sorted by rule ID.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }
    /// Retired rules as (ID, title).
    pub fn retired(&self) -> &[(String, String)] {
        &self.retired
    }
    /// Techniques listed as not decidable, with reasons.
    pub fn not_decidable(&self) -> &BTreeMap<String, String> {
        &self.not_decidable
    }
    /// A copy without one rule (used by the monotonicity property test).
    pub fn without_rule(&self, rule_id: &str) -> ValidatedRuleSet {
        let mut s = self.clone();
        s.rules.retain(|r| r.id != rule_id);
        s
    }
}

// ---------- raw file shapes ----------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHeader {
    schema: i64,
    id: String,
    version: String,
    atlas_release: String,
    vocabulary: i64,
    title: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCoverage {
    atlas_release: String,
    not_decidable: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    id: String,
    title: String,
    #[serde(default)]
    status: RuleStatus,
    applies_to: Option<Vec<String>>,
    when: Option<RawCond>,
    techniques: Option<Vec<String>>,
    severity: Option<String>,
    rationale: Option<String>,
    references: Option<Vec<RuleReference>>,
    notes: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCond {
    all: Option<Vec<RawCond>>,
    any: Option<Vec<RawCond>>,
    not: Option<Box<RawCond>>,
    attr: Option<String>,
    linked: Option<RawLinked>,
    is: Option<Value>,
    #[serde(rename = "in")]
    in_: Option<Value>,
    contains: Option<Value>,
    contains_any: Option<Value>,
    contains_all: Option<Value>,
    at_least: Option<Value>,
    at_most: Option<Value>,
    known: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLinked {
    rel: String,
    #[serde(rename = "type")]
    asset_type: String,
    #[serde(rename = "where")]
    filter: Option<Box<RawCond>>,
}

// ---------- validation ----------

struct Ctx<'a> {
    file: &'a str,
    rule: &'a str,
    vocab: &'a Vocabulary,
    errors: &'a mut Vec<RuleError>,
    nodes: usize,
    too_deep: bool,
}

impl Ctx<'_> {
    fn err(&mut self, path: &str, code: RuleErrorCode, message: String) {
        self.errors.push(RuleError::new(
            self.file,
            Some(self.rule),
            path.to_owned(),
            code,
            message,
        ));
    }

    fn cond(
        &mut self,
        c: &RawCond,
        types: &[String],
        path: &str,
        depth: usize,
        in_linked: bool,
    ) -> Option<Condition> {
        self.nodes += 1;
        if depth > 8 && !self.too_deep {
            self.too_deep = true;
            self.err(
                path,
                RuleErrorCode::TooDeep,
                "conditions nest deeper than 8".into(),
            );
        }
        let ops = [
            ("is", &c.is),
            ("in", &c.in_),
            ("contains", &c.contains),
            ("contains_any", &c.contains_any),
            ("contains_all", &c.contains_all),
            ("at_least", &c.at_least),
            ("at_most", &c.at_most),
            ("known", &c.known),
        ];
        let shapes = [
            c.all.is_some(),
            c.any.is_some(),
            c.not.is_some(),
            c.attr.is_some(),
            c.linked.is_some(),
        ];
        let n_ops = ops.iter().filter(|(_, v)| v.is_some()).count();
        if shapes.iter().filter(|s| **s).count() != 1 || (c.attr.is_none() && n_ops > 0) {
            self.err(
                path,
                RuleErrorCode::Condition,
                "a condition must have exactly one of all, any, not, attr, linked".into(),
            );
            return None;
        }
        if let Some(items) = c.all.as_ref().or(c.any.as_ref()) {
            let key = if c.all.is_some() { "all" } else { "any" };
            if !(1..=64).contains(&items.len()) {
                self.err(
                    path,
                    RuleErrorCode::Condition,
                    format!("{key} must have 1 to 64 items"),
                );
            }
            let mut out = Vec::new();
            for (i, x) in items.iter().enumerate() {
                out.push(self.cond(
                    x,
                    types,
                    &format!("{path}.{key}[{i}]"),
                    depth + 1,
                    in_linked,
                ));
            }
            let out: Option<Vec<Condition>> = out.into_iter().collect();
            return out.map(|v| {
                if key == "all" {
                    Condition::All(v)
                } else {
                    Condition::Any(v)
                }
            });
        }
        if let Some(x) = &c.not {
            return self
                .cond(x, types, &format!("{path}.not"), depth + 1, in_linked)
                .map(|x| Condition::Not(Box::new(x)));
        }
        if let Some(l) = &c.linked {
            let lpath = format!("{path}.linked");
            if in_linked {
                self.err(
                    &lpath,
                    RuleErrorCode::NestedLinked,
                    "linked cannot appear inside linked.where".into(),
                );
            }
            let mut ok = true;
            for t in types {
                if !self.vocab.link_allowed(t, &l.rel, &l.asset_type) {
                    ok = false;
                    self.err(
                        &lpath,
                        RuleErrorCode::BadLink,
                        format!(
                            "the vocabulary does not allow {} {} {}",
                            clip(t),
                            clip(&l.rel),
                            clip(&l.asset_type)
                        ),
                    );
                }
            }
            let filter = match &l.filter {
                Some(w) => Some(self.cond(
                    w,
                    std::slice::from_ref(&l.asset_type),
                    &format!("{lpath}.where"),
                    depth + 1,
                    true,
                )?),
                None => None,
            };
            if !ok || in_linked {
                return None;
            }
            return Some(Condition::Linked {
                rel: l.rel.clone(),
                asset_type: l.asset_type.clone(),
                filter: filter.map(Box::new),
            });
        }
        // attribute test
        let name = c.attr.as_deref().unwrap_or_default();
        let apath = format!("{path}.attr");
        let Some(a) = self.vocab.attribute(name) else {
            self.err(
                &apath,
                RuleErrorCode::UnknownAttribute,
                format!("unknown attribute '{}'", clip(name)),
            );
            return None;
        };
        let mut ok = true;
        if a.deprecated {
            ok = false;
            self.err(
                &apath,
                RuleErrorCode::DeprecatedAttribute,
                format!("attribute '{name}' is deprecated"),
            );
        }
        if in_linked && a.derived {
            ok = false;
            self.err(
                &apath,
                RuleErrorCode::DerivedInLinked,
                format!("derived attribute '{name}' cannot be tested on a linked asset"),
            );
        }
        for t in types {
            if !a.applies_to.iter().any(|x| x == t) {
                ok = false;
                self.err(
                    &apath,
                    RuleErrorCode::NotApplicable,
                    format!("attribute '{name}' does not apply to type '{}'", clip(t)),
                );
            }
        }
        if n_ops != 1 {
            self.err(
                path,
                RuleErrorCode::Condition,
                "an attribute test needs exactly one operator".into(),
            );
            return None;
        }
        let Some((op_name, Some(v))) = ops.iter().find(|(_, v)| v.is_some()) else {
            return None;
        };
        let opath = format!("{path}.{op_name}");
        let allowed = match a.ty {
            AttrType::Bool => &["is"][..],
            AttrType::Enum => &["is", "in"][..],
            AttrType::Integer => &["is", "at_least", "at_most"][..],
            AttrType::Set => &["contains", "contains_any", "contains_all"][..],
        };
        if *op_name != "known" && !allowed.contains(op_name) {
            self.err(
                &opath,
                RuleErrorCode::BadOperator,
                format!("operator '{op_name}' is not allowed for attribute '{name}'"),
            );
            return None;
        }
        let bad = |ctx: &mut Self, m: String| {
            ctx.err(&opath, RuleErrorCode::BadValue, m);
            None
        };
        let in_values = |s: &str| a.values.contains_key(s);
        let in_range = |n: i64| a.min.is_none_or(|m| n >= m) && a.max.is_none_or(|m| n <= m);
        let op = match (*op_name, a.ty) {
            ("known", _) => match v.as_bool() {
                Some(b) => Operator::Known(b),
                None => return bad(self, "known takes true or false".into()),
            },
            ("is", AttrType::Bool) => match v.as_bool() {
                Some(_) => Operator::Is(v.clone()),
                None => return bad(self, "expected true or false".into()),
            },
            ("is", AttrType::Enum) | ("contains", _) => match v.as_str() {
                Some(s) if in_values(s) => {
                    if *op_name == "is" {
                        Operator::Is(v.clone())
                    } else {
                        Operator::Contains(s.to_owned())
                    }
                }
                _ => {
                    return bad(
                        self,
                        format!("'{}' is not an allowed value", clip(&v.to_string())),
                    );
                }
            },
            ("is" | "at_least" | "at_most", AttrType::Integer) => match v.as_i64() {
                Some(n) if in_range(n) => match *op_name {
                    "is" => Operator::Is(v.clone()),
                    "at_least" => Operator::AtLeast(n),
                    _ => Operator::AtMost(n),
                },
                _ => return bad(self, "expected an integer within min and max".into()),
            },
            (list_op, _) => {
                let Some(items) = v.as_array() else {
                    return bad(self, "expected a list of values".into());
                };
                let mut seen = BTreeSet::new();
                let mut list = Vec::new();
                for x in items {
                    match x.as_str() {
                        Some(s) if in_values(s) && seen.insert(s) => list.push(s.to_owned()),
                        _ => {
                            return bad(
                                self,
                                format!(
                                    "'{}' is not allowed or listed twice",
                                    clip(&x.to_string())
                                ),
                            );
                        }
                    }
                }
                if list.is_empty() {
                    return bad(self, "the list is empty".into());
                }
                match list_op {
                    "in" => Operator::In(list),
                    "contains_any" => Operator::ContainsAny(list),
                    _ => Operator::ContainsAll(list),
                }
            }
        };
        ok.then(|| Condition::Attr {
            attr: name.to_owned(),
            op,
        })
    }
}

fn is_semver(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.bytes().all(|b| b.is_ascii_digit())
                && (p.len() == 1 || !p.starts_with('0'))
        })
}

fn is_ruleset_id(s: &str) -> bool {
    (3..=40).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn is_rule_id(s: &str) -> bool {
    s.len() == 6 && s.starts_with("R-") && s.bytes().skip(2).all(|b| b.is_ascii_digit())
}

/// Wording for an ID that is not current (A4 checks 8 and 9).
fn not_current(id: &str, atlas: &Atlas, idc: &IdChanges, what: &str) -> String {
    let release = atlas.release();
    match idc.resolve(id, atlas) {
        Resolution::Replaced { original, by, .. } => {
            let by: Vec<&str> = by.iter().map(AtlasId::as_str).collect();
            format!(
                "{original} was replaced by {} in ATLAS {release}",
                by.join(", ")
            )
        }
        Resolution::Removed { original, .. } => {
            format!("{original} was removed in ATLAS {release} with no successor")
        }
        _ => format!("{} is not an ATLAS {what}", clip(id)),
    }
}

fn parse_file<T: serde::de::DeserializeOwned>(
    file: &str,
    bytes: &[u8],
    depth: usize,
    errors: &mut Vec<RuleError>,
) -> Option<T> {
    if bytes.len() > MAX_FILE {
        errors.push(RuleError::new(
            file,
            None,
            String::new(),
            RuleErrorCode::TooLarge,
            "file is larger than 1 MiB".into(),
        ));
        return None;
    }
    match crate::from_yaml(bytes, depth) {
        Ok(v) => Some(v),
        Err((code, m)) => {
            errors.push(RuleError::new(file, None, String::new(), code, m));
            None
        }
    }
}

/// Validate header, mapping files and coverage against a valid vocabulary (A4).
pub(crate) fn validate_rules(
    header: (&str, &[u8]),
    coverage: (&str, &[u8]),
    mapping: &[(&str, &[u8])],
    vocab: &Vocabulary,
    atlas: &Atlas,
    idc: &IdChanges,
) -> Result<ValidatedRuleSet, Vec<RuleError>> {
    let mut errors = Vec::new();
    // 2. header
    let hdr: Option<RawHeader> = parse_file(header.0, header.1, 4, &mut errors);
    if let Some(h) = &hdr {
        let mut herr = |path: &str, m: String| {
            errors.push(RuleError::new(
                header.0,
                None,
                path.to_owned(),
                RuleErrorCode::Header,
                m,
            ));
        };
        if h.schema != 1 {
            herr("schema", "schema must be 1".into());
        }
        if !is_ruleset_id(&h.id) {
            herr("id", "id must match ^[a-z0-9-]{3,40}$".into());
        }
        if !is_semver(&h.version) {
            herr("version", "version must be MAJOR.MINOR.PATCH".into());
        }
        if h.atlas_release != atlas.release() {
            herr(
                "atlas_release",
                format!("atlas_release must be {}", atlas.release()),
            );
        }
        if h.vocabulary != i64::from(vocab.version()) {
            herr(
                "vocabulary",
                format!("vocabulary must be {}", vocab.version()),
            );
        }
        if !len_in(&h.title, 1, 120) {
            herr("title", "title must be 1 to 120 characters".into());
        }
    }

    // 3 to 10: rules
    let mut ids: BTreeSet<String> = BTreeSet::new();
    let mut rules = Vec::new();
    let mut retired = Vec::new();
    for (file, bytes) in mapping {
        let Some(raw) = parse_file::<Vec<RawRule>>(file, bytes, 32, &mut errors) else {
            continue;
        };
        for r in raw {
            let rid = r.id.as_str();
            let mut e = |path: &str, code, m: String| {
                errors.push(RuleError::new(file, Some(rid), path.to_owned(), code, m));
            };
            if !is_rule_id(rid) {
                e(
                    "id",
                    RuleErrorCode::RuleId,
                    "rule ID must match ^R-[0-9]{4}$".into(),
                );
            }
            if !ids.insert(r.id.clone()) {
                e(
                    "id",
                    RuleErrorCode::DuplicateId,
                    format!("rule ID {} is used twice", clip(rid)),
                );
            }
            if !len_in(&r.title, 1, 120) || r.title.contains(['\n', '\r']) {
                e(
                    "title",
                    RuleErrorCode::Title,
                    "title must be one line of 1 to 120 characters".into(),
                );
            }
            if r.status == RuleStatus::Retired {
                retired.push((r.id.clone(), r.title.clone()));
                continue;
            }
            if let Some(rule) = check_rule(file, r, vocab, atlas, idc, &mut errors) {
                rules.push(rule);
            }
        }
    }
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    retired.sort();

    // 10. duplicate rules
    let mut seen: BTreeMap<(BTreeSet<&str>, String, BTreeSet<&str>), &str> = BTreeMap::new();
    for r in &rules {
        let key = (
            r.applies_to.iter().map(String::as_str).collect(),
            format!("{:?}", r.when),
            r.techniques.iter().map(String::as_str).collect(),
        );
        if let Some(other) = seen.insert(key, &r.id) {
            errors.push(RuleError::new(
                &r.file,
                Some(&r.id),
                String::new(),
                RuleErrorCode::DuplicateRule,
                format!("same applies_to, when and techniques as {other}"),
            ));
        }
    }

    // 11. coverage
    let mut not_decidable = BTreeMap::new();
    if let Some(cov) = parse_file::<RawCoverage>(coverage.0, coverage.1, 4, &mut errors) {
        let mut cerr = |path: &str, m: String| {
            errors.push(RuleError::new(
                coverage.0,
                None,
                path.to_owned(),
                RuleErrorCode::Coverage,
                m,
            ));
        };
        if cov.atlas_release != atlas.release() {
            cerr(
                "atlas_release",
                format!("atlas_release must be {}", atlas.release()),
            );
        }
        let used: BTreeSet<&str> = rules
            .iter()
            .flat_map(|r| r.techniques.iter().map(String::as_str))
            .collect();
        for (id, why) in &cov.not_decidable {
            let path = format!("not_decidable.{}", clip(id));
            let current = TechniqueId::from_str(id)
                .ok()
                .is_some_and(|t| atlas.technique(&t).is_some());
            if !current {
                cerr(&path, not_current(id, atlas, idc, "technique"));
            } else if why.trim().chars().count() < 20 {
                cerr(&path, "reason must be at least 20 characters".into());
            }
        }
        for t in atlas.techniques() {
            let id = t.id.as_str();
            match (used.contains(id), cov.not_decidable.contains_key(id)) {
                (true, true) => cerr(
                    &format!("not_decidable.{id}"),
                    format!("{id} is used by a rule and also listed as not decidable"),
                ),
                (false, false) => cerr(
                    &format!("not_decidable.{id}"),
                    format!("{id} is neither used by a rule nor listed as not decidable"),
                ),
                _ => {}
            }
        }
        not_decidable = cov.not_decidable;
    }

    if !errors.is_empty() {
        return Err(errors);
    }
    let Some(h) = hdr else {
        return Err(errors);
    };
    Ok(ValidatedRuleSet {
        id: h.id,
        version: h.version,
        title: h.title,
        atlas_release: h.atlas_release,
        rules,
        retired,
        not_decidable,
    })
}

fn check_rule(
    file: &str,
    r: RawRule,
    vocab: &Vocabulary,
    atlas: &Atlas,
    idc: &IdChanges,
    errors: &mut Vec<RuleError>,
) -> Option<Rule> {
    let start = errors.len();
    let rid = r.id.clone();
    let e = |errors: &mut Vec<RuleError>, path: &str, code, m: String| {
        errors.push(RuleError::new(file, Some(&rid), path.to_owned(), code, m));
    };
    let rationale = r.rationale.as_deref().unwrap_or_default().trim().to_owned();
    if !len_in(&rationale, 20, 1200) {
        e(
            errors,
            "rationale",
            RuleErrorCode::Rationale,
            "rationale must be 20 to 1,200 characters".into(),
        );
    }
    let severity = r.severity.as_deref().and_then(Severity::parse);
    if severity.is_none() {
        e(
            errors,
            "severity",
            RuleErrorCode::Severity,
            "severity must be info, low, medium, high or critical".into(),
        );
    }
    // 4. applies_to
    let applies_to = r.applies_to.unwrap_or_default();
    if applies_to.is_empty() {
        e(
            errors,
            "applies_to",
            RuleErrorCode::AppliesTo,
            "applies_to is empty".into(),
        );
    }
    let mut seen = BTreeSet::new();
    for (i, t) in applies_to.iter().enumerate() {
        if !vocab.has_type(t) {
            e(
                errors,
                &format!("applies_to[{i}]"),
                RuleErrorCode::AppliesTo,
                format!("unknown asset type '{}'", clip(t)),
            );
        } else if !seen.insert(t) {
            e(
                errors,
                &format!("applies_to[{i}]"),
                RuleErrorCode::AppliesTo,
                format!("'{t}' listed twice"),
            );
        }
    }
    // 5 to 7, 12: condition
    let when = match &r.when {
        Some(w) => {
            let mut ctx = Ctx {
                file,
                rule: &rid,
                vocab,
                errors,
                nodes: 0,
                too_deep: false,
            };
            let c = ctx.cond(w, &applies_to, "when", 1, false);
            if ctx.nodes > 64 {
                ctx.err(
                    "when",
                    RuleErrorCode::TooManyNodes,
                    "more than 64 condition nodes".into(),
                );
            }
            c
        }
        None => {
            e(
                errors,
                "when",
                RuleErrorCode::Condition,
                "when is missing".into(),
            );
            None
        }
    };
    // 8. techniques
    let techniques = r.techniques.unwrap_or_default();
    if techniques.is_empty() {
        e(
            errors,
            "techniques",
            RuleErrorCode::Technique,
            "techniques is empty".into(),
        );
    }
    let mut seen = BTreeSet::new();
    for (i, t) in techniques.iter().enumerate() {
        let path = format!("techniques[{i}]");
        let current = TechniqueId::from_str(t)
            .ok()
            .is_some_and(|id| atlas.technique(&id).is_some());
        if !current {
            e(
                errors,
                &path,
                RuleErrorCode::Technique,
                not_current(t, atlas, idc, "technique"),
            );
        } else if !seen.insert(t) {
            e(
                errors,
                &path,
                RuleErrorCode::Technique,
                format!("{t} listed twice"),
            );
        }
    }
    // 9. references
    let references = r.references.unwrap_or_default();
    if references.is_empty() {
        e(
            errors,
            "references",
            RuleErrorCode::Reference,
            "at least one reference is required".into(),
        );
    }
    for (i, x) in references.iter().enumerate() {
        let path = format!("references[{i}]");
        match (&x.atlas, &x.url, &x.title) {
            (Some(id), None, None) => {
                if !AtlasId::parse(id).is_ok_and(|a| atlas.contains(&a)) {
                    e(
                        errors,
                        &path,
                        RuleErrorCode::Reference,
                        not_current(id, atlas, idc, "ID"),
                    );
                }
            }
            (None, Some(url), Some(title)) => {
                if !url.starts_with("https://") || url.chars().count() > 2048 {
                    e(
                        errors,
                        &path,
                        RuleErrorCode::Reference,
                        "url must start with https:// and be at most 2,048 characters".into(),
                    );
                }
                if !len_in(title, 1, 200) {
                    e(
                        errors,
                        &path,
                        RuleErrorCode::Reference,
                        "title must be 1 to 200 characters".into(),
                    );
                }
            }
            _ => e(
                errors,
                &path,
                RuleErrorCode::Reference,
                "a reference is either atlas, or url with title".into(),
            ),
        }
    }
    if errors.len() != start {
        return None;
    }
    Some(Rule {
        id: rid,
        title: r.title,
        applies_to,
        when: when?,
        techniques,
        severity: severity?,
        rationale,
        references,
        notes: r.notes,
        file: file.to_owned(),
    })
}
