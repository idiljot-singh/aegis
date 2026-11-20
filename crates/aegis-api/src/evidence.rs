//! Evidence files (handoff Part E, ADR 0024): key list, AES-256-GCM, upload parsing and the type
//! check, download headers. Nothing here writes to disk, decompresses or parses file structure.

use std::collections::BTreeMap;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit};
use axum::body::Body;
use axum::extract::{FromRequest, Multipart, Request};
use axum::http::{StatusCode, header};
use base64::Engine as _;
use secrecy::{ExposeSecret, SecretString};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};

/// Largest accepted file.
pub const MAX_FILE: usize = 10 * 1024 * 1024;
/// Largest accepted upload body (file plus multipart framing and title).
pub const MAX_UPLOAD_BODY: usize = MAX_FILE + 64 * 1024;

/// `AEGIS_EVIDENCE_KEYS`, parsed. The first key encrypts new files; all decrypt.
pub struct Keys {
    current: String,
    ciphers: BTreeMap<String, Aes256Gcm>,
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Keys")
            .field("current", &self.current)
            .finish_non_exhaustive()
    }
}

/// An encrypted file as stored in `evidence_blobs`.
#[derive(Debug, Clone)]
pub struct Sealed {
    /// Key ID.
    pub key_id: String,
    /// 12-byte nonce.
    pub nonce: [u8; 12],
    /// Ciphertext with the 16-byte tag.
    pub ciphertext: Vec<u8>,
}

fn aad(tenant: Uuid, evidence: Uuid) -> [u8; 32] {
    let mut a = [0u8; 32];
    a[..16].copy_from_slice(tenant.as_bytes());
    a[16..].copy_from_slice(evidence.as_bytes());
    a
}

impl Keys {
    /// Parse `<key_id>:<base64 of 32 bytes>[,...]`. The error never contains key material.
    pub fn parse(raw: &SecretString) -> Result<Self, String> {
        const BAD: &str = "AEGIS_EVIDENCE_KEYS is missing or malformed";
        let mut ciphers = BTreeMap::new();
        let mut current = None;
        for part in raw.expose_secret().split(',') {
            let (id, b64) = part.trim().split_once(':').ok_or(BAD)?;
            let id_ok = (1..=32).contains(&id.len())
                && id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            let key = base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .map_err(|_| BAD)?;
            if !id_ok || key.len() != 32 || ciphers.contains_key(id) {
                return Err(BAD.into());
            }
            let c = Aes256Gcm::new_from_slice(&key).map_err(|_| BAD)?;
            current.get_or_insert_with(|| id.to_owned());
            ciphers.insert(id.to_owned(), c);
        }
        Ok(Self {
            current: current.ok_or(BAD)?,
            ciphers,
        })
    }

    /// Encrypt with the current key and a fresh random nonce.
    pub fn seal(&self, tenant: Uuid, evidence: Uuid, plain: &[u8]) -> ApiResult<Sealed> {
        use rand::TryRng as _;
        let mut nonce = [0u8; 12];
        rand::rngs::SysRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| ApiError::internal(&"operating system random generator failed"))?;
        let c = self
            .ciphers
            .get(&self.current)
            .ok_or_else(|| ApiError::internal(&"current evidence key missing"))?;
        let ciphertext = c
            .encrypt(
                &nonce.into(),
                Payload {
                    msg: plain,
                    aad: &aad(tenant, evidence),
                },
            )
            .map_err(|_| ApiError::internal(&"evidence encryption failed"))?;
        Ok(Sealed {
            key_id: self.current.clone(),
            nonce,
            ciphertext,
        })
    }

    /// Decrypt; `None` on an unknown key, a wrong row or tenant, or tampering.
    pub fn open(&self, tenant: Uuid, evidence: Uuid, s: &Sealed) -> Option<Vec<u8>> {
        self.ciphers
            .get(&s.key_id)?
            .decrypt(
                &s.nonce.into(),
                Payload {
                    msg: &s.ciphertext,
                    aad: &aad(tenant, evidence),
                },
            )
            .ok()
    }
}

/// Right-to-left and other bidirectional formatting marks.
fn bidi(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// E2 step 3: final path segment, no control or bidi characters, trimmed, 1 to 255 characters.
pub fn clean_file_name(raw: &str) -> Option<String> {
    let last = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let s: String = last
        .chars()
        .filter(|c| !c.is_control() && !bidi(*c))
        .collect();
    let s = s.trim();
    (1..=255).contains(&s.chars().count()).then(|| s.to_owned())
}

/// E2 step 4: the stored content type, from the lowercased extension and the first bytes.
pub fn content_type(name: &str, bytes: &[u8]) -> Option<&'static str> {
    let (_, ext) = name.rsplit_once('.')?;
    let text = || std::str::from_utf8(bytes).is_ok() && !bytes.contains(&0);
    let (ct, ok) = match ext.to_ascii_lowercase().as_str() {
        "pdf" => ("application/pdf", bytes.starts_with(b"%PDF-")),
        "png" => (
            "image/png",
            bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
        ),
        "jpg" | "jpeg" => ("image/jpeg", bytes.starts_with(&[0xFF, 0xD8, 0xFF])),
        "txt" => ("text/plain", text()),
        "csv" => ("text/csv", text()),
        "json" => ("application/json", text()),
        "md" => ("text/markdown", text()),
        _ => return None,
    };
    ok.then_some(ct)
}

/// E4: `attachment; filename="<ASCII fallback>"; filename*=UTF-8''<percent-encoded>`.
pub fn content_disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if (' '..='~').contains(&c) && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut enc = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&b) {
            enc.push(char::from(b));
        } else {
            enc.push_str(&format!("%{b:02X}"));
        }
    }
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{enc}")
}

/// A parsed upload (E2 steps 1 to 4).
#[derive(Debug)]
pub struct Upload {
    /// 1 to 200 characters.
    pub title: String,
    /// Cleaned file name.
    pub file_name: String,
    /// Stored content type.
    pub content_type: &'static str,
    /// The file.
    pub bytes: Vec<u8>,
}

fn invalid(field: &str, msg: &str) -> ApiError {
    ApiError::field(field, "invalid", msg)
}

/// E2 steps 1 to 4. The body is capped before any parsing; the part's own `Content-Type` is
/// ignored.
pub async fn parse_upload(req: Request) -> ApiResult<Upload> {
    let multipart = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("multipart/form-data"));
    if !multipart {
        return Err(ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
        ));
    }
    let (parts, body) = req.into_parts();
    let bytes = axum::body::to_bytes(body, MAX_UPLOAD_BODY)
        .await
        .map_err(|_| ApiError::too_large())?;
    let req = Request::from_parts(parts, Body::from(bytes));
    let mut mp = Multipart::from_request(req, &())
        .await
        .map_err(|_| invalid("body", "malformed multipart body"))?;
    let (mut title, mut file) = (None, None);
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|_| invalid("body", "malformed multipart body"))?
    {
        match field.name() {
            Some("title") if title.is_none() => {
                title = Some(
                    field
                        .text()
                        .await
                        .map_err(|_| invalid("title", "title must be UTF-8 text"))?,
                );
            }
            Some("file") if file.is_none() => {
                let name = field
                    .file_name()
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("file", "the file part needs a file name"))?;
                let data = field
                    .bytes()
                    .await
                    .map_err(|_| invalid("body", "malformed multipart body"))?;
                file = Some((name, data));
            }
            _ => {
                return Err(invalid(
                    "body",
                    "exactly two parts are allowed: title and file",
                ));
            }
        }
    }
    let (Some(title), Some((raw_name, data))) = (title, file) else {
        return Err(invalid("body", "both parts are required: title and file"));
    };
    let mut c = crate::routes::Check::default();
    c.text("title", &title, 1, 200, false);
    c.done()?;
    let file_name = clean_file_name(&raw_name).ok_or_else(|| {
        ApiError::field("file", "file_name", "file name must be 1 to 255 characters")
    })?;
    if data.len() > MAX_FILE {
        return Err(ApiError::too_large().detail("files are limited to 10 MiB"));
    }
    if data.is_empty() {
        return Err(ApiError::field("file", "length", "the file is empty"));
    }
    let ct = content_type(&file_name, &data).ok_or_else(|| {
        ApiError::new(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_media_type").detail(
            "accepted: .pdf, .png, .jpg, .jpeg, .txt, .csv, .json, .md with matching content",
        )
    })?;
    Ok(Upload {
        title,
        file_name,
        content_type: ct,
        bytes: data.to_vec(),
    })
}

/// A link evidence URL (E1): `https://`, at most 2,048 characters, parses, no user-info part.
pub fn link_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    url.len() <= 2048
        && !authority.is_empty()
        && !authority.contains('@')
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
        && http::Uri::try_from(url).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(s: &str) -> Result<Keys, String> {
        Keys::parse(&SecretString::from(s.to_owned()))
    }

    const K1: &str = "k1:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

    #[test]
    fn key_list() {
        assert!(keys(K1).is_ok());
        let two = format!(
            "{K1},old-2:{}",
            base64::engine::general_purpose::STANDARD.encode([7u8; 32])
        );
        assert_eq!(keys(&two).unwrap().current, "k1");
        for bad in [
            "",
            "k1",
            "K1:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
            "k1:AAEC",
            &format!("{K1},{K1}"),
            &format!("{}:{}", "a".repeat(33), &K1[3..]),
        ] {
            let e = keys(bad).unwrap_err();
            assert_eq!(e, "AEGIS_EVIDENCE_KEYS is missing or malformed");
        }
    }

    #[test]
    fn seal_and_open_bound_to_row() {
        let k = keys(K1).unwrap();
        let (t, e) = (Uuid::now_v7(), Uuid::now_v7());
        let plain = b"0123456789abcdef0123456789abcdef secret evidence".to_vec();
        let s = k.seal(t, e, &plain).unwrap();
        assert_eq!(s.ciphertext.len(), plain.len() + 16);
        assert!(
            s.ciphertext
                .windows(16)
                .all(|w| !plain.windows(16).any(|p| p == w))
        );
        assert_eq!(k.open(t, e, &s).unwrap(), plain);
        assert!(k.open(t, Uuid::now_v7(), &s).is_none());
        assert!(k.open(Uuid::now_v7(), e, &s).is_none());
        let mut bad = s.clone();
        bad.ciphertext[0] ^= 1;
        assert!(k.open(t, e, &bad).is_none());
        assert_ne!(k.seal(t, e, &plain).unwrap().nonce, s.nonce);
    }

    #[test]
    fn names_and_types() {
        assert_eq!(clean_file_name("../../x.pdf").unwrap(), "x.pdf");
        assert_eq!(clean_file_name("C:\\x.pdf").unwrap(), "x.pdf");
        assert_eq!(
            clean_file_name("a\u{202E}fdp.exe\u{0007}.txt").unwrap(),
            "afdp.exe.txt"
        );
        assert!(clean_file_name("dir/").is_none());
        assert!(clean_file_name(&"a".repeat(256)).is_none());
        let png = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0];
        assert_eq!(content_type("a.PDF", b"%PDF-1.7"), Some("application/pdf"));
        assert_eq!(content_type("a.png", &png), Some("image/png"));
        assert_eq!(
            content_type("a.jpeg", &[0xFF, 0xD8, 0xFF, 0]),
            Some("image/jpeg")
        );
        assert_eq!(
            content_type("a.md", "# é".as_bytes()),
            Some("text/markdown")
        );
        assert_eq!(content_type("a.pdf", &png), None);
        assert_eq!(content_type("a.txt", b"a\0b"), None);
        assert_eq!(content_type("a.csv", &[0xFF, 0xFE]), None);
        for n in ["a.svg", "a.html", "a.docx", "a.zip", "noext", "a.pdf.exe"] {
            assert_eq!(content_type(n, b"%PDF-1.7"), None, "{n}");
        }
    }

    #[test]
    fn disposition() {
        assert_eq!(
            content_disposition("rapport \"é\".pdf"),
            "attachment; filename=\"rapport ___.pdf\"; filename*=UTF-8''rapport%20%22%C3%A9%22.pdf"
        );
    }

    #[test]
    fn links() {
        assert!(link_ok("https://tickets.example.com/T-1?x=1#y"));
        for bad in [
            "http://x.test",
            "https://user:pw@x.test/",
            "https://",
            "https://x.test/a b",
            "javascript:alert(1)",
        ] {
            assert!(!link_ok(bad), "{bad}");
        }
        assert!(!link_ok(&format!("https://x.test/{}", "a".repeat(2048))));
    }
}
