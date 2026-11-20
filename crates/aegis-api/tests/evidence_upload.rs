//! Upload abuse (handoff E2, E6): everything the upload route must refuse before it touches the
//! database. A request that passes every check reaches the `aegis-db` stand-in and answers `501`
//! until builder B merges; then those expectations become `201` (or `404` for the random control).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use aegis_db::authz::Role;
use common::{Cred, Req};

/// Passed every check and reached the database, which does not know the random control.
const PASSED: u16 = 404;

const BOUNDARY: &str = "aegis-test-boundary-5f1c";

enum Part<'a> {
    Text(&'a str, &'a str),
    File(&'a str, &'a str, &'a [u8]),
    NoName(&'a str, &'a [u8]),
}

fn body(parts: &[Part]) -> Vec<u8> {
    let mut b = Vec::new();
    for p in parts {
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        match p {
            Part::Text(n, v) => {
                b.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{n}\"\r\n\r\n{v}").as_bytes(),
                );
            }
            Part::File(n, f, data) => {
                b.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{n}\"; filename=\"{f}\"\r\n\
                         Content-Type: image/svg+xml\r\n\r\n"
                    )
                    .as_bytes(),
                );
                b.extend_from_slice(data);
            }
            Part::NoName(n, data) => {
                b.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{n}\"\r\n\r\n").as_bytes(),
                );
                b.extend_from_slice(data);
            }
        }
        b.extend_from_slice(b"\r\n");
    }
    b.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    b
}

fn upload(path: &str, c: &Cred, parts: &[Part]) -> Req {
    Req::new("POST", path).cred(c).raw(
        &format!("multipart/form-data; boundary={BOUNDARY}"),
        body(parts),
    )
}

#[tokio::test]
async fn upload_abuse() {
    let fx = common::setup().await;
    let t = fx.tenant("a").await;
    let admin = common::Person {
        user: t.admin.user,
        sub: t.admin.sub.clone(),
        email: t.admin.email.clone(),
    };
    let dev = fx.member(&t, "dev", Role::Developer).await;
    let aud = fx.member(&t, "aud", Role::Auditor).await;
    let a = Cred::Session(fx.session(t.id, &dev).await);
    let path = format!("/api/v1/controls/{}/evidence/file", common::uuid());
    let send = |parts: &[Part]| fx.send(upload(&path, &a, parts));

    let png = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
    // Every accepted type with a minimal valid file.
    for (name, data) in [
        ("a.pdf", &b"%PDF-1.7 x"[..]),
        ("a.png", &png[..]),
        ("a.jpg", &[0xFF, 0xD8, 0xFF, 0xE0][..]),
        ("A.JPEG", &[0xFF, 0xD8, 0xFF, 0xE0][..]),
        ("a.txt", "plain é".as_bytes()),
        ("a.csv", b"a,b\n1,2"),
        ("a.json", b"{not even json"),
        ("a.md", b"# notes"),
    ] {
        let r = send(&[Part::Text("title", "t"), Part::File("file", name, data)]).await;
        assert_eq!(r.status, PASSED, "{name}");
    }
    // Mismatches and refused types.
    for (name, data) in [
        ("a.pdf", &png[..]),
        ("a.svg", b"<svg onload=alert(1)>"),
        ("a.html", b"<script>alert(1)</script>"),
        ("a.docx", b"PK\x03\x04"),
        ("a.zip", b"PK\x03\x04"),
        ("noext", b"%PDF-1.7"),
        ("a.pdf.exe", b"%PDF-1.7"),
        ("a.txt", b"nul\0byte"),
        ("a.csv", &[0xC3, 0x28][..]),
    ] {
        let r = send(&[Part::Text("title", "t"), Part::File("file", name, data)]).await;
        assert_eq!(
            (r.status, r.code().as_str()),
            (415, "unsupported_media_type"),
            "{name}"
        );
    }
    // Path traversal and control characters are reduced to a clean last segment (accepted).
    for name in ["../../x.pdf", "C:\\\\x.pdf", "a\u{202E}fdp.pdf"] {
        let r = send(&[
            Part::Text("title", "t"),
            Part::File("file", name, b"%PDF-1"),
        ])
        .await;
        assert_eq!(r.status, PASSED, "{name}");
    }
    // Size: 10 MiB exactly passes, one more byte is 413; an oversized body is 413 before parsing.
    let mut big = b"%PDF-".to_vec();
    big.resize(10 * 1024 * 1024, b'a');
    let r = send(&[
        Part::Text("title", "t"),
        Part::File("file", "big.pdf", &big),
    ])
    .await;
    assert_eq!(r.status, PASSED);
    big.push(b'a');
    let r = send(&[
        Part::Text("title", "t"),
        Part::File("file", "big.pdf", &big),
    ])
    .await;
    assert_eq!(r.status, 413);
    big.resize(11 * 1024 * 1024, b'a');
    let r = send(&[
        Part::Text("title", "t"),
        Part::File("file", "big.pdf", &big),
    ])
    .await;
    assert_eq!(r.status, 413);
    let r = send(&[Part::Text("title", "t"), Part::File("file", "e.pdf", b"")]).await;
    assert_eq!(r.status, 422);
    // Part structure.
    let f = Part::File("file", "a.pdf", b"%PDF-1");
    for (what, parts) in [
        (
            "three parts",
            vec![
                Part::Text("title", "t"),
                Part::Text("x", "y"),
                Part::File("file", "a.pdf", b"%PDF-1"),
            ],
        ),
        (
            "two files",
            vec![
                Part::Text("title", "t"),
                Part::File("file", "a.pdf", b"%PDF-1"),
                Part::File("file", "b.pdf", b"%PDF-1"),
            ],
        ),
        ("missing title", vec![f]),
        ("missing file", vec![Part::Text("title", "t")]),
        (
            "file without a name",
            vec![Part::Text("title", "t"), Part::NoName("file", b"%PDF-1")],
        ),
        (
            "empty title",
            vec![
                Part::Text("title", ""),
                Part::File("file", "a.pdf", b"%PDF-1"),
            ],
        ),
    ] {
        let r = send(&parts).await;
        assert_eq!(
            (r.status, r.code().as_str()),
            (422, "validation_failed"),
            "{what}"
        );
    }
    // Not multipart.
    let r = fx
        .send(
            Req::new("POST", &path)
                .cred(&a)
                .json(&serde_json::json!({ "title": "t" })),
        )
        .await;
    assert_eq!(r.status, 415);

    // Authorisation: auditors and tokens cannot upload (controls:implement).
    let au = Cred::Session(fx.session(t.id, &aud).await);
    let r = fx
        .send(upload(
            &path,
            &au,
            &[
                Part::Text("title", "t"),
                Part::File("file", "a.pdf", b"%PDF-1"),
            ],
        ))
        .await;
    assert_eq!(r.status, 403);
    let s = fx.session(t.id, &admin).await;
    let tok = Cred::Token(fx.token(&s, &["controls:read", "controls:write"]).await);
    let r = fx
        .send(upload(
            &path,
            &tok,
            &[
                Part::Text("title", "t"),
                Part::File("file", "a.pdf", b"%PDF-1"),
            ],
        ))
        .await;
    assert_eq!(r.status, 403);

    // No file name or content in the logs, even at trace level.
    let r = send(&[
        Part::Text("title", "t"),
        Part::File(
            "file",
            "zz-secret-name-7731.pdf",
            b"%PDF-zz-secret-content-9912",
        ),
    ])
    .await;
    assert_eq!(r.status, PASSED);
    common::assert_no_secrets(&[
        "zz-secret-name-7731".into(),
        "zz-secret-content-9912".into(),
    ]);
}
