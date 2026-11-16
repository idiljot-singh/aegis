# Phase 0 gate report (WP 0.6)

Run on 16 November 2026 on the build machine (Windows 11, Rust 1.100.0, Node 24). Commit under test: `1a92cad`.

**Result: pass, with one check not run.** No high or critical findings. The CI workflow could not be run because the repository has no GitHub remote yet; every command the workflow contains was run by hand instead.

## Checks

| Check | Result | Evidence |
|---|---|---|
| `cargo build` | Pass | One manifest warning, see L3 |
| `cargo test` | Pass | 28 passed, 0 failed (`crates/aegis-data/tests/pinned.rs`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass | No warnings |
| `cargo fmt --all -- --check` | Pass | No differences |
| `cargo deny check` (first run on the real workspace) | Pass | advisories ok, bans ok, licenses ok, sources ok |
| `cargo audit` (first run) | Pass | 41 crates scanned against 1509 advisories, none matched |
| Web: lint, typecheck, test, build | Pass | 1 test passed, production bundle 365 kB (117 kB gzipped) |
| `npm audit --omit=dev` | Pass | 0 vulnerabilities in shipped code |
| `npm audit` (with development tools) | Accepted | 7 moderate, all in lint tooling that never ships, see L4 |
| Web app in a real browser, desktop width | Pass | Shell, navigation and dark theme render; no script errors |
| Web app in a real browser, phone width (390 px) | Pass | Navigation collapses to a menu button; no sideways scrolling |
| Mermaid diagrams in `docs/` | Pass | All 18 diagrams in 5 files render with Mermaid 11.4.1 |
| CI green on a clean runner | **Not run** | No GitHub remote, see L5 |

## Review of `aegis-data` against the decision records

| Rule | Result | Evidence |
|---|---|---|
| Pure crate, no outside access (ADR 0002) | Pass | Dependency tree has none of `tokio`, `sqlx`, `reqwest`, `hyper`, `axum`, `mio`, `socket2`. The crate's `clippy.toml` bans the clock, file, environment, process and network functions and `HashMap`/`HashSet`. No `std::fs`, `std::env`, `std::net`, `std::time` or `std::process` use in the source. Data is compiled in with `include_bytes!` |
| `unsafe` forbidden | Pass | `#![forbid(unsafe_code)]` in the crate and `unsafe_code = "forbid"` for the workspace |
| No panics on bad input | Pass | `unwrap`, `expect`, `panic!`, `todo!` are lint errors. No slice indexing, no unchecked arithmetic casts, no recursion: the ID-change chain walk and the loop check are both iterative, so a long or looping chain cannot overflow the stack |
| Checksum before parsing (ADR 0007) | Pass | `parse_verified` compares SHA-256 first and returns an error on mismatch; test `checksum_mismatch` covers it |
| Format versions `6.1.x` only (ADR 0007) | Pass | `is_supported_format`; any other version is an error |
| ID-change map rules (ADR 0007) | Pass | `from` must be absent from the release, `to` must exist or chain, kinds must match, loops are errors, every entry needs a source |
| Size limit before parsing (ADR 0011, rule 1) | Pass | 8 MiB cap checked before the YAML parser runs |
| Strict parsing (ADR 0011, rule 2) | Pass | `deny_unknown_fields` on every struct; YAML aliases, anchors and merge keys refused, one document, nesting depth 16, unknown tags refused |
| Text kept verbatim, never executed (ADR 0011, rules 3 and 4) | Pass | Loader stores strings only. Error messages clip untrusted text and replace control characters (rule 8) |

## Findings

No critical, high or medium findings.

| ID | Severity | Finding | Action |
|---|---|---|---|
| L1 | Low | The web app has no favicon, so the browser logs one 404 on every load | Add an icon in phase 2 with the real screens |
| L2 | Low | `IdChanges::resolve` picks the latest release of a chain by comparing release names as text. `2026.10.10` would sort before `2026.10.2`. It only affects the "since release" label, never which IDs are returned, and no such release name exists today | Compare the numeric parts when the Curator next touches the map (WP 1.2) |
| L3 | Info | `cargo build` warns that the workspace dependency `aegis-data` is unused | Goes away when the first crate depends on it (WP 1.3) |
| L4 | Info | 7 moderate `npm audit` findings in development-only lint tooling (`minimatch` through `typescript-eslint`) | Re-check at the phase 1 gate; update when a fixed release exists |
| L5 | Info | CI has never run on a clean machine | Owner decision: create a GitHub remote. Re-check at the phase 1 gate |

## How to repeat this gate

```
cargo build && cargo test
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo deny check && cargo audit
cd web && npm run lint && npm run typecheck && npm test && npm run build && npm audit --omit=dev
```
