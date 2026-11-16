# ADR 0002: Workspace and crate boundaries

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Adds one crate (`aegis-net`) to the list in the plan and moves "ATLAS sync" out of `aegis-worker`; both are explained below.

## Context

The backend is split into crates (Rust packages) so that each part has one job and can be tested alone. The split matters most for the rules engine, the product's main differentiator: it must give the same answer every time, which is only possible if it cannot reach the network, the database, the clock or random numbers. If we let any crate do anything, that guarantee erodes one convenient shortcut at a time.

Several crates also make outbound web requests to addresses that customers type in (their LLM, their Jira, their feeds). Every one of those requests needs the same SSRF protection. Writing that check four times would give four slightly different checks.

## Decision

In plain words: crates are sorted into three kinds. *Pure* crates only compute (ATLAS data, the rules engine, file parsers). *Gateway* crates are the only doors to the outside: one for the database, one for outbound web calls. *Programs* (the API, MCP server, worker and CLI) wire everything together. Dependencies only point downwards, from programs to gateways to pure crates, never back up.

Technical detail:

| Crate | Kind | May depend on (internal) | I/O allowed |
|---|---|---|---|
| `aegis-data` | pure | none | none. The pinned ATLAS file is compiled in with `include_bytes!` |
| `aegis-engine` | pure | `aegis-data` | none. The rule set and vocabulary are compiled in with `include_str!` |
| `aegis-scan` | pure | `aegis-engine`, `aegis-data` | none. Takes bytes, returns findings; callers read the files |
| `aegis-net` | gateway | none | outbound HTTP(S) only, through its SSRF-checked client |
| `aegis-db` | gateway | `aegis-engine`, `aegis-data` | PostgreSQL only |
| `aegis-llm` | outbound adapter | `aegis-net` | outbound HTTP via `aegis-net` only |
| `aegis-discover` | outbound adapter | `aegis-net`, `aegis-engine`, `aegis-data` | outbound HTTP via `aegis-net` (vendor SDK exception below) |
| `aegis-integrations` | outbound adapter | `aegis-net` | outbound HTTP via `aegis-net` only |
| `aegis-api` | program | any library crate | everything it needs |
| `aegis-mcp` | program | `aegis-db`, `aegis-engine`, `aegis-data` | inbound HTTP, PostgreSQL via `aegis-db` |
| `aegis-worker` | program | any library crate | everything it needs |
| `aegis-cli` | program | `aegis-db`, `aegis-scan`, `aegis-engine`, `aegis-data` | files, stdin/stdout, PostgreSQL via `aegis-db` |

Rules that hold for every crate:

1. Programs never depend on other programs. Library crates never depend on programs.
2. Only `aegis-db` depends on `sqlx` and talks to PostgreSQL. Other crates receive data as arguments.
3. Only `aegis-net` depends on an HTTP client (`reqwest`). Outbound adapters never touch the database: the caller loads credentials from `aegis-db`, passes them in, and stores the result.
4. Pure crates use no `tokio`, no networking, no filesystem, no environment variables, no clock (`SystemTime::now`, `Instant::now`) and no randomness. Where a time is needed (for example "is this risk acceptance expired?") the caller passes it in.
5. Pure crates use `BTreeMap` and `BTreeSet`, never `HashMap` or `HashSet`, so iteration order and therefore output order is always the same.
6. The engine uses integer arithmetic only (no floating point) for scores, so results are identical on every machine.
7. Shared logic that several programs need (run an assessment and store the snapshot, register an asset, write an audit entry, look up a token) lives in `aegis-db` as transactional operations, not in `aegis-api`. The MCP server, worker and CLI call the same functions, so the API and MCP server cannot drift apart in behaviour.

Where things live that the plan does not place:

| Thing | Home |
|---|---|
| Asset types, attribute vocabulary, rule parser, rule validation, evaluator, scoring | `aegis-engine` |
| ATLAS model, ID-change map (`data/atlas/id-changes.yaml`) | `aegis-data` |
| Tenant context, role and permission table, token and session lookup, audit writer, secret encryption at rest | `aegis-db` |
| SSRF guard, outbound allow-list, size and time limits | `aegis-net` |
| OIDC login flow, cookies, CSRF, static web files | `aegis-api` |
| Database migrations and loading the bundled ATLAS release into the database | `aegis-db` functions, run by `aegis-cli migrate` with the owner database role |

Enforcement (CI, see ADR 0015 and the phase 0 handoff):
- `cargo-deny` bans `sqlx` everywhere except as a direct dependency of `aegis-db`, and `reqwest` everywhere except `aegis-net` (the `wrappers` setting).
- A CI step runs `cargo tree` for each pure crate and fails if `tokio`, `sqlx`, `reqwest`, `hyper`, `axum`, `mio` or `socket2` appear.
- Each pure crate has its own `clippy.toml` that disallows the clock, filesystem, environment, process and network functions and the `HashMap` and `HashSet` types.

Vendor SDK exception: cloud discovery (phase 5) and the Bedrock LLM adapter (phase 6) may use the official vendor SDK if, and only if, the endpoint is a fixed vendor host and the tenant cannot override it. Any tenant-supplied URL always goes through `aegis-net`. The phase 5 and 6 Architect confirms each case.

## Consequences

Good:
- The engine's purity is enforced by the build, not by good intentions. Determinism tests become meaningful.
- One place to review for database access and one for outbound calls. The Security and QA gate reads two crates instead of hunting through twelve.
- The API and MCP server share the same business functions, so a fix lands in both.

Bad:
- `aegis-db` is larger than a plain "queries" crate because it also holds the shared transactional operations. If it grows past about 10,000 lines it should be split by domain, not by layer.
- Adapters cannot fetch their own credentials, so callers do a little more wiring.
- The vendor SDK exception is a hole in rule 3 and needs review each time it is used.

Disagreement with the plan, recorded here:
- **New crate `aegis-net`.** The plan has no shared place for outbound HTTP, but section 8 requires an SSRF allow-list for every outbound fetch, used by `aegis-llm`, `aegis-worker` connectors, `aegis-discover` and `aegis-integrations`. One crate is the smallest safe answer.
- **"ATLAS sync" is not a worker job.** The plan lists it under `aegis-worker`. Adopting a new ATLAS release changes what rules mean and needs Curator review and the product owner's sign-off (ADR 0007), so it is a code release, not a background download. The worker has no ATLAS job; `aegis-cli migrate` loads the bundled release into the database. A scheduled CI job may check the upstream manifest and open an issue when a new release appears.

## Alternatives considered

- **One big crate**: fastest to start, but purity and I/O boundaries could not be enforced, and compile times grow.
- **A shared `aegis-core` crate for common types**: avoided for now. The engine already owns the asset and finding types and is pure, so other crates can depend on it without pulling in I/O. Add `aegis-core` only if a type is needed by crates that must not depend on the engine.
- **Put the shared business operations in `aegis-api` and let `aegis-mcp` depend on it**: would drag the whole web server, cookies and OIDC into the MCP server.
- **Mount the MCP server inside `aegis-api`**: possible because both are axum, and simpler to deploy. Kept separate because the MCP server faces AI clients with a different threat profile and rate limits, and self-hosted customers may not run it at all. Revisit in phase 3 if separate deployment brings no benefit.
