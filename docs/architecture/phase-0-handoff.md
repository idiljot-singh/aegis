# Phase 0 handoff: DevOps builder (WP 0.3) and backend builder (WP 0.4)

Precise instructions for the two builders who start after WP 0.2. Read [ADR 0001](../adr/0001-language-and-stack.md), [0002](../adr/0002-workspace-and-crate-boundaries.md), [0007](../adr/0007-atlas-releases-and-id-changes.md), [0011](../adr/0011-untrusted-input.md), [0013](../adr/0013-errors-logging-audit.md) and [0015](../adr/0015-testing-and-quality-gates.md) first, and [workspace.md](workspace.md) for the crate map.

## Ground rules for both builders

- **Rust is not installed on the build machine yet** (see `STATUS.md`). You cannot compile or run anything. Write the files to this specification; verification happens when the orchestrator installs Rust and the Visual Studio C++ build tools, or in CI. Say clearly in your report which parts are unverified.
- **Do not guess library APIs or versions.** Where this document says "confirm", check the crate's documentation on docs.rs or its repository and record the version you chose and why in your report. Major versions given below are what the Architect expects; if the current release differs, use the current one and say so.
- **File ownership** (you work in parallel worktrees; the orchestrator merges):

| Owner | Files |
|---|---|
| DevOps builder | `Cargo.toml` (root), `rust-toolchain.toml`, `clippy.toml` (root), `deny.toml`, `.github/**`, `deploy/**` |
| Backend builder | `crates/aegis-data/**` (including its own `clippy.toml`), `data/atlas/id-changes.yaml`, one added line in `data/atlas/README.md` |
| Neither | `web/**` (WP 0.5), `docs/**` (Documentation agent), `STATUS.md` (orchestrator) |

- Create no crates other than `aegis-data`. Later phases create theirs. No placeholder crates.
- Never commit secrets. Development-only values are allowed where this document says so, and must contain the text `dev-only`.

---

## Part A: DevOps builder (WP 0.3)

### A1. Files to create

```
Cargo.toml
rust-toolchain.toml
clippy.toml
deny.toml
.github/workflows/ci.yml
deploy/docker-compose.yml
deploy/.env.example
deploy/postgres/init/01-roles.sh
deploy/keycloak/aegis-dev-realm.json
```

### A2. `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.NN.0"          # the current stable release on the day you write this; confirm on rust-lang.org
components = ["rustfmt", "clippy"]
profile = "minimal"
```

Use an exact version, not `stable`, so every machine and CI build with the same compiler. Use the same number for `rust-version` below.

### A3. Root `Cargo.toml`

```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
edition = "2024"
rust-version = "1.NN"       # same as rust-toolchain.toml
publish = false

[workspace.dependencies]
# Phase 0 needs only these. Later phases add their own entries here.
serde = { version = "1", features = ["derive"] }
thiserror = "2"
chrono = { version = "0.4", default-features = false, features = ["std", "serde"] }
sha2 = "0.10"               # confirm current major
serde-saphyr = "<confirm>"  # YAML, see ADR 0011; the backend builder may switch to serde_norway (A3 note)

aegis-data = { path = "crates/aegis-data" }

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
print_stdout = "deny"
print_stderr = "deny"

[profile.release]
overflow-checks = true
```

Notes:
- `chrono` without default features keeps the clock out of pure crates. Program crates that need the current time add `features = ["clock"]` in their own `Cargo.toml`.
- Warnings become errors in CI through `-D warnings` on clippy; the `deny` entries above fail even locally.
- `print_stdout` and `print_stderr` are denied workspace-wide; `aegis-cli` and the `aegis-api openapi` subcommand will allow them locally with a crate-level or module-level `#![allow(...)]` in phase 1.
- Fuzz crates (`crates/<crate>/fuzz/`, phase 1 onward) carry their own `[workspace]` table, as `cargo fuzz init` generates. `members = ["crates/*"]` does not pick them up because it matches one directory level only.
- YAML library: write `serde-saphyr` with its current version. If the backend builder reports it cannot be used, the orchestrator replaces it with `serde_norway` when merging.

### A4. Root `clippy.toml`

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true      # confirm this key exists in the pinned clippy; remove it if not
allow-print-in-tests = true
```

Pure crates have their own `clippy.toml` (the backend builder writes the one for `aegis-data`, content in B3). Clippy uses the nearest `clippy.toml` and does not merge files, so the per-crate file repeats these four lines. Confirm this lookup behaviour in the clippy documentation for the pinned version.

### A5. `deny.toml`

```toml
[graph]
all-features = true

[advisories]
yanked = "deny"
ignore = []                      # any entry needs a reason comment and an ADR or STATUS note

[licenses]
allow = [
  "MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception",
  "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib",
  "Unicode-3.0", "CDLA-Permissive-2.0",
]
confidence-threshold = 0.9

[bans]
multiple-versions = "warn"
wildcards = "deny"
allow-wildcard-paths = true      # our own path dependencies are unpublished
deny = [
  { crate = "openssl", reason = "use rustls (ADR 0001)" },
  { crate = "openssl-sys", reason = "use rustls (ADR 0001)" },
  { crate = "serde_yaml", reason = "archived (ADR 0011)" },
  { crate = "serde_yml", reason = "soundness concerns (ADR 0011)" },
  { crate = "sqlx", wrappers = ["aegis-db"], reason = "only aegis-db talks to PostgreSQL (ADR 0002)" },
  { crate = "reqwest", wrappers = ["aegis-net"], reason = "only aegis-net makes outbound HTTP calls (ADR 0002)" },
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

Confirm the key names (`crate` versus older `name`, `wrappers`, `allow-wildcard-paths`, the `[advisories]` fields) against the current `cargo-deny` documentation; its configuration format changed in 2024. The licence list is permissive-only so it stays valid whichever licence AEGIS chooses; adding a copyleft licence needs the product owner's decision.

### A6. Development services: `deploy/docker-compose.yml`

All ports bind to `127.0.0.1` only. All images use exact version tags (no `latest`); confirm current tags.

| Service | Image | Ports | Purpose and settings |
|---|---|---|---|
| `postgres` | `postgres:16.<minor>` | `127.0.0.1:5432:5432` | `POSTGRES_PASSWORD` from `.env`. Volume `pgdata`. Mount `./postgres/init` read-only at `/docker-entrypoint-initdb.d`. Healthcheck `pg_isready -U postgres` |
| `keycloak` | `quay.io/keycloak/keycloak:<current>` | `127.0.0.1:8081:8080` | Command `start-dev --import-realm`. Admin bootstrap from `.env` (Keycloak 26 uses `KC_BOOTSTRAP_ADMIN_USERNAME` and `KC_BOOTSTRAP_ADMIN_PASSWORD`; confirm for the tag you pin). Mount `./keycloak/aegis-dev-realm.json` read-only at `/opt/keycloak/data/import/aegis-dev-realm.json` |
| `objectstore` | MinIO (`minio/minio:<RELEASE tag>`) | `127.0.0.1:9000:9000`, `127.0.0.1:9001:9001` | Command `server /data --console-address :9001`. Root user and password from `.env`. Volume `objectdata` |
| `objectstore-init` | MinIO client (`minio/mc:<tag>`) | none | One-shot: waits for `objectstore`, creates bucket `aegis-evidence` if missing, then exits |

MinIO changed how it distributes its community edition in 2025. Confirm that maintained, current images exist. If they do not, use another S3-compatible server (for example Garage or SeaweedFS) under the same service name `objectstore`, keep the bucket name, and say so in your report.

No AEGIS programs run in compose during phase 0; builders run them with `cargo run` from phase 1.

`deploy/postgres/init/01-roles.sh` (runs once, on first start of an empty volume, as the `postgres` superuser):
- create role `aegis_owner` with `LOGIN BYPASSRLS` and password `$AEGIS_OWNER_PASSWORD`;
- create role `aegis_app` with `LOGIN NOBYPASSRLS NOSUPERUSER NOCREATEDB NOCREATEROLE` and password `$AEGIS_APP_PASSWORD`;
- create database `aegis` owned by `aegis_owner`;
- `REVOKE ALL ON DATABASE aegis FROM PUBLIC`, `GRANT CONNECT ON DATABASE aegis TO aegis_app`;
- in database `aegis`: `ALTER SCHEMA public OWNER TO aegis_owner`, `REVOKE CREATE ON SCHEMA public FROM PUBLIC`, `GRANT USAGE ON SCHEMA public TO aegis_app`.

Table grants come from migrations in phase 1, not from this script. Use `set -euo pipefail` and pass passwords to `psql` as variables (`-v`), not by string concatenation.

`deploy/keycloak/aegis-dev-realm.json`:
- realm `aegis-dev`;
- client `aegis-api`: confidential, standard flow only (implicit and direct access grants off), PKCE method `S256` required, client secret `dev-only-client-secret`, redirect URIs `http://localhost:8080/api/v1/auth/callback` and `http://localhost:5173/api/v1/auth/callback` (Vite dev server proxy), post-logout redirect URIs `http://localhost:8080/*` and `http://localhost:5173/*`;
- users, all with `emailVerified: true` and password `dev-only-password`: `admin@aegis.test`, `analyst@aegis.test`, `developer@aegis.test`, `auditor@aegis.test`, `outsider@aegis.test` (for the second tenant in cross-tenant tests). No Keycloak roles or groups: AEGIS roles live in the AEGIS database (ADR 0005).

These credentials are development-only, work only on `127.0.0.1`, and use the reserved `.test` domain.

`deploy/.env.example` (copy to `deploy/.env`, which is git-ignored):

```
# Development only. Never reuse these values anywhere else.
POSTGRES_PASSWORD=dev-only-postgres
AEGIS_OWNER_PASSWORD=dev-only-owner
AEGIS_APP_PASSWORD=dev-only-app
KC_BOOTSTRAP_ADMIN_USERNAME=admin
KC_BOOTSTRAP_ADMIN_PASSWORD=dev-only-keycloak
OBJECTSTORE_ROOT_USER=aegis-dev
OBJECTSTORE_ROOT_PASSWORD=dev-only-objectstore

# Read by AEGIS programs from phase 1
AEGIS_EDITION=saas
AEGIS_DATABASE_URL=postgres://aegis_app:dev-only-app@localhost:5432/aegis
AEGIS_OWNER_DATABASE_URL=postgres://aegis_owner:dev-only-owner@localhost:5432/aegis
AEGIS_PUBLIC_URL=http://localhost:5173
AEGIS_OIDC_ISSUER=http://localhost:8081/realms/aegis-dev
AEGIS_OIDC_CLIENT_ID=aegis-api
AEGIS_OIDC_CLIENT_SECRET=dev-only-client-secret
AEGIS_S3_ENDPOINT=http://localhost:9000
AEGIS_S3_BUCKET=aegis-evidence
AEGIS_LOG=info
AEGIS_LOG_FORMAT=pretty
AEGIS_ALLOW_UNSIGNED_RULES=true
```

### A7. CI: `.github/workflows/ci.yml`

Triggers: `pull_request` and `push` to `main`. Workflow `permissions: contents: read`. `concurrency` cancels superseded runs of the same pull request. Every third-party action is pinned to a full commit SHA with the version in a comment. Runner `ubuntu-24.04`. Each job has `timeout-minutes: 30`. Environment: `CARGO_TERM_COLOR=always`, `SQLX_OFFLINE=true`.

| Job | Steps | Blocks merge |
|---|---|---|
| `rust` | checkout; install the toolchain from `rust-toolchain.toml`; Rust build cache (`Swatinem/rust-cache`); `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked -- --include-ignored`; purity check (below); crate header check (below) | yes |
| `supply-chain` | `cargo deny check advisories bans licenses sources`; `cargo audit` (install with a pinned tool installer such as `taiki-e/install-action`; confirm) | yes |
| `web` | only if `web/package-lock.json` exists: `actions/setup-node` with Node 24 and npm cache; `npm ci`; `npm run lint --if-present`; `npm test --if-present`; `npm run build`; `npm audit --audit-level=high` (all run in `web/`) | yes |
| `sbom` | on `push` to `main` only: CycloneDX for Rust (`cargo cyclonedx`, confirm the tool) and `npm sbom --sbom-format cyclonedx` in `web/`; upload both as build artifacts | no |

Purity check (a `run:` step in the `rust` job):

```bash
set -euo pipefail
for c in aegis-data aegis-engine aegis-scan; do
  [ -d "crates/$c" ] || continue
  [ -f "crates/$c/clippy.toml" ] || { echo "::error::$c is a pure crate and needs its own clippy.toml"; exit 1; }
  bad=$(cargo tree -p "$c" -e normal --prefix none --format '{p}' | awk '{print $1}' \
        | grep -xE 'tokio|sqlx|reqwest|hyper|axum|mio|socket2' | sort -u || true)
  if [ -n "$bad" ]; then echo "::error::pure crate $c depends on I/O crates: $bad"; exit 1; fi
done
```

Crate header check:

```bash
set -euo pipefail
for f in crates/*/src/lib.rs crates/*/src/main.rs; do
  [ -f "$f" ] || continue
  grep -q '^#!\[forbid(unsafe_code)\]' "$f" || { echo "::error::$f must start with #![forbid(unsafe_code)]"; exit 1; }
done
for m in crates/*/Cargo.toml; do
  awk '/^\[lints\]/{l=1;next} /^\[/{l=0} l && /workspace *= *true/{ok=1} END{exit !ok}' "$m" \
    || { echo "::error::$m needs [lints] workspace = true"; exit 1; }
done
```

`Cargo.lock` is committed because we ship binaries, and CI uses `--locked`. Nobody can generate it until Rust is installed: the orchestrator runs `cargo generate-lockfile` once Rust is available and commits it. The phase 0 gate requires it.

Later phases add jobs (phase 1: rule-bundle sign-off check, OpenAPI and client freshness, `testcontainers` suites, fuzz smoke runs on Linux with nightly). Branch protection on `main` must require `rust`, `supply-chain` and `web`; the orchestrator sets this once the repository is on GitHub.

### A8. Done when

- All files in A1 exist and follow A2 to A7.
- `docker compose -f deploy/docker-compose.yml --env-file deploy/.env up -d` starts all services healthy and creates the bucket (Docker Desktop must be running), and Keycloak's sign-in page for realm `aegis-dev` loads at `http://localhost:8081/realms/aegis-dev/account`.
- Your report lists every "confirm" item with the version or setting you chose, and what could not be verified without Rust.
- Expect the `rust` job to pass only after your branch and the backend builder's `aegis-data` branch are merged: a workspace with no member crates has nothing to build.

---

## Part B: backend builder (WP 0.4), crate `aegis-data`

### B1. Purpose

`aegis-data` turns the pinned MITRE ATLAS release into a typed, validated, read-only model that every other crate uses, and resolves ATLAS IDs that changed between releases. It is pure: no file, network, clock or environment access at run time (ADR 0002). The ATLAS file is compiled in.

Facts about the pinned file (measured 2026-11-16 with an independent YAML parser; your tests must agree):
- File `data/atlas/ATLAS-2026.10.yaml`, SHA-256 `ac41ee9f99a47084ba5fdfc77ae83a28687e12390240fffeb37df7914ffe142d`, `format-version: 6.1.0`, `collection.version: '2026.10'`, `collection.modified-date: '2026-10-28'`.
- Top-level keys exactly: `format-version`, `collection`, `matrix`, `tactics`, `techniques`, `mitigations`, `case-studies`, `entities`, `software`, `relationships`.
- Objects are maps keyed by ID; each object's `id` equals its key. `relationships` is a map from source ID to a map from relationship type to a list of entries; every entry repeats `source` and `relationship-type`.
- The file is marked `-text` in `.gitattributes`, so its bytes are identical on every checkout.

### B2. Files

```
crates/aegis-data/Cargo.toml
crates/aegis-data/clippy.toml
crates/aegis-data/src/lib.rs        starts with #![forbid(unsafe_code)]; public API (B6)
crates/aegis-data/src/...           module split is your choice (suggested: ids, model, raw, validate, id_changes)
crates/aegis-data/tests/pinned.rs   tests against the real file (B7)
data/atlas/id-changes.yaml          seed ID-change map (B5)
```

Add one line to `data/atlas/README.md` saying that `id-changes.yaml` is the curated map of changed IDs (ADR 0007).

### B3. `Cargo.toml` and `clippy.toml`

```toml
[package]
name = "aegis-data"
version = "0.1.0"
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[dependencies]
serde.workspace = true
thiserror.workspace = true
chrono.workspace = true
sha2.workspace = true
serde-saphyr.workspace = true   # or serde_norway, see below

[lints]
workspace = true
```

`crates/aegis-data/clippy.toml`:

```toml
# Pure crate (ADR 0002). Clippy does not merge clippy.toml files, so the root settings are repeated.
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-print-in-tests = true

disallowed-methods = [
  { path = "std::time::SystemTime::now", reason = "pure crate: callers pass time in" },
  { path = "std::time::Instant::now", reason = "pure crate" },
  { path = "std::env::var", reason = "pure crate" },
  { path = "std::env::var_os", reason = "pure crate" },
  { path = "std::env::vars", reason = "pure crate" },
  { path = "std::fs::read", reason = "pure crate: data is compiled in" },
  { path = "std::fs::read_to_string", reason = "pure crate" },
  { path = "std::fs::write", reason = "pure crate" },
  { path = "std::fs::read_dir", reason = "pure crate" },
  { path = "std::fs::File::open", reason = "pure crate" },
  { path = "std::fs::File::create", reason = "pure crate" },
  { path = "std::process::Command::new", reason = "pure crate" },
  { path = "std::net::TcpStream::connect", reason = "pure crate" },
  { path = "std::net::UdpSocket::bind", reason = "pure crate" },
]
disallowed-types = [
  { path = "std::collections::HashMap", reason = "use BTreeMap: deterministic order" },
  { path = "std::collections::HashSet", reason = "use BTreeSet: deterministic order" },
]
```

The same file (with this header comment) is reused by `aegis-engine` and `aegis-scan` later.

YAML library: use `serde-saphyr` if its documentation shows it supports serde derive into your structs, reports line and column on errors, and offers limits on alias expansion and depth; otherwise use `serde_norway`. Never `serde_yaml` or `serde_yml` (ADR 0011). Record the choice and the version in your report. Wrap the library's error into `AtlasError::Yaml` so its type never appears in the public API.

### B4. Typed model for format 6.1.0

Two layers:
1. **Raw layer** (private): serde structs that mirror the file exactly, every struct with `#[serde(deny_unknown_fields)]` and `rename_all = "kebab-case"` where field names use hyphens. An unknown field or top-level key is an error, so a format change is noticed at upgrade time, not in production.
2. **Public model**: built from the raw layer by validation (B5). Only validated data reaches it. Public types derive `Debug`, `Clone`, `PartialEq`, `Eq`. Fields are public and read-only in practice (no setters; the model is never mutated after loading). Every public item has a one-line doc comment.

**IDs.** One newtype per kind over `String`, constructed only through `FromStr` (and `TryFrom<&str>`), which checks the pattern by hand (no regex crate). All implement `Display`, `Ord` (plain string order, which for these zero-padded IDs puts a technique before its sub-techniques and those before the next technique), and `as_str()`.

| Type | Pattern | Example |
|---|---|---|
| `TacticId` | `AML.TA` + 4 digits | `AML.TA0002` |
| `TechniqueId` | `AML.T` + 4 digits, optionally `.` + 3 digits | `AML.T0051`, `AML.T0051.001` |
| `MitigationId` | `AML.M` + 4 digits | `AML.M0000` |
| `CaseStudyId` | `AML.CS` + 4 digits | `AML.CS0000` |
| `EntityId` | `AML.E` + 4 digits | `AML.E0000` |
| `SoftwareId` | `AML.S` + 4 digits | `AML.S0000` |

`TechniqueId` also has `is_subtechnique()` and `parent() -> Option<TechniqueId>`. `AtlasId` is an enum over the six kinds with `AtlasId::parse(&str)` (check `AML.TA` before `AML.T`) and `kind()`. Digits are ASCII only.

**Enums** (deserialise from these exact strings; any other string is an error):

| Enum | Values in the file |
|---|---|
| `Platform` | `Enterprise`, `Predictive AI`, `Generative AI`, `Agentic AI` |
| `Maturity` | `Feasible`, `Demonstrated`, `Realized` |
| `LifecyclePhase` | `Business and Data Understanding`, `Data Preparation`, `AI Model Engineering`, `AI Model Evaluation`, `Deployment`, `Monitoring and Maintenance` |
| `MitigationCategory` | `Policy`, `Technical - AI`, `Technical - Cyber` |
| `CaseStudyType` (field `type`) | `Exercise`, `Incident` |
| `DateGranularity` | `Year`, `Month`, `Day` |
| `EntityType` | `Organization`, `Team`, `Individual`, `Activity Cluster` |
| `SoftwareType` | `Tool`, `Malware` |
| `SoftwareCategory` | `program`, `library`, `service`, `ai-agent`, `ai-agent-framework`, `ai-agent-integration`, `prompt-package` |
| `ActivityPurpose` | `Security Evaluation`, `Adversarial Operation`, `Unintended Consequence` |
| `RelationshipType` | `achieves`, `specializes`, `mitigates`, `employs`, `uses`, `attributed-to`, `reported-by`, `implements`, `sequences` |

**Common fields** on every object (`Tactic`, `Technique`, `Mitigation`, `CaseStudy`, `Entity`, `Software`): `id` (typed), `uuid: String`, `name: String`, `description: String`, `references: Vec<Reference>`, `created: NaiveDate`, `modified: NaiveDate`, `attack_reference: Option<AttackReference>`. `Reference { id, title, url }` and `AttackReference { id, url }` are all `String`. Dates in the file are `YYYY-MM-DD` strings.

`description` and every relationship `description` are ATLAS Markdown kept **verbatim**. Document them as "untrusted text: render with HTML disabled and images not loaded (ADR 0011)". Never sanitise or trim them in this crate.

**Per type**:

| Type | Extra fields | From |
|---|---|---|
| `Tactic` | none | `tactics` |
| `Technique` | `platforms: BTreeSet<Platform>` (non-empty), `maturity: Maturity`, `tactics: Vec<TacticId>` (from `achieves`, in matrix order), `parent: Option<TechniqueId>` (from `specializes`), `subtechniques: Vec<TechniqueId>` (reverse of `specializes`, ascending) | `techniques`, `relationships` |
| `Mitigation` | `lifecycle_phases: BTreeSet<LifecyclePhase>`, `categories: BTreeSet<MitigationCategory>` | `mitigations` |
| `CaseStudy` | `kind: CaseStudyType`, `target: String`, `actor: Option<String>`, `reporter: Option<String>`, `start: PartialDate`, `end: Option<PartialDate>`, `procedure: Vec<ProcedureStep>` (from `employs`, in file order), `uses: Vec<Usage>`, `attributed_to: Vec<Attribution>`, `reported_by: Vec<EntityId>` | `case-studies`, `relationships` |
| `Entity` | `entity_type: EntityType`, `associated_entities: Vec<AssociatedEntity { name: String, description: Option<String> }>`, `uses: Vec<Usage>` | `entities`, `relationships` |
| `Software` | `software_type: SoftwareType`, `categories: BTreeSet<SoftwareCategory>`, `aliases: Vec<String>`, `implements: Vec<Implementation { technique: TechniqueId, description: String }>` | `software`, `relationships` |

Supporting types:
- `PartialDate { date: NaiveDate, granularity: DateGranularity }` from `start-date` and `start-date-granularity` (and the `end-` pair).
- `ProcedureStep { step_id: String, technique: TechniqueId, tactic: TacticId, description: String, leads_to: Vec<String> }`.
- `Usage { target: UsageTarget, description: String, activity_purpose: Option<ActivityPurpose> }` where `UsageTarget` is `Software(SoftwareId)` or `Technique(TechniqueId)` (two `uses` entries in 2026.10 point at techniques).
- `Attribution { entity: EntityId, activity_purpose: ActivityPurpose, description: Option<String> }`.
- `MitigationLink { mitigation: MitigationId, technique: TechniqueId, description: String }` from `mitigates`. The description explains how that mitigation applies to that technique; later phases show it on controls.

**`Atlas`** holds: `format_version: String`, `release: String` (from `collection.version`), `modified: NaiveDate` (from `collection.modified-date`), `sha256: [u8; 32]`, one `BTreeMap` per object type keyed by its ID type, `tactic_order: Vec<TacticId>` (from the matrix `sequences` relationship sorted by `position`), all `MitigationLink`s, and private indexes built once at load: mitigation links by technique and by mitigation (each sorted by the other ID), and case studies by employed technique. Use only `BTreeMap`, `BTreeSet` and sorted `Vec`.

`collection` and `matrix` are validated (B5) but not exposed beyond `release`, `modified` and `tactic_order`.

### B5. Validation

Validation collects **all** problems into `AtlasError::Invalid { issues }` rather than stopping at the first. Each `Issue` has `object: Option<String>` (the ATLAS ID), `path: String` (for example `relationships.AML.T0000.achieves[0].target`) and `message: String`.

Errors:
1. SHA-256 differs from the expected value (only in `parse_verified` and `pinned`) gives `ChecksumMismatch`.
2. `format-version` is not `6.1.x` (any patch accepted) gives `UnsupportedFormat`.
3. Any unknown key or field, or a missing required field (raw layer, `deny_unknown_fields`).
4. `collection.id` is not `ATLAS-collection` or its `object-type` is not `collection`; `matrix.id` is not `ATLAS-matrix` or its `object-type` is not `matrix`; `collection.version` is empty.
5. For every object: the map key differs from `id`; `id` does not parse as the kind its section requires; `object-type` is not `tactic`, `technique`, `mitigation`, `case-study`, `entity` or `software` as appropriate; `name` is empty; a date is not a valid `YYYY-MM-DD`; a `uuid` is repeated anywhere in the file.
6. A technique has no platforms; a sub-technique does not have exactly one `specializes` whose target equals the parent derived from its ID; a parent named that way does not exist or is itself a sub-technique; a top-level technique has a `specializes`; a technique has no `achieves`.
7. In `relationships`: a source key does not exist (only `ATLAS-matrix` is allowed besides object IDs); an entry's `source` differs from its outer key; an entry's `relationship-type` differs from its inner key; a relationship type is unknown; a `target` (or `tactic`) does not exist.
8. Source and target kinds and fields per relationship type (a field not listed for a type is an error, a listed required field that is missing is an error):

| Type | Source | Target | Required fields | Optional fields |
|---|---|---|---|---|
| `achieves` | technique | tactic | none | none |
| `specializes` | technique | technique | none | none |
| `mitigates` | mitigation | technique | `description` | none |
| `employs` | case study | technique | `description`, `tactic`, `step-id`, `leads-to` | none |
| `uses` | case study or entity | software or technique | `description` | `activity-purpose` |
| `attributed-to` | case study | entity | `activity-purpose` | `description` |
| `reported-by` | case study | entity | none | none |
| `implements` | software | technique | `description` | none |
| `sequences` | `ATLAS-matrix` | tactic | `position` | none |

9. `employs`: the `tactic` is not one of the target technique's tactics; a `step-id` repeats within a case study; a `leads-to` value names no step of the same case study.
10. `sequences`: positions are not exactly `1..=N` with no gaps or repeats, or not every tactic appears exactly once.
11. A repeated relationship: the same (type, source, target) twice, except `employs`, where (source, step-id) must be unique instead.

Not errors (the pinned file has these, and they are legitimate):
- reference URLs that use `http://` (one does);
- repeated reference IDs inside one object (`AML.T0008.005` has them);
- HTML-like tags, Markdown images or prompt-injection text inside descriptions (several);
- techniques without any mitigation (53) and case studies without an end date (`AML.CS0076`).

**ID-change map** (`data/atlas/id-changes.yaml`, format in ADR 0007): parsed with `deny_unknown_fields` and validated against an `Atlas`. Errors: `format` is not 1; `from` is repeated; `from` exists in the current release; `from` and a `to` are different ID kinds; a `to` ID neither exists in the current release nor is itself a `from` of another entry; following `to` links loops; `release` is not `YYYY.MM` with an optional `.N`; `source` is empty.

Seed entries (verified on 2026-11-16 by comparing the 2026.06, 2026.09 and 2026.10 releases; successors from the upstream `CHANGELOG.md`). Before writing them, read the upstream changelog yourself (`https://raw.githubusercontent.com/mitre-atlas/atlas-data/main/CHANGELOG.md`) and copy the exact sentence into each `source`. For the 2026.07 entries, confirm the release by checking that the IDs exist in `dist/v6/ATLAS-2026.06.yaml` and are absent from `dist/v6/ATLAS-2026.07.yaml` (download to a temporary folder outside the repository; do not commit those files).

| from | to | release |
|---|---|---|
| `AML.T0019` | `AML.T0115.000` | 2026.07 |
| `AML.T0058` | `AML.T0115.001` | 2026.07 |
| `AML.T0104` | `AML.T0115.002` | 2026.07 |
| `AML.T0056` | `AML.T0085.003` | 2026.10 |
| `AML.T0057` | `AML.T0085.002` | 2026.10 |
| `AML.T0024.000` | `AML.T0137.000` | 2026.10 |
| `AML.T0024.001` | `AML.T0137.002` | 2026.10 |
| `AML.T0024.002` | `[]` unless the changelog names a successor | 2026.10 |

If the changelog gives no successor for `AML.T0024.002`, write `to: []` and the note "No successor stated upstream. Curator to decide; candidates AML.T0005, AML.T0144." Add further entries only where the changelog names a former ID explicitly. The Curator reviews this file with the first rule set (WP 1.2) and the product owner signs it off as part of the rule-set bundle (ADR 0008).

### B6. Public API

Other crates (the engine, database loader, CLI, API) call exactly these. Names and shapes are binding; internal structure is yours.

```rust
// Interface specification, not code to paste.
pub const PINNED_RELEASE: &str = "2026.10";
pub const PINNED_FORMAT_VERSION: &str = "6.1.0";
pub const PINNED_SHA256: &str = "ac41ee9f99a47084ba5fdfc77ae83a28687e12390240fffeb37df7914ffe142d";
pub static PINNED_BYTES: &[u8];           // include_bytes! of data/atlas/ATLAS-2026.10.yaml
pub static PINNED_ID_CHANGES: &[u8];      // include_bytes! of data/atlas/id-changes.yaml

/// The compiled-in release, checksum-verified and parsed once (std::sync::OnceLock).
pub fn pinned() -> Result<&'static Atlas, &'static AtlasError>;
/// The compiled-in ID-change map, validated against `pinned()`, parsed once.
pub fn pinned_id_changes() -> Result<&'static IdChanges, &'static AtlasError>;

/// Parse and validate any 6.1.x release (used by `aegis-cli atlas diff` and tests).
pub fn parse(bytes: &[u8]) -> Result<Atlas, AtlasError>;
/// Same, but first require the SHA-256 (lowercase hex) to match.
pub fn parse_verified(bytes: &[u8], expected_sha256_hex: &str) -> Result<Atlas, AtlasError>;
pub fn parse_id_changes(bytes: &[u8], atlas: &Atlas) -> Result<IdChanges, AtlasError>;

impl Atlas {
    pub fn release(&self) -> &str;
    pub fn format_version(&self) -> &str;
    pub fn modified(&self) -> NaiveDate;
    pub fn sha256_hex(&self) -> String;                       // lowercase

    pub fn tactic(&self, id: &TacticId) -> Option<&Tactic>;
    pub fn technique(&self, id: &TechniqueId) -> Option<&Technique>;
    pub fn mitigation(&self, id: &MitigationId) -> Option<&Mitigation>;
    pub fn case_study(&self, id: &CaseStudyId) -> Option<&CaseStudy>;
    pub fn entity(&self, id: &EntityId) -> Option<&Entity>;
    pub fn software(&self, id: &SoftwareId) -> Option<&Software>;
    pub fn contains(&self, id: &AtlasId) -> bool;

    pub fn tactics(&self) -> impl Iterator<Item = &Tactic>;   // matrix order
    pub fn techniques(&self) -> impl Iterator<Item = &Technique>; // ascending ID
    pub fn mitigations(&self) -> impl Iterator<Item = &Mitigation>;
    pub fn case_studies(&self) -> impl Iterator<Item = &CaseStudy>;
    pub fn entities(&self) -> impl Iterator<Item = &Entity>;
    pub fn software_items(&self) -> impl Iterator<Item = &Software>;

    pub fn mitigations_for(&self, technique: &TechniqueId) -> &[MitigationLink];        // sorted by mitigation ID, empty if none
    pub fn techniques_mitigated_by(&self, mitigation: &MitigationId) -> &[MitigationLink]; // sorted by technique ID
    pub fn case_studies_employing(&self, technique: &TechniqueId) -> &[CaseStudyId];    // ascending, no duplicates

    pub fn counts(&self) -> Counts;
}

pub struct Counts {
    pub tactics: usize, pub techniques: usize, pub subtechniques: usize,   // techniques includes subtechniques
    pub mitigations: usize, pub case_studies: usize, pub entities: usize, pub software: usize,
    pub relationships: BTreeMap<RelationshipType, usize>,                  // entries per type
}

impl IdChanges {
    pub fn entries(&self) -> &[IdChange];
    /// Classify any string that claims to be an ATLAS ID against `atlas` (normally `pinned()`).
    pub fn resolve(&self, id: &str, atlas: &Atlas) -> Resolution;
}
pub struct IdChange { pub from: AtlasId, pub to: Vec<AtlasId>, pub release: String, pub source: String, pub note: String }

pub enum Resolution {
    Current(AtlasId),
    Replaced { original: AtlasId, by: Vec<AtlasId>, since_release: String }, // one ID: replaced; several: split. Chains already followed; `since_release` is the last step's release
    Removed { original: AtlasId, since_release: String },
    Unknown(AtlasId),      // well-formed, but neither current nor in the map
    Malformed,             // not an ATLAS ID at all
}

#[derive(Debug, thiserror::Error)]
pub enum AtlasError {
    ChecksumMismatch { expected: String, actual: String },
    UnsupportedFormat { found: String },
    Yaml { message: String },          // includes line and column when available
    Invalid { issues: Vec<Issue> },
}
pub struct Issue { pub object: Option<String>, pub path: String, pub message: String }
```

`Resolution` for a chain where one step is a split returns all final IDs, sorted and without duplicates.

### B7. Tests

All in `crates/aegis-data/tests/` (and unit tests where convenient). No Docker, no network, no files other than what is compiled in. Negative tests build bad inputs by editing a copy of `PINNED_BYTES` as text in memory.

Against the real pinned file:
1. `pinned()` is `Ok`; `sha256_hex()` equals `PINNED_SHA256`; `release()` is `2026.10`; `format_version()` is `6.1.0`; `modified()` is 2026-10-28.
2. `counts()`: tactics 16; techniques 221 of which sub-techniques 92 (so 129 top-level); mitigations 44; case studies 77; entities 44; software 37.
3. Relationship entries: `achieves` 243, `specializes` 92, `employs` 759, `mitigates` 494, `implements` 46, `uses` 36, `attributed-to` 56, `reported-by` 8, `sequences` 16.
4. Tactic order is exactly: `AML.TA0002, AML.TA0003, AML.TA0001, AML.TA0004, AML.TA0000, AML.TA0005, AML.TA0006, AML.TA0012, AML.TA0007, AML.TA0013, AML.TA0008, AML.TA0015, AML.TA0009, AML.TA0014, AML.TA0010, AML.TA0011`.
5. Maturity: Realized 117, Demonstrated 78, Feasible 26. Techniques per platform: Agentic AI 148, Generative AI 114, Enterprise 90, Predictive AI 90.
6. Techniques with more than one tactic: 19. Techniques with no mitigation: 53. Largest number of mitigations for one technique: 13. Every mitigation mitigates at least one technique. Every case study has at least one procedure step.
7. Spot checks: `AML.T0051` is named "LLM Prompt Injection", maturity Realized, platforms exactly {Generative AI, Agentic AI}, tactics `[AML.TA0005]`. `AML.T0000.000` has parent `AML.T0000`. `AML.T0024` exists and is named "Exfiltration via AI Inference API". `AML.TA0001` is named "AI Attack Adaptation". `AML.M0000` is named "Limit Public Release of Information". `AML.CS0000` is an `Exercise`. `AML.CS0076` has no end date.
8. These IDs are absent: `AML.T0019`, `AML.T0058`, `AML.T0104`, `AML.T0024.000`, `AML.T0024.001`, `AML.T0024.002`, `AML.T0056`, `AML.T0057`.
9. Text is kept verbatim: the description of `AML.T0077` contains `<img src="https://atlas.mitre.org/image.png?secrets=`.
10. Tolerances hold: the file loads although `AML.T0008.005` has repeated reference IDs, and at least one reference URL starts with `http://`.
11. Determinism: `parse(PINNED_BYTES)` twice gives equal values; `techniques()` yields IDs in strictly ascending order, which places each technique's sub-techniques directly after it (`AML.T0000`, `AML.T0000.000`, ..., `AML.T0000.003`, `AML.T0001`).

Negative tests (each must return the stated error, never panic):
12. One byte changed, through `parse_verified(.., PINNED_SHA256)`: `ChecksumMismatch`.
13. `format-version: 6.1.0` replaced by `7.0.0` or `6.0.0`: `UnsupportedFormat`. Replaced by `6.1.1`: `Ok`.
14. An extra top-level key, and separately an extra field in one technique: an error naming it.
15. One `achieves` target changed to `AML.TA9999`: `Invalid` with an issue whose `object` is that technique.
16. A sub-technique's `specializes` target changed to another existing technique: `Invalid`.
17. A repeated `step-id` in one case study, and a `leads-to` pointing at a missing step: `Invalid`.
18. A map key that differs from the object's `id`: `Invalid`.
19. A platform value `Quantum AI`: an error.
20. A small "billion laughs" YAML document (nested aliases): returns an error promptly, if the chosen YAML library supports alias limits. If it does not, say so in your report.

ID-change map:
21. `pinned_id_changes()` is `Ok`.
22. `resolve("AML.T0057")` gives `Replaced { by: [AML.T0085.002], since_release: "2026.10" }`; `resolve("AML.T0019")` gives `Replaced { by: [AML.T0115.000], since_release: "2026.07" }`; `resolve("AML.T0051")` gives `Current`; `resolve("AML.T9999")` gives `Unknown`; `resolve("hello")` and `resolve("AML.X0001")` give `Malformed`.
23. A chain built with `parse_id_changes` (`AML.T0056` to `[AML.T0057]`, `AML.T0057` to `[AML.T0085.002]`): `resolve("AML.T0056")` gives `Replaced { by: [AML.T0085.002], .. }`.
24. Errors: a cycle; a `to` ID that does not exist anywhere; a `from` that exists in the current release; a technique `from` with a mitigation `to`.

### B8. Done when

- The files in B2 exist and follow B3 to B7.
- Every public item has a doc comment; `description` fields say they are untrusted text.
- No `unwrap`, `expect` or `panic!` outside tests; no `HashMap` or `HashSet`; no I/O.
- Your report states the YAML library and version chosen, which tests you could not run (all of them, until Rust is installed), and any place where the pinned file contradicted this document.

---

## Note for the frontend builder (WP 0.5, already running)

So that the scaffold fits the decisions above:
- The browser never talks to the identity provider's token endpoint and never holds tokens. Sign-in is a full-page redirect to `/api/v1/auth/login`; the API sets an `HttpOnly` cookie (ADR 0005). Do not add a browser OIDC library and do not store anything sensitive in `localStorage`.
- In development, configure the Vite dev server to proxy `/api` to `http://localhost:8080`, so the app and API share one origin (`http://localhost:5173`).
- Requests that change data will need the `X-CSRF-Token` header from `GET /api/v1/session` (phase 1).
- Do not use `dangerouslySetInnerHTML`. Markdown from ATLAS will be rendered with HTML disabled and images not loaded (ADR 0011).
- The API client will be generated from `docs/api/openapi.json` with `openapi-typescript` and called through `openapi-fetch` (ADR 0010), from phase 1.
