# ADR 0001: Language and stack

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Confirms section 2 of `docs/PLAN.md` and adds the details builders need.

## Context

AEGIS is a security product. Customers will trust it with a list of their AI systems and their weak points, so the code must be hard to break. It also has to run in two places: our hosted service and inside a customer's own network (see ADR 0003). The self-hosted edition must be easy to install, which favours a small number of self-contained programs.

The plan already chose the stack. This record states it precisely so that every builder uses the same pieces.

## Decision

In plain words: the server side is written in Rust, a language that prevents whole classes of memory bugs and checks types strictly before the program runs. The screens are a React web app that is turned into plain files at build time, so no extra web server program runs in production. All data lives in PostgreSQL. Files such as evidence go to S3-compatible storage. Sign-in is handled by an outside identity provider.

Technical detail:

| Concern | Choice | Notes |
|---|---|---|
| Server language | Rust, stable channel, edition 2024 | Exact toolchain version pinned in `rust-toolchain.toml` at the version that is current stable on the day the DevOps builder installs it. Every crate starts with `#![forbid(unsafe_code)]` |
| Async runtime | `tokio` | Only in crates allowed to do I/O (ADR 0002) |
| HTTP server | `axum` with `tower-http` middleware | Same framework for the REST API and the MCP server |
| Database access | `sqlx` (PostgreSQL), compile-time checked queries | Query metadata is committed in `.sqlx/` (`cargo sqlx prepare`) so CI builds with `SQLX_OFFLINE=true` and no database |
| Serialisation | `serde`, `serde_json` | YAML library: see ADR 0011 (do not use the archived `serde_yaml`) |
| OpenAPI | `utoipa` | ADR 0010 |
| MCP | `rmcp` (official Rust MCP SDK), streamable HTTP transport | Phase 3. Its API changes often; the phase 3 builder confirms the current version |
| Errors and logs | `thiserror`, `anyhow` (binaries only), `tracing` | ADR 0013 |
| Dates and times | `chrono` | One time library everywhere. All timestamps are UTC |
| IDs | `uuid` version 7 (time-ordered) for our own records | ATLAS IDs stay as their own string IDs |
| TLS | `rustls` with the `ring` crypto provider | Avoids OpenSSL. `ring` instead of `aws-lc-rs` because `aws-lc-rs` needs CMake and NASM to build on Windows. Builders confirm the feature names of each crate |
| Front end | TypeScript, React, Vite, Tailwind, shadcn/ui, TanStack Query and Router | Built to `web/dist/` |
| Serving the front end | `aegis-api` serves `web/dist/` from the same origin (same scheme, host and port) as `/api/v1` | No CORS, cookies stay simple, one strict Content Security Policy |
| Database | PostgreSQL 16 | Row-level security for tenancy (ADR 0004); also the job queue and session store (ADR 0014) |
| Object storage | S3-compatible | Evidence files, encrypted at rest. Library chosen in phase 2 (candidates: `object_store`, which also offers a plain-folder backend useful for self-hosted, or `aws-sdk-s3`) |
| Identity | Any OIDC identity provider; Keycloak in development | ADR 0005 |
| Programs shipped | `aegis-api`, `aegis-mcp`, `aegis-worker`, `aegis-cli` | One container image can hold all four with different start commands (decided in phase 8) |

TLS (the padlock in the browser) is ended by a reverse proxy or load balancer in front of AEGIS in production. AEGIS itself speaks plain HTTP on a private network. This is settled in WP 8.1.

## Consequences

Good:
- Rust's compiler rejects memory errors, data races and most type mistakes before the code ever runs. `forbid(unsafe_code)` means our own code cannot switch those checks off.
- `sqlx` checks every SQL query against the real schema at build time, so a renamed column breaks the build instead of production.
- Each server program is one self-contained file, which keeps the self-hosted bundle small.
- Serving the web app from the API removes a whole class of browser cross-origin problems.

Bad:
- Rust builds are slow, especially on Windows, and Rust is not installed on the build machine yet. Nothing in this record has been compiled.
- Fewer developers know Rust than Python or TypeScript. The product owner's own strengths are Python and TypeScript, so reading backend code will be harder for them.
- Two languages (Rust and TypeScript) means two dependency ecosystems to audit.
- `rmcp` and `utoipa` are young and change their APIs between versions; pinned versions must be upgraded deliberately.

## Alternatives considered

- **Python (FastAPI, SQLAlchemy)**: fastest to start and closest to the product owner's own skills. Rejected because the plan values compile-time type and SQL checking and single-file binaries for the self-hosted edition. It remains the most realistic alternative if Rust build friction becomes a blocker.
- **Go**: simple and fast to build, but weaker type modelling for the rule engine and no compile-time SQL checking without extra tools.
- **TypeScript on Node for the backend**: one language for everything, but a larger runtime attack surface and a Node server in production, which the plan wants to avoid.
- **Server-rendered HTML instead of a React app**: less JavaScript, but the heatmap, relationship graph and trend charts need a rich client.
- **Separate web server (nginx) for the front end**: one more container and a cross-origin setup for cookies. Not needed; a reverse proxy in phase 8 can still cache the static files.
