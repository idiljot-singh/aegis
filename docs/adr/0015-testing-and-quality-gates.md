# ADR 0015: Testing strategy and phase gates

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Each phase's Architect adds that phase's specific tests; the Security and QA agent runs the gate and saves its report in `docs/security/phase-N-gate.md`.

## Context

The plan ends every phase with a Security and QA gate and lists the tools: `cargo test`, `insta` golden tests, `testcontainers`, Playwright, `cargo-fuzz`, and the supply-chain checks. What it does not say is which kind of test proves which promise, or what "the gate passes" means. Without that, gates become opinion.

## Decision

In plain words: each promise AEGIS makes has a named kind of test that proves it, and CI runs those tests on every change. A phase gate passes only when CI is green on the merged code, the phase's own checks below pass, and no high or critical finding is open.

Technical detail:

**Test layers**

| Layer | Proves | Tool | Where | Runs |
|---|---|---|---|---|
| Unit | small functions behave | `cargo test` | inside each crate | every change |
| Loader | the pinned ATLAS file parses, validates and has the expected content | `cargo test` | `aegis-data/tests/` | every change |
| Golden | the engine gives exactly the reviewed output for reference assets | `insta` snapshots (YAML) | `aegis-engine/tests/golden/<case>/` with `input.yaml` and the snapshot | every change. Updating a snapshot needs the change reviewed like a rule change |
| Engine properties | determinism (same input twice, and rules in shuffled order, give identical output), monotonicity (adding a rule never removes a finding), three-valued logic truth tables, reproduction of stored assessments | `cargo test` with fixed, hand-picked permutations (no random test generation needed) | `aegis-engine/tests/` | every change |
| Rule bundle | the shipped rule set validates against the pinned ATLAS release, coverage is complete, sign-off matches | `cargo test` | `aegis-engine/tests/` | every change |
| Database | migrations apply; RLS is on for every tenant table; queries work | `testcontainers` with PostgreSQL 16 | `aegis-db/tests/` | every change (marked `#[ignore]` so local runs without Docker still pass; CI runs `--include-ignored`) |
| Cross-tenant | tenant B can never read, change or detect tenant A's data, through API, MCP, jobs and exports | `testcontainers`, real HTTP | `aegis-api/tests/`, `aegis-mcp/tests/` | every change |
| Authorisation matrix | every route and MCP tool allows exactly the roles and scopes ADR 0005 says | generated from `docs/api/openapi.json` and the permission table | `aegis-api/tests/` | every change |
| End-to-end | each phase's exit scenario works in a browser | Playwright | `web/e2e/` | every change to `main`, and at the gate |
| Fuzz | parsers never crash or hang on hostile input | `cargo-fuzz` (needs the nightly toolchain and Linux) | `crates/<crate>/fuzz/` | 60 seconds per target on changes to that parser; 1 hour per target at each gate |
| Supply chain | no known-vulnerable or banned dependency, licences allowed | `cargo-deny`, `cargo-audit`, `npm audit`, CycloneDX SBOM | CI | every change |

Conventions:
- Test data never uses real customer data. Reference assets live as YAML in the repository.
- Tests that need Docker are marked `#[ignore = "needs docker"]`; CI runs them with `-- --include-ignored`.
- Flaky tests are fixed or deleted within the phase, never retried automatically.
- A bug fix comes with a test that fails without the fix.

**What every gate checks**
1. CI green on the merged phase code: format, clippy with warnings as errors, all tests, purity checks, `cargo-deny`, `cargo-audit`, `npm audit` (high and critical), OpenAPI and client freshness, rule-bundle sign-off.
2. The phase's exit scenario from the plan passes as an automated test.
3. A security review of every new trust boundary the phase added, against ADR 0011 and the threat model in `docs/security/`.
4. No open finding rated high or critical. Medium findings are either fixed or recorded with an owner and a phase in `STATUS.md`.
5. The gate report is saved in `docs/security/phase-N-gate.md`.

**Phase-specific gate checks**

| Phase | Additional gate checks |
|---|---|
| 0 Foundations | CI runs on a clean runner; `aegis-data` loader tests pass against the real pinned file; the checksum test fails on a modified file; dependency audit clean; `unsafe` is forbidden in every crate; purity checks in place |
| 1 Engine, tenancy, API | Cross-tenant suite with two tenants; RLS coverage test; authorisation matrix for every route and role; fuzz the rule parser and validator; golden tests for the five reference agents; review of OIDC flow, session cookie, CSRF and token handling; production start refused with unsigned rules |
| 2 Web, controls, compliance | Playwright exit scenario; accessibility check (WCAG 2.2 AA on main screens); Content Security Policy and cookie review; upload abuse tests (wrong type, oversized, polyglot files, path-like names); stored XSS tests on every user-supplied field and on ATLAS content (`AML.T0077` must render without loading an image); risk acceptance expiry tests |
| 3 MCP server | Scope enforcement per tool; read-only token refused on `register_asset`; malformed and oversized arguments; no tool output carries another tenant's data; tested from Claude Code and the MCP inspector |
| 4 CTI feed | SSRF tests against every connector (private, metadata and rebinding addresses, redirects); hostile feed items (script, oversized, prompt-injection text); alert correctness; matched item invisible to unrelated tenants |
| 5 Validation | Fuzz every scanner and importer; path traversal and archive bomb tests; sample-file regression suite; discovery credential handling and least-privilege scope review |
| 6 Training and assistant | Prompt-injection and data-leak tests on the assistant; SSRF tests on LLM base URLs; key handling review (never returned, never logged); citation accuracy on reference questions; full API suite with no LLM connected; one local and one cloud model |
| 7 Integrations | SSRF tests on every outbound URL; webhook signature checks; SCIM authorisation and privilege escalation tests; no cross-tenant delivery; secrets review |
| 8 Launch | Full audit at maximum effort: whole-codebase review, authorisation matrix re-run, fuzzing campaign, load test, backup restore drill, clean self-hosted install on a fresh machine, OWASP ASVS review |

## Consequences

Good:
- Every promise in the ADRs has a test that would fail if it broke.
- Gates are checklists with evidence, not opinions, and they leave a report.
- The engine's properties are tested directly, which protects the product's differentiator.

Bad:
- CI time grows with testcontainers, Playwright and fuzzing. Fuzzing only the changed parsers on each change keeps it manageable.
- Fuzzing needs a nightly Rust toolchain and Linux; it cannot run on the Windows development machine.
- Golden snapshot updates can be approved carelessly; the rule that they are reviewed like rule changes must be enforced by the orchestrator.

## Alternatives considered

- **Coverage percentage targets**: easy to measure, but rewards testing easy code. Not used as a gate; may be reported.
- **Property-based testing with random generation (`proptest`)**: finds more edge cases, but adds a dependency and non-obvious failures. Hand-picked permutations cover the engine's properties for now; fuzzing covers parsers.
- **Manual gate review only**: cheaper per phase, but not repeatable and easy to skip under time pressure.
