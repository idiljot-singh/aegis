# ADR 0029: Reports and exports: one report model, server-side PDF, CSV and Navigator layer

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Applies [ADR 0011](0011-untrusted-input.md) rule 4 to exported files and [ADR 0013](0013-errors-logging-audit.md) (report export is an audited read). Contract: [phase 2 handoff, Part P](../architecture/phase-2-handoff.md#part-p-reports-and-exports).

## Context

The phase 2 exit test ends with exporting the audit report, and the market research names an "evidence pack" for customers, insurers and auditors as the thing small teams will pay for. Reports must be the same whether downloaded from the web app, a script or (later) the MCP server, and must state exactly which rule set, ATLAS release, scoring and crosswalk versions they rest on.

Generating PDFs in the browser (print to PDF) would need no library, but cannot be called from a script, differs between browsers, and cannot be tested from the API.

## Decision

In plain words: the server builds each report once as a plain data structure, then writes it out as PDF, as CSV tables, or as an ATLAS Navigator layer. PDFs use a small pure-Rust PDF library and the standard Helvetica font, so no font files or browser are involved. Every export is a download, is recorded in the audit log, and spreadsheet cells are protected against formula injection.

Technical detail:
- `aegis-api` builds a `ReportModel` (handoff P1) from the database in one `TenantTx`, then renders it. Nothing is stored; every export is regenerated.
- **PDF**: candidate `printpdf` (MIT); the builder confirms version, licence and that it can place text with the built-in Helvetica and Helvetica-Bold fonts and measure text width for wrapping. Built-in fonts cover Windows-1252 only: any character outside it is printed as `?`, and the PDF footer then says "Some characters could not be printed; the CSV export has the exact text". A4, page numbers, the versions block on the first page. No images, no links that the PDF viewer follows automatically, no JavaScript, no forms.
- **CSV**: RFC 4180, UTF-8 with a byte-order mark (spreadsheet programs need it), `\r\n` line ends. Any cell that begins with `=`, `+`, `-`, `@`, tab or carriage return is prefixed with `'` (OWASP CSV injection guidance). One table per file.
- **ATLAS Navigator layer**: JSON in the current Navigator layer format. The builder confirms the layer format version and the ATLAS domain identifier from MITRE's published ATLAS Navigator data before coding; the layer records AEGIS's ATLAS release in its metadata because Navigator may load a different one.
- All exports: `Content-Disposition: attachment`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`. Audited `report.export` with kind, format, byte size and SHA-256 of the file. Rate limit 10 exports per minute per tenant.
- Size: the organisation PDF includes full sections for at most 100 assets (highest score first) and says how many were left out; CSV exports have no such cap but stream rows.

## Consequences

Good:
- Same content in every format and from every client; testable from the API.
- No browser engine, font file or external service on the server.
- Every export is traceable to its exact inputs (versions block, audit row with hash).

Bad:
- Plain-looking PDFs: one font family, no charts. Trend charts stay in the web app; the report gives the numbers.
- Asset names in non-Latin scripts show as `?` in the PDF. Owner question 6 in the WP 2.1 report (embedding a font would fix it at the cost of a font licence check).

## Alternatives considered

- **Browser print to PDF**: no library, nice styling, but not scriptable or testable, and output differs by browser.
- **Headless Chrome on the server**: faithful HTML to PDF, but a large runtime and attack surface inside the API container.
- **Typst as a library**: excellent typesetting, but a large dependency tree for a few tables of text.
- **DOCX or XLSX output**: editable, but zip-based formats with more parsing risk for recipients and more code; CSV covers the spreadsheet need.
