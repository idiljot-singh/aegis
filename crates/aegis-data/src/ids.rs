//! ATLAS identifier types. Each is constructed only by parsing, so a value is always well formed.

use std::fmt;
use std::str::FromStr;

/// A string that is not a valid ATLAS ID of the requested kind.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a valid {kind} ID: {input:?}")]
pub struct ParseIdError {
    kind: &'static str,
    input: String,
}

impl ParseIdError {
    fn new(kind: &'static str, input: &str) -> Self {
        Self {
            kind,
            input: input.chars().take(64).collect(),
        }
    }
}

pub(crate) fn all_digits(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

macro_rules! impl_id {
    ($name:ident, $kind:literal) => {
        impl $name {
            /// The ID as a string slice.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl FromStr for $name {
            type Err = ParseIdError;
            fn from_str(s: &str) -> Result<Self, ParseIdError> {
                if Self::valid(s) {
                    Ok(Self(s.to_owned()))
                } else {
                    Err(ParseIdError::new($kind, s))
                }
            }
        }
        impl TryFrom<&str> for $name {
            type Error = ParseIdError;
            fn try_from(s: &str) -> Result<Self, ParseIdError> {
                s.parse()
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

macro_rules! simple_id {
    ($(#[$m:meta])* $name:ident, $prefix:literal, $kind:literal) => {
        $(#[$m])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);
        impl $name {
            fn valid(s: &str) -> bool {
                s.strip_prefix($prefix).is_some_and(|d| all_digits(d, 4))
            }
        }
        impl_id!($name, $kind);
    };
}

simple_id!(
    /// A tactic ID such as `AML.TA0002`.
    TacticId,
    "AML.TA",
    "tactic"
);
simple_id!(
    /// A mitigation ID such as `AML.M0000`.
    MitigationId,
    "AML.M",
    "mitigation"
);
simple_id!(
    /// A case study ID such as `AML.CS0000`.
    CaseStudyId,
    "AML.CS",
    "case study"
);
simple_id!(
    /// An entity ID such as `AML.E0000`.
    EntityId,
    "AML.E",
    "entity"
);
simple_id!(
    /// A software ID such as `AML.S0000`.
    SoftwareId,
    "AML.S",
    "software"
);

/// A technique or sub-technique ID such as `AML.T0051` or `AML.T0051.001`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TechniqueId(String);

impl TechniqueId {
    fn valid(s: &str) -> bool {
        match s.strip_prefix("AML.T") {
            Some(d) => match d.split_once('.') {
                Some((a, b)) => all_digits(a, 4) && all_digits(b, 3),
                None => all_digits(d, 4),
            },
            None => false,
        }
    }

    /// True for IDs with a `.NNN` suffix.
    pub fn is_subtechnique(&self) -> bool {
        self.0.len() > 9
    }

    /// The parent technique of a sub-technique, `None` for a top-level technique.
    pub fn parent(&self) -> Option<TechniqueId> {
        if self.is_subtechnique() {
            self.0.get(..9).map(|p| TechniqueId(p.to_owned()))
        } else {
            None
        }
    }
}
impl_id!(TechniqueId, "technique");

/// The six kinds of ATLAS object that have IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AtlasKind {
    /// Tactic.
    Tactic,
    /// Technique or sub-technique.
    Technique,
    /// Mitigation.
    Mitigation,
    /// Case study.
    CaseStudy,
    /// Entity.
    Entity,
    /// Software.
    Software,
}

/// Any ATLAS ID.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AtlasId {
    /// A tactic.
    Tactic(TacticId),
    /// A technique or sub-technique.
    Technique(TechniqueId),
    /// A mitigation.
    Mitigation(MitigationId),
    /// A case study.
    CaseStudy(CaseStudyId),
    /// An entity.
    Entity(EntityId),
    /// A software item.
    Software(SoftwareId),
}

impl AtlasId {
    /// Parse any ATLAS ID. `AML.TA` is checked before `AML.T`.
    pub fn parse(s: &str) -> Result<AtlasId, ParseIdError> {
        let bad = || ParseIdError::new("ATLAS", s);
        if s.starts_with("AML.TA") {
            s.parse().map(AtlasId::Tactic).map_err(|_| bad())
        } else if s.starts_with("AML.T") {
            s.parse().map(AtlasId::Technique).map_err(|_| bad())
        } else if s.starts_with("AML.M") {
            s.parse().map(AtlasId::Mitigation).map_err(|_| bad())
        } else if s.starts_with("AML.CS") {
            s.parse().map(AtlasId::CaseStudy).map_err(|_| bad())
        } else if s.starts_with("AML.E") {
            s.parse().map(AtlasId::Entity).map_err(|_| bad())
        } else if s.starts_with("AML.S") {
            s.parse().map(AtlasId::Software).map_err(|_| bad())
        } else {
            Err(bad())
        }
    }

    /// Which kind of object this ID names.
    pub fn kind(&self) -> AtlasKind {
        match self {
            AtlasId::Tactic(_) => AtlasKind::Tactic,
            AtlasId::Technique(_) => AtlasKind::Technique,
            AtlasId::Mitigation(_) => AtlasKind::Mitigation,
            AtlasId::CaseStudy(_) => AtlasKind::CaseStudy,
            AtlasId::Entity(_) => AtlasKind::Entity,
            AtlasId::Software(_) => AtlasKind::Software,
        }
    }

    /// The ID as a string slice.
    pub fn as_str(&self) -> &str {
        match self {
            AtlasId::Tactic(i) => i.as_str(),
            AtlasId::Technique(i) => i.as_str(),
            AtlasId::Mitigation(i) => i.as_str(),
            AtlasId::CaseStudy(i) => i.as_str(),
            AtlasId::Entity(i) => i.as_str(),
            AtlasId::Software(i) => i.as_str(),
        }
    }
}

impl FromStr for AtlasId {
    type Err = ParseIdError;
    fn from_str(s: &str) -> Result<Self, ParseIdError> {
        Self::parse(s)
    }
}

impl fmt::Display for AtlasId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
