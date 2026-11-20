//! Reports and exports (handoff Part P, ADR 0029). A report is a list of blocks rendered to PDF;
//! CSV exports are single tables. Builders that read the database live in `routes::reports`.

pub mod build;
pub mod pdf;

use serde_json::{Value, json};

/// A rendered document: headings, paragraphs and tables.
#[derive(Debug, Clone)]
pub struct Report {
    /// "Organisation report" or "Asset report"; printed in the footer.
    pub kind: String,
    /// UTC time, printed in the footer.
    pub generated_at: String,
    /// Content in order.
    pub blocks: Vec<Block>,
}

/// One block.
#[derive(Debug, Clone)]
pub enum Block {
    /// Section heading.
    Heading(String),
    /// Wrapped paragraph.
    Para(String),
    /// Table with a repeated header row.
    Table(Table),
}

/// A table.
#[derive(Debug, Clone, Default)]
pub struct Table {
    /// Column titles.
    pub header: Vec<String>,
    /// Rows, each as long as `header`.
    pub rows: Vec<Vec<String>>,
}

/// One CSV cell (ADR 0029): formula prefixes neutralised with `'`, quoted when needed.
pub fn csv_cell(s: &str) -> String {
    let mut v = String::with_capacity(s.len() + 2);
    if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        v.push('\'');
    }
    v.push_str(s);
    if v.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

/// RFC 4180 CSV, UTF-8 with a byte-order mark, `\r\n` line ends.
pub fn csv(header: &[&str], rows: &[Vec<String>]) -> Vec<u8> {
    let mut out = String::from("\u{FEFF}");
    let line = |cells: &mut dyn Iterator<Item = String>| cells.collect::<Vec<_>>().join(",");
    out.push_str(&line(&mut header.iter().map(|h| csv_cell(h))));
    out.push_str("\r\n");
    for r in rows {
        out.push_str(&line(&mut r.iter().map(|c| csv_cell(c))));
        out.push_str("\r\n");
    }
    out.into_bytes()
}

/// ATLAS Navigator layer format as published in `mitre-atlas/atlas-navigator-data`
/// (`dist/default-navigator-layers`): layer format 4.3, Navigator 4.6.4, domain `atlas-atlas`.
pub const NAVIGATOR_LAYER_VERSION: &str = "4.3";
/// Navigator version of the published layers.
pub const NAVIGATOR_VERSION: &str = "4.6.4";
/// Domain identifier of the published layers.
pub const NAVIGATOR_DOMAIN: &str = "atlas-atlas";

/// One technique entry: ID, score, comment.
pub type LayerEntry = (String, i64, String);

/// Navigator layer (P4). `metadata` pairs are recorded as `{ name, value }`.
pub fn navigator_layer(name: &str, entries: &[LayerEntry], metadata: &[(&str, String)]) -> Value {
    let max = entries.iter().map(|e| e.1).max().unwrap_or(0).max(1);
    json!({
        "name": name,
        "versions": { "layer": NAVIGATOR_LAYER_VERSION, "navigator": NAVIGATOR_VERSION },
        "domain": NAVIGATOR_DOMAIN,
        "description": "Exported by AEGIS. Mapped by signed rules, not by AI. Not a guarantee of security.",
        "metadata": metadata.iter().map(|(n, v)| json!({ "name": n, "value": v })).collect::<Vec<_>>(),
        "gradient": { "colors": ["#FFFFFF", "#F44336"], "minValue": 0, "maxValue": max },
        "techniques": entries.iter().map(|(id, score, comment)| json!({
            "techniqueID": id, "score": score, "comment": comment, "enabled": true,
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_injection_and_quoting() {
        assert_eq!(csv_cell("=cmd|' /C calc'!A0"), "'=cmd|' /C calc'!A0");
        assert_eq!(csv_cell("@SUM(1)"), "'@SUM(1)");
        assert_eq!(csv_cell("+1"), "'+1");
        assert_eq!(csv_cell("-1"), "'-1");
        assert_eq!(csv_cell("\tx"), "'\tx");
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("=a,\"b\""), "\"'=a,\"\"b\"\"\"");
        assert_eq!(csv_cell("Ελληνικά"), "Ελληνικά");
        let out = csv(&["a", "b"], &[vec!["1".into(), "x\ny".into()]]);
        assert_eq!(out, "\u{FEFF}a,b\r\n1,\"x\ny\"\r\n".as_bytes());
    }

    #[test]
    fn layer_shape() {
        let l = navigator_layer(
            "x",
            &[("AML.T0051".into(), 36, "R-0019; residual 36".into())],
            &[("atlas_release", "2026.10".into())],
        );
        assert_eq!(l["domain"], "atlas-atlas");
        assert_eq!(l["techniques"][0]["techniqueID"], "AML.T0051");
        assert_eq!(l["techniques"][0]["enabled"], true);
        assert_eq!(l["gradient"]["maxValue"], 36);
    }
}
