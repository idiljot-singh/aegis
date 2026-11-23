//! A minimal PDF writer (handoff P3): A4 portrait, 20 mm margins, the built-in Helvetica and
//! Helvetica-Bold fonts with WinAnsiEncoding, wrapped table cells with the header repeated after a
//! page break, and a footer with "page n of m". No images, links, JavaScript, forms or
//! attachments, and no compression (the text stays searchable in tests).
//!
//! Hand-written instead of `printpdf`: printpdf 0.12 pulls a layout and font-loading stack
//! (azul-layout, rust-fontconfig) for what is about 200 lines with the built-in fonts.

use super::{Block, Report};

const W: f32 = 595.28;
const H: f32 = 841.89;
const M: f32 = 56.69; // 20 mm
const BODY: f32 = 9.0;
const LEAD: f32 = 11.0;
const HEAD: f32 = 12.0;
const PAD: f32 = 2.0;

/// Helvetica advance widths (1/1000 em) for ASCII 32 to 126 (Adobe AFM).
const HELV: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// Windows-1252 byte for a character, `None` outside it.
fn cp1252(c: char) -> Option<u8> {
    let u = c as u32;
    if (0x20..0x7F).contains(&u) || (0xA0..=0xFF).contains(&u) {
        return u8::try_from(u).ok();
    }
    const HIGH: [(char, u8); 27] = [
        ('€', 0x80),
        ('‚', 0x82),
        ('ƒ', 0x83),
        ('„', 0x84),
        ('…', 0x85),
        ('†', 0x86),
        ('‡', 0x87),
        ('ˆ', 0x88),
        ('‰', 0x89),
        ('Š', 0x8A),
        ('‹', 0x8B),
        ('Œ', 0x8C),
        ('Ž', 0x8E),
        ('‘', 0x91),
        ('’', 0x92),
        ('“', 0x93),
        ('”', 0x94),
        ('•', 0x95),
        ('–', 0x96),
        ('—', 0x97),
        ('˜', 0x98),
        ('™', 0x99),
        ('š', 0x9A),
        ('›', 0x9B),
        ('œ', 0x9C),
        ('ž', 0x9E),
        ('Ÿ', 0x9F),
    ];
    HIGH.iter().find(|(h, _)| *h == c).map(|(_, b)| *b)
}

/// Text to Windows-1252 bytes; `?` for anything else (sets `lossy`). Line breaks become spaces.
fn encode(s: &str, lossy: &mut bool) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            '\n' | '\r' | '\t' => b' ',
            c => cp1252(c).unwrap_or_else(|| {
                *lossy = true;
                b'?'
            }),
        })
        .collect()
}

/// Width in points. Bytes outside ASCII count as a full em and bold as 10 % wider, so wrapping
/// errs on the safe side.
fn width(b: &[u8], size: f32, bold: bool) -> f32 {
    let em: u32 = b
        .iter()
        .map(|&c| {
            if (32..127).contains(&c) {
                u32::from(HELV[usize::from(c - 32)])
            } else {
                1000
            }
        })
        .sum();
    let w = em as f32 * size / 1000.0;
    if bold { w * 1.1 } else { w }
}

/// Greedy word wrap; words wider than the line are cut.
fn wrap(b: &[u8], max: f32, size: f32, bold: bool) -> Vec<Vec<u8>> {
    let mut lines = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    for word in b.split(|c| *c == b' ').filter(|w| !w.is_empty()) {
        let mut cand = cur.clone();
        if !cand.is_empty() {
            cand.push(b' ');
        }
        cand.extend_from_slice(word);
        if width(&cand, size, bold) <= max {
            cur = cand;
            continue;
        }
        if !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
        }
        for &ch in word {
            cur.push(ch);
            if width(&cur, size, bold) > max && cur.len() > 1 {
                let last = cur.pop().unwrap_or(b'?');
                lines.push(std::mem::take(&mut cur));
                cur.push(last);
            }
        }
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
}

fn pdf_str(b: &[u8]) -> String {
    let mut s = String::from("(");
    for &c in b {
        match c {
            b'(' | b')' | b'\\' => {
                s.push('\\');
                s.push(char::from(c));
            }
            32..=126 => s.push(char::from(c)),
            _ => s.push_str(&format!("\\{c:03o}")),
        }
    }
    s.push(')');
    s
}

struct Pages {
    pages: Vec<String>,
    y: f32,
}

impl Pages {
    fn new_page(&mut self) {
        self.pages.push(String::new());
        self.y = H - M;
    }
    fn room(&mut self, h: f32) {
        if self.y - h < M + LEAD * 2.0 {
            self.new_page();
        }
    }
    fn text(&mut self, x: f32, b: &[u8], size: f32, bold: bool) {
        let font = if bold { "F2" } else { "F1" };
        let y = self.y - size;
        if let Some(p) = self.pages.last_mut() {
            p.push_str(&format!(
                "BT /{font} {size} Tf {x:.2} {y:.2} Td {} Tj ET\n",
                pdf_str(b)
            ));
        }
    }
    fn rule(&mut self, x0: f32, x1: f32) {
        let y = self.y + 1.0;
        if let Some(p) = self.pages.last_mut() {
            p.push_str(&format!("0.5 w {x0:.2} {y:.2} m {x1:.2} {y:.2} l S\n"));
        }
    }
}

fn row(p: &mut Pages, cells: &[Vec<Vec<u8>>], col_w: f32, bold: bool) {
    let n = cells.iter().map(Vec::len).max().unwrap_or(1);
    for line in 0..n {
        p.room(LEAD); // a row taller than a page continues on the next one
        for (i, c) in cells.iter().enumerate() {
            if let Some(l) = c.get(line) {
                p.text(M + i as f32 * col_w + PAD, l, BODY, bold);
            }
        }
        p.y -= LEAD;
    }
    p.rule(M, W - M);
}

/// Render a report.
pub fn render(r: &Report) -> Vec<u8> {
    let mut lossy = false;
    let mut p = Pages {
        pages: Vec::new(),
        y: 0.0,
    };
    p.new_page();
    let text_w = W - 2.0 * M;
    for block in &r.blocks {
        match block {
            Block::Heading(h) => {
                p.room(HEAD + LEAD * 3.0);
                p.y -= LEAD / 2.0;
                for l in wrap(&encode(h, &mut lossy), text_w, HEAD, true) {
                    p.text(M, &l, HEAD, true);
                    p.y -= HEAD + 3.0;
                }
            }
            Block::Para(t) => {
                for l in wrap(&encode(t, &mut lossy), text_w, BODY, false) {
                    p.room(LEAD);
                    p.text(M, &l, BODY, false);
                    p.y -= LEAD;
                }
                p.y -= LEAD / 3.0;
            }
            Block::Table(t) => {
                let cols = t.header.len().max(1);
                let col_w = text_w / cols as f32;
                let cell_w = col_w - 2.0 * PAD;
                let header: Vec<Vec<Vec<u8>>> = t
                    .header
                    .iter()
                    .map(|h| wrap(&encode(h, &mut lossy), cell_w, BODY, true))
                    .collect();
                let header_h = header.iter().map(Vec::len).max().unwrap_or(1) as f32 * LEAD;
                p.room(header_h + LEAD);
                row(&mut p, &header, col_w, true);
                for r in &t.rows {
                    let cells: Vec<Vec<Vec<u8>>> = r
                        .iter()
                        .map(|c| wrap(&encode(c, &mut lossy), cell_w, BODY, false))
                        .collect();
                    let h = cells.iter().map(Vec::len).max().unwrap_or(1) as f32 * LEAD;
                    if p.y - h < M + LEAD * 2.0 {
                        p.new_page();
                        row(&mut p, &header, col_w, true);
                    }
                    row(&mut p, &cells, col_w, false);
                }
                p.y -= LEAD / 2.0;
            }
        }
    }
    let total = p.pages.len();
    let mut note = String::new();
    if lossy {
        note = " Some characters could not be printed; the CSV export has the exact text.".into();
    }
    let mut ignore = false;
    for (i, page) in p.pages.iter_mut().enumerate() {
        let f = format!(
            "{} - generated {} - page {} of {}.{note}",
            r.kind,
            r.generated_at,
            i + 1,
            total
        );
        let b = encode(&f, &mut ignore);
        page.push_str(&format!(
            "BT /F1 7 Tf {M:.2} {:.2} Td {} Tj ET\n",
            M - 20.0,
            pdf_str(&b)
        ));
    }
    write(&p.pages)
}

fn write(pages: &[String]) -> Vec<u8> {
    let mut objs: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        String::new(), // pages, filled below
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
    ];
    let mut kids = Vec::new();
    for c in pages {
        let page_no = objs.len() + 1;
        kids.push(format!("{page_no} 0 R"));
        objs.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W} {H}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            page_no + 1
        ));
        objs.push(format!("<< /Length {} >>\nstream\n{c}endstream", c.len()));
    }
    objs[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        pages.len()
    );
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::super::{Block, Report, Table};
    use super::*;

    fn has(pdf: &[u8], s: &str) -> bool {
        let needle = pdf_str(s.as_bytes());
        pdf.windows(needle.len()).any(|w| w == needle.as_bytes())
    }

    #[test]
    fn renders_pages_tables_and_lossy_note() {
        let rows: Vec<Vec<String>> = (0..200)
            .map(|i| vec![format!("asset {i}"), "Ελληνικά".into(), "x ".repeat(60)])
            .collect();
        let r = Report {
            kind: "Organisation report".into(),
            generated_at: "2026-11-19 10:00 UTC".into(),
            blocks: vec![
                Block::Heading("1. Cover and versions".into()),
                Block::Para("Mapped by signed rules, not by AI. (café)".into()),
                Block::Table(Table {
                    header: vec!["Name".into(), "Greek".into(), "Long".into()],
                    rows,
                }),
            ],
        };
        let pdf = render(&r);
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        assert!(has(&pdf, "1. Cover and versions"));
        assert!(has(&pdf, "????????"));
        assert!(has(&pdf, "asset 199"));
        let s = String::from_utf8_lossy(&pdf);
        assert!(s.contains("the CSV export has the exact text"));
        let pages = s.matches("/Type /Page ").count();
        assert!(pages > 3);
        assert!(s.contains(&format!("page {pages} of {pages}")));
        // Header repeated on every page with table rows.
        assert!(s.matches(&pdf_str(b"Greek")).count() >= pages - 1);
        for bad in [
            "/JavaScript",
            "/URI",
            "/AcroForm",
            "/EmbeddedFile",
            "/Image",
        ] {
            assert!(!s.contains(bad), "{bad}");
        }
    }

    #[test]
    fn tall_row_stays_on_the_page() {
        let r = Report {
            kind: "k".into(),
            generated_at: "t".into(),
            blocks: vec![Block::Table(Table {
                header: vec!["A".into(), "B".into(), "C".into(), "D".into()],
                rows: vec![vec![
                    "word ".repeat(2000),
                    "x".into(),
                    "y".into(),
                    "z".into(),
                ]],
            })],
        };
        let s = String::from_utf8_lossy(&render(&r)).into_owned();
        assert!(s.matches("/Type /Page ").count() > 1);
        for l in s
            .lines()
            .filter(|l| l.starts_with(&format!("BT /F1 {BODY} Tf")))
        {
            let y: f32 = l.split(' ').nth(5).unwrap().parse().unwrap();
            assert!(y >= M, "{l}");
        }
    }

    #[test]
    fn wrapping_and_encoding() {
        let mut lossy = false;
        assert_eq!(encode("é€ (a)", &mut lossy), b"\xE9\x80 (a)");
        assert!(!lossy);
        encode("中", &mut lossy);
        assert!(lossy);
        let lines = wrap(&b"word ".repeat(100), 100.0, BODY, false);
        assert!(lines.len() > 5);
        assert!(lines.iter().all(|l| width(l, BODY, false) <= 100.0));
        let long = wrap(&[b'W'; 300], 50.0, BODY, true);
        assert!(long.iter().all(|l| width(l, BODY, true) <= 50.0));
        assert_eq!(pdf_str(b"a(b)\\\xE9"), "(a\\(b\\)\\\\\\351)");
    }
}
