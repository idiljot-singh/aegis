//! The curated map of ATLAS IDs that changed between releases (ADR 0007).

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use crate::error::{AtlasError, Issue, clip};
use crate::ids::{AtlasId, all_digits};
use crate::model::Atlas;
use crate::raw;

/// One changed ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdChange {
    /// The former ID, absent from the current release.
    pub from: AtlasId,
    /// Successors: one is a replacement, several a split, none a removal.
    pub to: Vec<AtlasId>,
    /// First release in which `from` is absent, `YYYY.MM` with an optional `.N`.
    pub release: String,
    /// Where the successor is stated, for example the upstream changelog sentence.
    pub source: String,
    /// Free-text curator note.
    pub note: String,
}

/// A validated ID-change map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdChanges {
    entries: Vec<IdChange>,
    index: BTreeMap<AtlasId, usize>,
}

/// What an ID from outside means against a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// The ID exists in the release.
    Current(AtlasId),
    /// The ID was replaced (one ID) or split (several). Chains are followed; `by` is sorted
    /// without duplicates and `since_release` is the release of the last step (the latest one
    /// when a split ends in several steps).
    Replaced {
        /// The ID that was asked about.
        original: AtlasId,
        /// The current IDs that replace it.
        by: Vec<AtlasId>,
        /// Release of the last step of the chain.
        since_release: String,
    },
    /// The ID was removed with no successor.
    Removed {
        /// The ID that was asked about.
        original: AtlasId,
        /// Release in which it was removed.
        since_release: String,
    },
    /// Well formed, but neither current nor in the map.
    Unknown(AtlasId),
    /// Not an ATLAS ID at all.
    Malformed,
}

impl IdChanges {
    /// All entries, in file order.
    pub fn entries(&self) -> &[IdChange] {
        &self.entries
    }

    /// Classify any string that claims to be an ATLAS ID against `atlas` (normally `pinned()`).
    pub fn resolve(&self, id: &str, atlas: &Atlas) -> Resolution {
        let Ok(original) = AtlasId::parse(id) else {
            return Resolution::Malformed;
        };
        if atlas.contains(&original) {
            return Resolution::Current(original);
        }
        if !self.index.contains_key(&original) {
            return Resolution::Unknown(original);
        }
        let mut finals = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut stack = vec![&original];
        let (mut since_final, mut since_removed) = (String::new(), String::new());
        while let Some(cur) = stack.pop() {
            if !visited.insert(cur) {
                continue;
            }
            let Some(change) = self.index.get(cur).and_then(|i| self.entries.get(*i)) else {
                continue;
            };
            if change.to.is_empty() && release_key(&change.release) > release_key(&since_removed) {
                since_removed.clone_from(&change.release);
            }
            for t in &change.to {
                if atlas.contains(t) {
                    finals.insert(t.clone());
                    if release_key(&change.release) > release_key(&since_final) {
                        since_final.clone_from(&change.release);
                    }
                } else {
                    stack.push(t);
                }
            }
        }
        if finals.is_empty() {
            Resolution::Removed {
                original,
                since_release: since_removed,
            }
        } else {
            Resolution::Replaced {
                original,
                by: finals.into_iter().collect(),
                since_release: since_final,
            }
        }
    }
}

/// Release name as numbers (year, month, point), so `2026.10.10` sorts after `2026.10.2`.
/// Names are validated on load; anything unparsable (the empty start value) sorts first.
fn release_key(s: &str) -> [u32; 3] {
    let mut key = [0; 3];
    for (k, part) in key.iter_mut().zip(s.split('.')) {
        *k = part.parse().unwrap_or(0);
    }
    key
}

fn is_month(m: &str) -> bool {
    all_digits(m, 2) && matches!(m.parse::<u8>(), Ok(1..=12))
}

fn valid_release(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    match parts.as_slice() {
        [y, m] => all_digits(y, 4) && is_month(m),
        [y, m, n] => {
            all_digits(y, 4)
                && is_month(m)
                && !n.is_empty()
                && n.len() <= 3
                && n.bytes().all(|b| b.is_ascii_digit())
        }
        _ => false,
    }
}

pub(crate) fn build(raw: raw::IdChanges, atlas: &Atlas) -> Result<IdChanges, AtlasError> {
    let mut issues: Vec<Issue> = Vec::new();
    let mut add = |object: Option<&str>, path: String, message: String| {
        issues.push(Issue {
            object: object.map(str::to_owned),
            path,
            message,
        });
    };
    if raw.format != 1 {
        add(
            None,
            "format".into(),
            format!("format must be 1, found {}", raw.format),
        );
    }

    // pass 1: the `from` IDs
    let mut froms: BTreeMap<AtlasId, usize> = BTreeMap::new();
    let mut parsed: Vec<Option<AtlasId>> = Vec::new();
    for (i, c) in raw.changes.iter().enumerate() {
        let path = format!("changes[{i}].from");
        let Ok(from) = AtlasId::from_str(&c.from) else {
            add(
                None,
                path,
                format!("not a valid ATLAS ID: {}", clip(&c.from)),
            );
            parsed.push(None);
            continue;
        };
        if atlas.contains(&from) {
            add(
                Some(&c.from),
                path,
                "ID exists in the current release, so it did not change".into(),
            );
        } else if froms.insert(from.clone(), i).is_some() {
            add(Some(&c.from), path, "repeated from".into());
        }
        parsed.push(Some(from));
    }

    // pass 2: the rest of each entry
    for (i, (c, from)) in raw.changes.iter().zip(&parsed).enumerate() {
        let Some(from) = from else { continue };
        let obj = Some(c.from.as_str());
        if !valid_release(&c.release) {
            let msg = format!("not YYYY.MM or YYYY.MM.N: {}", clip(&c.release));
            add(obj, format!("changes[{i}].release"), msg);
        }
        if c.source.trim().is_empty() {
            add(
                obj,
                format!("changes[{i}].source"),
                "source is empty".into(),
            );
        }
        for (j, t) in c.to.iter().enumerate() {
            let path = format!("changes[{i}].to[{j}]");
            match AtlasId::from_str(t) {
                Err(_) => add(obj, path, format!("not a valid ATLAS ID: {}", clip(t))),
                Ok(to) if to.kind() != from.kind() => {
                    add(obj, path, "ID kind differs from `from`".into());
                }
                Ok(to) if !atlas.contains(&to) && !froms.contains_key(&to) => {
                    let msg = format!(
                        "{to} is neither in the current release nor a `from` of another entry"
                    );
                    add(obj, path, msg);
                }
                Ok(_) => {}
            }
        }
    }

    // cycles: repeatedly drop entries whose successors are all settled; what remains loops
    let succ: BTreeMap<&AtlasId, Vec<AtlasId>> = froms
        .iter()
        .map(|(f, i)| {
            let to = raw.changes.get(*i).map_or_else(Vec::new, |c| {
                c.to.iter()
                    .filter_map(|t| AtlasId::from_str(t).ok())
                    .collect()
            });
            (f, to)
        })
        .collect();
    let mut remaining: BTreeSet<&AtlasId> = froms.keys().collect();
    loop {
        let done: Vec<&AtlasId> = remaining
            .iter()
            .copied()
            .filter(|f| {
                succ.get(f)
                    .is_none_or(|to| to.iter().all(|t| !remaining.contains(t)))
            })
            .collect();
        if done.is_empty() {
            break;
        }
        for d in done {
            remaining.remove(d);
        }
    }
    for f in remaining {
        let i = froms.get(f).copied().unwrap_or_default();
        add(
            Some(f.as_str()),
            format!("changes[{i}].to"),
            "following `to` links loops".into(),
        );
    }

    if !issues.is_empty() {
        return Err(AtlasError::Invalid { issues });
    }
    let entries: Vec<IdChange> = raw
        .changes
        .into_iter()
        .zip(parsed)
        .filter_map(|(c, from)| {
            let from = from?;
            let to =
                c.to.iter()
                    .filter_map(|t| AtlasId::from_str(t).ok())
                    .collect();
            Some(IdChange {
                from,
                to,
                release: c.release,
                source: c.source,
                note: c.note,
            })
        })
        .collect();
    let index = entries
        .iter()
        .enumerate()
        .map(|(i, c)| (c.from.clone(), i))
        .collect();
    Ok(IdChanges { entries, index })
}
