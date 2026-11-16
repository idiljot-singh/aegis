# Phase 0: Foundations

> **Status: complete.** Gate passed 16 November 2026, see [Gate result](#gate-result).

## Goal

A repository that builds, tests and loads real ATLAS data. Exit condition (as adjusted by [ADR 0007](../adr/0007-atlas-releases-and-id-changes.md)): `cargo test` and `npm run build` pass in CI, and the ATLAS release loads with counts that match counts measured independently from the pinned file.

## Work packages

| WP | Work | Owner | Status |
|---|---|---|---|
| 0.1 | Prerequisites, git, `STATUS.md`, project memory note, ATLAS pinned | Orchestrator | Done |
| 0.2 | Decision records, workspace and crate boundaries | Architect | Done |
| 0.3 | Rust workspace, lint rules, development services, CI | DevOps builder | Done |
| 0.4 | `aegis-data`: ATLAS loader and tests | Backend builder | Done |
| 0.5 | `web/` scaffold | Frontend builder | Done |
| 0.6 | Gate | Security and QA | Done |

### WP 0.1: Prerequisites and project set-up (done)

**What was done.**
- Checked the build machine: git, Node 24, npm 11 and Docker 29 present. Rust and the Microsoft C++ build tools were missing at first. `STATUS.md` now records Rust 1.100.0 (MSVC toolchain, link test passed) and Docker 29.9.3 as confirmed on 16 November 2026, so that blocker is cleared. New terminal windows may need Rust's `.cargo/bin` folder added to the PATH.
- Created the git repository and `STATUS.md`, which lists every work package of every phase.
- Downloaded and pinned MITRE ATLAS release **2026.10** (data format 6.1.0) as `data/atlas/ATLAS-2026.10.yaml`, with its SHA-256 fingerprint `ac41ee9f99a47084ba5fdfc77ae83a28687e12390240fffeb37df7914ffe142d` recorded in `data/atlas/README.md`. The file is marked so git never alters its line endings.
- Saved the project memory note.

**How it was checked.** Tool versions were read from the installed programs. The ATLAS file's fingerprint and object counts were measured with an independent YAML parser on 16 November 2026; those numbers are now the expected values for the WP 0.4 tests (see the [phase 0 handoff](../architecture/phase-0-handoff.md), part B).

### WP 0.2: Architecture decisions (done)

**What was done.**
- 15 decision records in [docs/adr/](../adr/README.md), covering stack, crate boundaries, editions, tenancy, sign-in, rules-only mapping, ATLAS releases, rule format, asset vocabulary, API contract, untrusted input, LLM connections, logging and audit, PostgreSQL as the only state store, and testing.
- Three architecture documents: [overview](../architecture/overview.md), [workspace](../architecture/workspace.md) and the [phase 0 handoff](../architecture/phase-0-handoff.md) with precise instructions for WP 0.3 and 0.4.
- Five questions for the product owner (listed under Open items).

**How it was checked.** Reviewed by the orchestrator. All 15 records have status "Proposed": builders follow them, and the orchestrator may still reject one. None is marked "Accepted" yet.

### WP 0.3: Workspace, lint rules, development services, CI (done)

**What was done** (to the specification in the [handoff, part A](../architecture/phase-0-handoff.md#part-a-devops-builder-wp-03)):
- Rust workspace settings, an exact pinned Rust version, strict lint rules (no `unsafe` code, no unchecked crashes in library code).
- A dependency policy that allows only permissive licences and bans specific libraries (for example OpenSSL, the archived YAML library, and any database or web client outside the one crate allowed to use it).
- Development services on the local machine only: PostgreSQL 16 with two database roles (owner and application), Keycloak with a development realm and five test users, and S3-compatible object storage. MinIO is discontinued, so SeaweedFS is used instead.
- GitHub Actions CI with jobs for Rust checks, supply chain, the web app, and a software bill of materials.

**How it was checked.** The Docker Compose file was validated and all services ran healthy.

**Limits.** The CI workflow has never run, because the repository has no GitHub remote yet.

### WP 0.4: ATLAS loader `aegis-data` (done)

**What was done** (to the [handoff, part B](../architecture/phase-0-handoff.md#part-b-backend-builder-wp-04-crate-aegis-data)): the pinned ATLAS file is turned into a typed, validated, read-only model that every other part uses. It checks the fingerprint before reading, accepts only format 6.1.x, rejects unknown fields, keeps ATLAS text exactly as published (it contains real attack payloads and is treated as untrusted when shown), and resolves IDs that MITRE renamed or removed through a curated map, `data/atlas/id-changes.yaml`, seeded with eight entries. The YAML library is `serde-saphyr` 2.1.1.

**How it was checked.** 28 tests against the real file: counts (16 tactics, 221 techniques of which 92 are sub-techniques, 44 mitigations, 77 case studies, 44 entities, 37 software), relationship counts, tactic order, spot checks of named objects, removed IDs absent, hostile text kept verbatim, determinism, and negative tests (changed byte, wrong format, unknown field, broken link, nested-alias "billion laughs" input) that return an error and never crash.

**Limits.** The eight ID-change entries still need the owner's sign-off in WP 1.2. `AML.T0024.002` has no known successor.

### WP 0.5: Web app scaffold (done)

**What was done.** A React and TypeScript app in `web/` with Tailwind styling, shadcn/ui-style components, TanStack Router and Query, an app shell with navigation, and placeholder pages for the 13 planned areas (Dashboard, Inventory, Threat Profile, Controls, Heatmap, Frameworks, Intelligence, Validation, Training, Assistant, Integrations, Reports, Settings). It builds to static files, with a strict Content Security Policy and no inline scripts or styles.

**How it was checked.** Lint, type check, unit tests and production build were re-run and pass. `npm audit` shows 0 vulnerabilities in production dependencies and 7 moderate ones in development-only lint tooling (`minimatch`, pulled in by `typescript-eslint`).

**Limits.** The shadcn components were written by hand rather than generated. The accessibility lint plugin (`jsx-a11y`) is absent because it does not yet support ESLint 10.

### WP 0.6: Gate (done)

Run by the orchestrator on 16 November 2026, following [ADR 0015](../adr/0015-testing-and-quality-gates.md). Full report: [security/phase-0-gate.md](../security/phase-0-gate.md).

## Gate result

**Pass, with one check not run** (16 November 2026). No critical, high or medium findings; two low and three informational ones are listed in the report. The 15 decision records are now Accepted.

| Check | Result | Evidence |
|---|---|---|
| CI green on a clean runner | Not run | No GitHub remote exists yet. Every CI command was run by hand and passes |
| Loader tests against the pinned file | Pass | 28 of 28 |
| Checksum test fails on a modified file | Pass | Test `checksum_mismatch` |
| Dependency audit clean (`cargo-deny`, `cargo-audit`, `npm audit`) | Pass | All clean for shipped code; 7 moderate findings in development-only lint tooling, accepted |
| `unsafe` forbidden in every crate | Pass | Workspace lint and crate attribute |
| Purity checks in place | Pass | Crate `clippy.toml` bans, clean dependency tree |
| Web app in a real browser | Pass | Desktop and phone width |
| Diagrams render | Pass | 18 of 18 |
| Open high or critical findings | None | |
| Overall | Pass | |
## Deviations from the plan, and why

All are recorded in the decision records; this document follows the records.

| Plan said | Now | Why | Record |
|---|---|---|---|
| WP 0.4: download and pin `dist/ATLAS-latest.yaml` | The dated file `ATLAS-2026.10.yaml` was pinned in WP 0.1 | `ATLAS-latest.yaml` upstream is a pointer file, not data | [ADR 0007](../adr/0007-atlas-releases-and-id-changes.md) |
| Exit: counts matching the release manifest | Counts measured independently from the pinned file, plus the fingerprint | The upstream manifest lists releases and file paths only, no counts | ADR 0007 |
| `aegis-worker` runs an ATLAS sync | No automatic download. New releases are reviewed, signed off and shipped as an AEGIS release | A new release can change what rules mean; a person must approve that | ADR 0007, [ADR 0002](../adr/0002-workspace-and-crate-boundaries.md) |
| 11 crates | 12 crates: `aegis-net` added | One shared place for the outbound-call safety check (SSRF), instead of four copies | ADR 0002 |
| All main tables carry `tenant_id` | Product content (ATLAS, rules, sign-offs, crosswalks, detections, training) is global | It is the same for every customer | [ADR 0004](../adr/0004-tenancy-and-row-level-security.md) |
| Rule format as a flat "all of these" map | Full condition grammar (all, any, not, linked assets) with three-valued logic | The flat map cannot express "or", "not", linked assets or missing facts | [ADR 0008](../adr/0008-rule-format-and-versioning.md) |

## Open items

**Owner questions, to answer before phase 1** (from `STATUS.md`):
1. Show "undetermined" findings in threat profiles, or hide them? The Architect recommends showing them.
2. Every rule-set edit, even wording, needs a new version and a fresh sign-off. Acceptable?
3. Hosted edition, phase 1: one identity provider per deployment with each customer's single sign-on connected through it, or customers connect their own directly from day one?
4. Asset types: agent, application, model, dataset, tool, MCP server, knowledge base. Anything missing, such as training pipelines?
5. Only permissively licensed dependencies (MIT, Apache, BSD) until the licence decision. Acceptable?

**Longer-term decisions:** target customer (before phase 8), licence (before first public release), hosting provider and production identity provider (WP 8.1).

**Technical carry-overs:**
- `Cargo.lock` must be generated and committed once the workspace exists; the gate requires it.
- Branch protection on `main` (require the `rust`, `supply-chain` and `web` CI jobs) is set once the repository is on GitHub.
- WP 0.4 records which YAML library it chose and whether it limits nested aliases.
- WP 0.3 confirms a maintained S3-compatible storage image (MinIO changed its distribution in 2025).
- Web app: check in a real browser; add the accessibility lint plugin when it supports ESLint 10; track the 7 moderate development-only vulnerabilities; add the development proxy from `/api` to the API and the generated API client in phase 1.
