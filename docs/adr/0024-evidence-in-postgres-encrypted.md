# ADR 0024: Evidence files stored encrypted in PostgreSQL

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Amends [ADR 0001](0001-language-and-stack.md) (object storage row) and [ADR 0014](0014-postgres-as-the-only-state-store.md) ("files go to object storage") for evidence in phase 2. Applies [ADR 0011](0011-untrusted-input.md) rules 1, 3 and 4 to uploads. Contract: [phase 2 handoff, Part E](../architecture/phase-2-handoff.md#part-e-evidence-and-upload-safety).

## Context

Controls need proof: a policy PDF, a screenshot of a setting, a link to a ticket. The plan put files in S3-compatible storage. Phase 2 is the first time that matters, and the options turned out worse than expected:
- `object_store` and `aws-sdk-s3` both bring their own HTTP client. ADR 0002 and `cargo-deny` allow `reqwest` only inside `aegis-net`, so either would need an exception or a hand-written S3 signer.
- A second store means two places to back up, keep consistent and isolate per tenant. A file whose database row rolled back stays behind in the bucket.
- Tenant isolation in a bucket rests on application-built key prefixes, while PostgreSQL already enforces it with row-level security.

The expected volume is small: the target customer has tens to hundreds of assets, and evidence is a few files per control.

## Decision

In plain words: evidence files go into PostgreSQL, in their own table, encrypted by AEGIS before they are written. Only a short list of harmless file types is accepted, the type is checked from the file's first bytes, the size is capped, and files are only ever offered as downloads, never opened or shown by AEGIS. A link (for example to a ticket) can be evidence too.

Technical detail:
- Tables `evidence` (metadata) and `evidence_blobs` (ciphertext), both per tenant with RLS (handoff Part M).
- **Encryption**: AES-256-GCM (crate `aes-gcm`, RustCrypto, Apache-2.0 or MIT; the builder confirms version and licence). Keys come from `AEGIS_EVIDENCE_KEYS`, a list of `<key_id>:<base64 32 bytes>`; the first is used for new files, the others only to read old ones. Random 96-bit nonce per file. Associated data is `tenant_id || evidence_id` (32 bytes), so a blob copied to another row or tenant fails to decrypt. The API refuses to start without a valid key. Database dumps and backups therefore never contain readable evidence.
- **Accepted types** (decided from the file name's extension *and* the first bytes; the client's `Content-Type` is ignored): PDF (`%PDF-`), PNG (`89 50 4E 47 0D 0A 1A 0A`), JPEG (`FF D8 FF`), and the text types `.txt`, `.csv`, `.json`, `.md` (valid UTF-8, no NUL byte). Everything else is `415 unsupported_media_type`. Not accepted: SVG and HTML (can carry script), Office files and archives (macros, zip bombs), executables.
- **Limits**: 10 MiB per file; 20 live evidence items per control; 2 GiB of evidence per tenant (`409 quota_exceeded`). Upload bodies are capped before parsing.
- **Malware**: no virus scanner in phase 2. AEGIS never opens a file beyond the type check, never renders it, and serves it only as an attachment with `X-Content-Type-Options: nosniff` and `Content-Security-Policy: sandbox; default-src 'none'`. A scanner can be added before the hosted launch (WP 8.1) without changing the tables.
- **History**: evidence is never edited. It can be withdrawn (kept, marked, with reason) by `controls:write`; an admin can purge a withdrawn file's content (`tenant:configure`), keeping its name, size and SHA-256 for the record. Both are audited.

## Consequences

Good:
- No new service, no new HTTP client, no `cargo-deny` exception. Self-hosted stays "PostgreSQL plus AEGIS".
- A file and its row commit or roll back together; tenant isolation of files is enforced by the database.
- Backups are one dump, and the dump holds only ciphertext.

Bad:
- The database grows with evidence. At 2 GiB per tenant this is fine for the target customer; a hosted service with many large tenants should move blobs to object storage (one table to migrate, same encryption), decided in WP 8.1.
- Losing `AEGIS_EVIDENCE_KEYS` loses every file. The operations guide (WP 8.1) must cover key backup. Key rotation by re-encryption is not built; old keys stay in the list.
- No Office documents. Customers export to PDF first. Owner question 3 in the WP 2.1 report.

## Alternatives considered

- **S3 through `object_store` or `aws-sdk-s3`**: standard, but breaks the single HTTP gateway rule and adds a second store to secure and back up.
- **Hand-written S3 client through `aegis-net`**: keeps the rule, but request signing is security-sensitive code with little benefit at this volume.
- **Rely on disk encryption only**: protects a stolen disk, not a leaked dump or backup.
- **Accept any file and scan it with ClamAV**: wider choice for users, but adds a service and a signature feed to every install, and a scanner is a weaker guarantee than never opening the file.
