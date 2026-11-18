# Phase 1 gate report (WP 1.7)

Run on 18 November 2026 by the orchestrator on the build machine (Windows 11, Rust 1.100.0, Docker 29.9.3, Node 24). Base commit `4785615`, gate fixes on branch `worktree-agent-a44b9ce4f8762602b`.

**Result: pass.** No high or critical findings in shipped code. CI run 44293550724 is green on every job, including the first fuzz smoke run (G1 closed).

## Checks

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | Pass | No differences |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass | No warnings |
| `cargo test --workspace -- --include-ignored` | Pass | Every suite, including the aegis-db and aegis-api testcontainers suites on PostgreSQL 16 |
| `cargo deny check` | Pass | advisories, bans, licenses, sources ok |
| `cargo audit` | Pass | 410 crates against 1533 advisories, exit 0 (ignores as listed in STATUS carry-over notes) |
| OpenAPI freshness | Pass | Regenerated `docs/api/openapi.json` has no diff. Now a CI step |
| `npm audit --omit=dev` | Pass | 0 vulnerabilities in shipped code |
| `npm audit` (development tools) | Accepted | 13 (6 moderate, 7 high), all build or lint tooling, see L3 |
| Fuzz targets `rule_bundle`, `offline_file` | Pass (smoke) | CI, 60 s per target with real seed corpora, no crash. First run timed out on the empty input: the one-time ATLAS and bundle load exceeded 1 s under ASan; moved to libFuzzer `init`. 1-hour run per target passed: CI run 44295399411 (G1 closed) |
| Crate header check (CI) | Pass, fixed at this gate | `aegis-api/src/main.rs` lacked `#![forbid(unsafe_code)]` since WP 1.5; added |

## Security promises (handoff, "How the phase 1 gate checks the security promises")

| Promise | Result | Evidence |
|---|---|---|
| One tenant can never read or change another's data | Pass | aegis-db `isolation.rs` tests 1 to 10; `phase1_exit.rs`: as B, by session and by token, every route on A's IDs is 404 and no list shows A's records |
| Only signed-off rules run in production | Pass | New `startup.rs`: unsigned rules without `AEGIS_ALLOW_UNSIGNED_RULES` refuse to start. Rule set 1.0.0 is signed (`rules/signoff.yaml`) |
| Same input, same profile | Pass | Exit test now runs the real engine: all six focus agents of the five reference cases match the Curator's `expected.yaml` (techniques, status, rules, residual scores, total, potential, rating, questions), and tenant B's profiles equal A's |
| No secret is ever logged | Pass | `assert_no_secrets` over trace-level logs in the exit, sign-in and security suites |
| Every input has a size limit | Pass | `security.rs` limits cases; database `CHECK`s exercised by aegis-db tests. Fuzz see G1 |
| Every state-changing action is audited | Pass | aegis-db test 11 (every write audited once, rolls back with it), test 7 (append-only) |
| Every route is authorised as ADR 0005 says | Pass | `authz_matrix.rs`, every route by role and by token scope |
| Sign-in cannot be forged or replayed | Pass | `oidc.rs` cases from the handoff; code review below |
| Browser cannot be tricked into changing data | Pass | `security.rs` session, CSRF and header cases |
| Rule parser survives hostile input | Pass | CI fuzz: 60 s smoke on every push, 1 hour per target in run 44295399411 |

## Start-up checks (C3)

| Step | Result | Evidence |
|---|---|---|
| 2 Sign-off required | Pass | `startup.rs` |
| 3 Not the owner, no `BYPASSRLS` | Pass | `startup.rs`: the owner role is refused |
| 4 Pinned ATLAS release and the compiled rule set in the database | Pass, fixed at this gate | The rule-set half was missing. Added `aegis_db::atlas::rule_set_exists`, checked in `aegis_api::build`; `startup.rs` covers it |
| 5 OIDC discovery, retry, `/readyz` | Pass | Existing `oidc.rs` and readiness behaviour |

## Fixed at this gate

- C3 step 4 did not check the `rule_sets` row (above).
- `aegis-cli tenant create --invite-days` accepted only 7, and the self-hosted one-tenant check always refused. `OwnerDb` gained `create_tenant_with(name, email, days)` and `tenant_count()`. Test `tenant_create_with_invite_days_and_count`.
- The exit test compared tenant A with B on a stub engine only. It now runs the real compiled-in engine against the golden results.
- CI lacked the OpenAPI freshness and fuzz smoke steps; both added.

## OIDC review (`crates/aegis-api/src/oidc.rs`, `jsonwebtoken` 12 in place of `openidconnect`)

Checked: issuer exact match at discovery and in the token; every endpoint on the issuer's origin; IdP calls only through `aegis-net`; PKCE S256 (RFC 7636 vector tested); algorithms limited to RS256, PS256, ES256 (no `none`, no HMAC) and the key family must match; `exp`, `iss`, `aud`, `sub` required with 60 s leeway; `iat` not in the future; `azp` checked when present; nonce present and compared in constant time; unknown `kid` refreshes keys at most once per 60 s; client secret sent with `client_secret_basic` and form-encoded; no token or claim values in errors. Accepted. Two low notes, L1 and L2, both fixed after the gate.

## API deviations from the handoff (confirmed)

| Deviation | Decision |
|---|---|
| `503 idp_unavailable` on login before discovery succeeds | Accepted, clearer than a 500; `/readyz` already reports not ready |
| `413` for a body on a route that takes none | Accepted; the handoff says such routes reject a body without naming the code |
| `414` and `405` returned as problem JSON | Accepted; consistent error format |
| No audit row when `select-tenant` fails the `Origin` check | Accepted: there is no session or tenant yet, and a cross-site post does not carry the `SameSite=Lax` login cookie (L4) |
| Vocabulary served as objects keyed by name, values sorted | Accepted; `openapi.json` is the contract. Frontend builder to note in WP 2.4 |
| `GET /session` pages through members to find the caller | Accepted: correct, tenants are small; add a single-member query if member lists grow |

## Findings

No critical, high or medium findings in shipped code.

| ID | Severity | Finding | Action |
|---|---|---|---|
| G1 | Closed | 1-hour run per target, CI run 44295399411, 18 Nov 2026: `rule_bundle` 177,955 inputs, `offline_file` 9,114,340 inputs, no crash or timeout | None |
| L1 | Fixed | ID tokens with several audiences and no `azp` were accepted (OIDC Core 3.1.3.7) | Fixed 2026-11-18: rejected; `oidc.rs` bad-token case added |
| L2 | Fixed | `iat` had no age limit | Fixed 2026-11-18: `iat` older than 10 minutes rejected; test case added |
| L3 | Low | `npm audit` with development tools: 13 findings (7 high) in `picomatch` (no fixed release exists) and `minimatch`, reached only through Vite, Vitest and typescript-eslint on our own glob patterns. CI now audits shipped code only at `high` | Re-check each phase gate; upgrade when fixed releases exist |
| L4 | Closed, no change | Cross-origin `select-tenant` refusals are in the request log but not the audit log | Kept on purpose: such a request carries no login cookie (`SameSite=Lax`), so it is anonymous, and audit rows from anonymous requests would let anyone grow the audit log. `auth.login_denied` rows differ: they follow a valid IdP token |
| I1 | Info | RUSTSEC-2026-0543 (chrono unmaintained, no vulnerability) stays ignored | Revisit at the phase 8 audit; replacing chrono needs an ADR |
| I2 | Info | Carried from phase 0: L1 favicon (phase 2), L2 `IdChanges::resolve` text comparison | Unchanged |

## How to repeat this gate

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --include-ignored          # needs Docker
cargo deny check && cargo audit
cargo run -q -p aegis-api -- openapi > docs/api/openapi.json && git diff --exit-code docs/api/openapi.json
cd web && npm audit --omit=dev
# Linux, nightly: cd crates/aegis-engine && cargo +nightly fuzz run <target> -- -max_total_time=3600
```
