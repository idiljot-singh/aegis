//! Error types.

use std::fmt;

/// One validation problem found in ATLAS data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// The ATLAS ID of the object the problem belongs to, when there is one.
    pub object: Option<String>,
    /// Where in the file the problem is, for example `relationships.AML.T0000.achieves[0].target`.
    pub path: String,
    /// What is wrong. Values taken from the data are clipped and escaped.
    pub message: String,
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.object {
            Some(o) => write!(f, "{o}: {}: {}", self.path, self.message),
            None => write!(f, "{}: {}", self.path, self.message),
        }
    }
}

/// Everything that can go wrong while loading ATLAS data.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AtlasError {
    /// The SHA-256 of the input differs from the expected value.
    #[error("ATLAS file checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch {
        /// Expected lowercase hex SHA-256.
        expected: String,
        /// Actual lowercase hex SHA-256.
        actual: String,
    },
    /// The data format version is not 6.1.x.
    #[error("unsupported ATLAS format version {found:?} (only 6.1.x is accepted)")]
    UnsupportedFormat {
        /// The `format-version` found in the data, clipped.
        found: String,
    },
    /// The YAML is malformed or does not match the strict schema.
    #[error("YAML error: {message}")]
    Yaml {
        /// Parser message, with line and column when known.
        message: String,
    },
    /// The data parsed but breaks one or more validation rules.
    #[error("invalid ATLAS data: {} issue(s), first: {}", issues.len(), issues.first().map(ToString::to_string).unwrap_or_default())]
    Invalid {
        /// Every problem found, not only the first.
        issues: Vec<Issue>,
    },
}

/// Clip untrusted text to 64 characters and escape control characters (ADR 0011, rule 8).
pub(crate) fn clip(s: &str) -> String {
    let short: String = s.chars().take(64).collect();
    format!("{short:?}")
}
