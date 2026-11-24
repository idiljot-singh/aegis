#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]
//! `aegis-cli`: operator and Curator commands (handoff A14).

mod crosswalks;
mod diff;
mod engine;
mod import;
mod sheet;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use aegis_engine::review::{Reason, Review, Verdict, review_offline};
use aegis_engine::{Assessment, Bundle, ControlStates, canonical_json};
use clap::{Parser, Subcommand, ValueEnum};

/// Exit codes (A14).
const RUNTIME: u8 = 1;
const INVALID: u8 = 2;
pub(crate) const BUNDLE: u8 = 3;

#[derive(Parser)]
#[command(name = "aegis-cli", version, about = "AEGIS operator and rule tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Assess every asset in an offline YAML file (no database, no network).
    Assess {
        file: PathBuf,
        #[arg(long)]
        asset: Option<String>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Run with an unsigned rule bundle; every output carries `signed: false`.
        #[arg(long)]
        allow_unsigned: bool,
    },
    /// Rule bundle tools; read the files under `--dir` (default: current directory).
    Rules {
        #[command(subcommand)]
        command: RulesCommand,
    },
    /// Crosswalk tools; read `crosswalks/` under `--dir` (default: current directory).
    Crosswalks {
        #[command(subcommand)]
        command: CrosswalksCommand,
    },
    /// Turn MCP configs, tools/list results and OAuth scope lists into one `assess` input file on
    /// stdout (every proposal taken as confirmed); notes on stderr. Offline, no database.
    Import {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// auto, mcp-config, tools-list or oauth-scopes.
        #[arg(long, default_value = "auto")]
        kind: String,
        /// OAuth provider (catalogue providers) for scope lists.
        #[arg(long)]
        provider: Option<String>,
        /// The MCP server a tools/list file belongs to (default: `<server>.tools.json`).
        #[arg(long)]
        server_name: Option<String>,
        /// The agent that uses the configured servers.
        #[arg(long)]
        agent_name: Option<String>,
    },
    /// Capability catalogue tools; read `catalogues/` under `--dir` (default: current directory).
    Catalogue {
        #[command(subcommand)]
        command: CatalogueCommand,
    },
    /// ATLAS release tools.
    Atlas {
        #[command(subcommand)]
        command: AtlasCommand,
    },
    /// Apply migrations and load ATLAS and the rule set (owner role).
    Migrate,
    /// Tenant administration (owner role).
    Tenant {
        #[command(subcommand)]
        command: TenantCommand,
    },
    /// Delete expired sessions, login attempts and import runs older than 90 days (owner role).
    PurgeExpired,
}

#[derive(Subcommand)]
enum RulesCommand {
    /// Validate the bundle and print every error.
    Check {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Print the bundle fingerprint and whether signoff.yaml matches.
    Fingerprint {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Write the review sheet skeleton (Part D3).
    Sheet {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        since: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum CrosswalksCommand {
    /// Validate every crosswalk and print every error.
    Check {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Print each crosswalk's fingerprint and whether `crosswalks/signoff.yaml` matches.
    Fingerprint {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Write the review sheet skeleton of one crosswalk (Part X5).
    Sheet {
        #[arg(long)]
        id: String,
        #[arg(long, default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum CatalogueCommand {
    /// Validate the catalogue and print every error.
    Check {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
    /// Print the catalogue fingerprint and whether `catalogues/signoff.yaml` matches.
    Fingerprint {
        #[arg(long, default_value = ".")]
        dir: PathBuf,
    },
}

#[derive(Subcommand)]
enum AtlasCommand {
    /// Compare two ATLAS releases (ADR 0007 step 2).
    Diff { old: PathBuf, new: PathBuf },
}

#[derive(Subcommand)]
enum TenantCommand {
    /// Create a tenant and an admin invitation.
    Create {
        #[arg(long)]
        name: String,
        #[arg(long)]
        admin_email: String,
        #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u32).range(1..=30))]
        invite_days: u32,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Json,
    Yaml,
    Text,
}

/// A failure with its exit code.
pub(crate) struct Fail(u8, String);

impl Fail {
    pub(crate) fn runtime(m: impl std::fmt::Display) -> Fail {
        Fail(RUNTIME, m.to_string())
    }
    pub(crate) fn invalid(m: impl std::fmt::Display) -> Fail {
        Fail(INVALID, m.to_string())
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Assess {
            file,
            asset,
            format,
            allow_unsigned,
        } => assess(&file, asset.as_deref(), format, allow_unsigned),
        Command::Rules { command } => match command {
            RulesCommand::Check { dir } => rules_check(&dir),
            RulesCommand::Fingerprint { dir } => rules_fingerprint(&dir),
            RulesCommand::Sheet { dir, since, out } => sheet::write(&dir, since.as_deref(), &out),
        },
        Command::Crosswalks { command } => match command {
            CrosswalksCommand::Check { dir } => crosswalks::check(&dir),
            CrosswalksCommand::Fingerprint { dir } => crosswalks::fingerprint(&dir),
            CrosswalksCommand::Sheet { id, dir, out } => crosswalks::sheet(&id, &dir, &out),
        },
        Command::Import {
            files,
            kind,
            provider,
            server_name,
            agent_name,
        } => match kind.as_str() {
            "auto" => Ok(None),
            k => aegis_scan::Kind::parse(k).map(Some).ok_or_else(|| {
                Fail::invalid("--kind must be auto, mcp-config, tools-list or oauth-scopes")
            }),
        }
        .and_then(|kind| {
            import::import(&import::ImportArgs {
                files,
                kind,
                provider,
                server_name,
                agent_name,
            })
        }),
        Command::Catalogue { command } => match command {
            CatalogueCommand::Check { dir } => import::check(&dir),
            CatalogueCommand::Fingerprint { dir } => import::fingerprint(&dir),
        },
        Command::Atlas {
            command: AtlasCommand::Diff { old, new },
        } => diff::run(&old, &new),
        Command::Migrate => owner(|db| async move {
            let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
            let bundle = compiled()?;
            // An invalid compiled-in crosswalk stops the program, as an invalid rule set does.
            let cw = aegis_engine::crosswalk::bundled_crosswalks()
                .map_err(|e| Fail(BUNDLE, format!("compiled crosswalks are invalid:\n{e}")))?;
            let info = engine::rule_set_info(bundle);
            let r = db
                .migrate(atlas, Some(&info))
                .await
                .map_err(Fail::runtime)?;
            println!(
                "migrations applied: {}\natlas {}: {}\nrule set {} {}: {}\nsign-off: {}",
                r.migrations_applied,
                r.atlas_release,
                if r.atlas_loaded {
                    "loaded"
                } else {
                    "already present"
                },
                info.id,
                info.version,
                if r.rule_set_loaded {
                    "loaded"
                } else {
                    "already present"
                },
                if r.signoff_loaded {
                    "loaded"
                } else if info.signed {
                    "already present"
                } else {
                    "none (unsigned)"
                },
            );
            // X7: record each signed crosswalk in `signoffs` (idempotent; a changed fingerprint is refused).
            let rows: Vec<_> = cw
                .iter()
                .filter_map(|c| {
                    let s = c.signoff.as_ref()?;
                    Some(aegis_db::owner::CrosswalkSignoffRow {
                        content_id: c.id.clone(),
                        version: c.version.clone(),
                        bundle_sha256: hex32(&c.fingerprint_hex)?,
                        atlas_release: s.atlas_release.clone(),
                        approved_by: s.approved_by.clone(),
                        approved_on: s.approved_on,
                        review_sheet: s.review_sheet.clone(),
                    })
                })
                .collect();
            let inserted = db
                .load_crosswalk_signoffs(&rows)
                .await
                .map_err(Fail::runtime)?;
            println!(
                "crosswalks: {} compiled, {} signed, {} sign-offs recorded",
                cw.len(),
                rows.len(),
                inserted
            );
            Ok(())
        }),
        Command::Tenant {
            command:
                TenantCommand::Create {
                    name,
                    admin_email,
                    invite_days,
                },
        } => tenant_create(name, admin_email, invite_days),
        Command::PurgeExpired => owner(|db| async move {
            let (s, l, i) = db.purge_expired().await.map_err(Fail::runtime)?;
            println!(
                "deleted {s} expired sessions, {l} expired login attempts and {i} import runs older than 90 days"
            );
            Ok(())
        }),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(Fail(code, m)) => {
            eprintln!("{m}");
            ExitCode::from(code)
        }
    }
}

/// Lowercase or uppercase 64-char hex to 32 bytes.
fn hex32(h: &str) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    if h.len() != 64 || !h.is_ascii() {
        return None;
    }
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&h[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn compiled() -> Result<&'static Bundle, Fail> {
    aegis_engine::bundled()
        .map_err(|e| Fail(BUNDLE, format!("compiled rule bundle is invalid:\n{e}")))
}

fn allow_unsigned_env() -> bool {
    std::env::var("AEGIS_ALLOW_UNSIGNED_RULES").is_ok_and(|v| v == "true")
}

pub(crate) fn read(path: &Path, limit: u64) -> Result<Vec<u8>, Fail> {
    let meta =
        std::fs::metadata(path).map_err(|e| Fail::invalid(format!("{}: {e}", path.display())))?;
    if meta.len() > limit {
        return Err(Fail::invalid(format!(
            "{}: file is larger than {limit} bytes",
            path.display()
        )));
    }
    std::fs::read(path).map_err(|e| Fail::invalid(format!("{}: {e}", path.display())))
}

fn assess(
    file: &Path,
    only: Option<&str>,
    format: Format,
    allow_unsigned: bool,
) -> Result<(), Fail> {
    let bundle = compiled()?;
    if bundle.signoff.is_none() && !allow_unsigned && !allow_unsigned_env() {
        return Err(Fail(
            BUNDLE,
            format!(
                "rule set {} {} (fingerprint {}) is not signed off; use --allow-unsigned for development",
                bundle.rules.id(),
                bundle.rules.version(),
                bundle.fingerprint_hex
            ),
        ));
    }
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    let bytes = read(file, 4 * 1024 * 1024)?;
    let offline = aegis_engine::parse_offline_file(&bytes).map_err(Fail::invalid)?;
    let source_ref = file.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut ids: Vec<&str> = offline.assets.iter().map(|a| a.id.as_str()).collect();
    ids.sort();
    if let Some(one) = only {
        if !ids.contains(&one) {
            return Err(Fail::invalid(format!("no asset '{one}' in the file")));
        }
        ids = vec![one];
    }
    let mut out: Vec<(Assessment, Review)> = Vec::new();
    for id in ids {
        let mut g = aegis_engine::offline_graph(&offline, id).map_err(Fail::invalid)?;
        for a in &mut g.assets {
            for v in a.attributes.values_mut() {
                v.source_ref.clone_from(&source_ref);
            }
        }
        let v = aegis_engine::validate_graph(g, &bundle.vocabulary)
            .map_err(|e| Fail::invalid(format!("asset {id}:\n{e}")))?;
        let a = aegis_engine::assess(&v, bundle, atlas, &ControlStates::new());
        let r = review_offline(&a, bundle, atlas).map_err(Fail::runtime)?;
        out.push((a, r));
    }
    /// The assessment unchanged, with its review next to it.
    #[derive(serde::Serialize)]
    struct Item<'a> {
        #[serde(flatten)]
        assessment: &'a Assessment,
        review: &'a Review,
    }
    #[derive(serde::Serialize)]
    struct Out<'a> {
        assessments: Vec<Item<'a>>,
    }
    let doc = Out {
        assessments: out
            .iter()
            .map(|(a, r)| Item {
                assessment: a,
                review: r,
            })
            .collect(),
    };
    match format {
        Format::Json => println!("{}", String::from_utf8_lossy(&canonical_json(&doc))),
        Format::Yaml => print!("{}", serde_saphyr::to_string(&doc).map_err(Fail::runtime)?),
        Format::Text => {
            for (a, r) in &out {
                print!("{}{}", text(a), review_text(r));
            }
        }
    }
    Ok(())
}

fn text(a: &Assessment) -> String {
    use std::fmt::Write as _;
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{} ({}) {}",
        a.asset.id, a.asset.asset_type, a.asset.name
    );
    let _ = writeln!(
        s,
        "  rule set {} {}{}",
        a.rule_set.id,
        a.rule_set.version,
        if a.rule_set.signed { "" } else { " (unsigned)" }
    );
    let _ = writeln!(
        s,
        "  score {} rating {}; up to {} more (rating {}) if open questions are answered unfavourably",
        a.score.total,
        a.score.rating.as_str(),
        a.score.potential,
        a.score.potential_rating.as_str()
    );
    for x in &a.score.assumptions {
        let _ = writeln!(s, "  assumption: {}", x.reason);
    }
    for t in &a.techniques {
        let status = match t.status {
            aegis_engine::FindingStatus::Applies => "applies",
            aegis_engine::FindingStatus::Undetermined => "undetermined",
        };
        let _ = writeln!(
            s,
            "  {:<14} {:<12} {:<8} {:>3}  {}",
            t.technique_id,
            status,
            t.severity.as_str(),
            t.score.residual,
            t.name
        );
    }
    for q in &a.questions {
        let _ = writeln!(
            s,
            "  ? {}.{}: {}",
            q.subject.asset_id, q.attribute, q.question
        );
    }
    s
}

/// Verdict, top 10 fixes and clearing facts (ADR 0026, 0027), for `assess --format text`.
fn review_text(r: &Review) -> String {
    use std::fmt::Write as _;
    let mut s = String::new();
    let label = match r.decision.verdict {
        Verdict::Go => "Go",
        Verdict::Conditional => "Go with conditions",
        Verdict::NoGo => "No-go",
        Verdict::NotAssessed => "Not assessed",
    };
    let _ = writeln!(
        s,
        "  decision: {label} (review version {})",
        r.decision.review_version
    );
    for x in &r.decision.reasons {
        let _ = match x {
            Reason::Blocker {
                technique_id,
                residual,
            } => {
                writeln!(s, "    blocker {technique_id} (residual {residual})")
            }
            Reason::AcceptedBlocker {
                technique_id,
                residual,
                acceptance_id,
                expires_on,
            } => writeln!(
                s,
                "    accepted blocker {technique_id} (residual {residual}, acceptance {acceptance_id} until {expires_on})"
            ),
            Reason::PossibleBlocker {
                technique_id,
                residual,
            } => {
                writeln!(
                    s,
                    "    possible blocker {technique_id} (residual {residual})"
                )
            }
            Reason::AssumedSensitivity => writeln!(s, "    data sensitivity was assumed"),
            Reason::StaleProfile { reasons } => {
                writeln!(s, "    profile is out of date: {}", reasons.join(", "))
            }
            Reason::RulesUnsigned => writeln!(s, "    rule set is unsigned"),
            Reason::StaleFacts { count, oldest_days } => {
                writeln!(
                    s,
                    "    {count} facts older than the review period (oldest {oldest_days} days)"
                )
            }
        };
    }
    if !r.fixes.is_empty() {
        let _ = writeln!(
            s,
            "  fix first (score drop if only that control is implemented):"
        );
    }
    for f in r.fixes.iter().take(10) {
        let _ = writeln!(
            s,
            "    {:<10} blockers cleared {:>2}  gain {:>3}  covers {:>2}  {}",
            f.mitigation_id, f.blockers_cleared, f.gain, f.covers, f.name
        );
    }
    if !r.clearing_facts.is_empty() {
        let _ = writeln!(s, "  answers that keep techniques off this profile:");
    }
    for c in &r.clearing_facts {
        let src = c
            .provenance
            .as_ref()
            .map_or("derived", |p| p.source.as_str());
        let _ = writeln!(
            s,
            "    {}.{} = {} ({src}) keeps {} techniques off",
            c.asset_id,
            c.attribute,
            c.value,
            c.techniques.len()
        );
    }
    s
}

/// The bundle files under a repository root, as (repository path, bytes).
pub(crate) fn read_bundle_dir(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, Fail> {
    let mut files = Vec::new();
    for p in [
        "rules/ruleset.yaml",
        "rules/vocabulary.yaml",
        "rules/coverage.yaml",
        "rules/signoff.yaml",
        "data/atlas/id-changes.yaml",
    ] {
        let full = dir.join(p);
        if full.exists() {
            files.push((p.to_owned(), read(&full, 8 * 1024 * 1024)?));
        }
    }
    let mapping = dir.join("rules/mapping");
    let entries = std::fs::read_dir(&mapping)
        .map_err(|e| Fail::invalid(format!("{}: {e}", mapping.display())))?;
    for e in entries {
        let e = e.map_err(Fail::runtime)?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".yaml") {
            files.push((
                format!("rules/mapping/{name}"),
                read(&e.path(), 8 * 1024 * 1024)?,
            ));
        }
    }
    files.sort();
    Ok(files)
}

/// Validate the bundle under `dir`.
#[allow(clippy::type_complexity)]
pub(crate) fn load_dir(
    dir: &Path,
) -> Result<
    (
        Vec<(String, Vec<u8>)>,
        Result<Bundle, aegis_engine::BundleError>,
    ),
    Fail,
> {
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    let files = read_bundle_dir(dir)?;
    let idc_bytes = files
        .iter()
        .find(|(p, _)| p == "data/atlas/id-changes.yaml")
        .map(|(_, b)| b.clone())
        .ok_or_else(|| Fail(BUNDLE, "data/atlas/id-changes.yaml: file is missing".into()))?;
    let idc = aegis_data::parse_id_changes(&idc_bytes, atlas)
        .map_err(|e| Fail(BUNDLE, format!("data/atlas/id-changes.yaml: {e}")))?;
    let result = aegis_engine::validate_bundle(&files, atlas, &idc);
    Ok((files, result))
}

fn rules_check(dir: &Path) -> Result<(), Fail> {
    let (_, result) = load_dir(dir)?;
    match result {
        Ok(b) => {
            println!(
                "rule set {} {}: {} active rules, no errors",
                b.rules.id(),
                b.rules.version(),
                b.rules.rules().len()
            );
            Ok(())
        }
        Err(e) => {
            print!("{e}");
            Err(Fail(BUNDLE, format!("{} errors", e.errors.len())))
        }
    }
}

fn rules_fingerprint(dir: &Path) -> Result<(), Fail> {
    let atlas = aegis_data::pinned().map_err(Fail::runtime)?;
    let (files, result) = load_dir(dir)?;
    println!("{}", aegis_engine::fingerprint(&files, &atlas.sha256_hex()));
    match result {
        Ok(b) => match &b.signoff {
            Some(s) => println!(
                "signed: {} {} approved by {} on {}",
                s.rule_set, s.version, s.approved_by, s.approved_on
            ),
            None => println!(
                "unsigned: no entry in rules/signoff.yaml matches {} {} and this fingerprint",
                b.rules.id(),
                b.rules.version()
            ),
        },
        Err(e) => {
            print!("{e}");
            return Err(Fail(BUNDLE, "the bundle is invalid".into()));
        }
    }
    Ok(())
}

fn tenant_create(name: String, admin_email: String, invite_days: u32) -> Result<(), Fail> {
    let self_hosted = std::env::var("AEGIS_EDITION").is_ok_and(|v| v == "self_hosted");
    if name.trim().is_empty() || name.chars().count() > 200 || !admin_email.contains('@') {
        return Err(Fail::invalid(
            "a name of 1 to 200 characters and an email address are required",
        ));
    }
    owner(|db| async move {
        if self_hosted && db.tenant_count().await.map_err(Fail::runtime)? > 0 {
            return Err(Fail::runtime(
                "self-hosted edition: a tenant already exists; refusing to create another",
            ));
        }
        let t = db
            .create_tenant_with(&name, &admin_email, invite_days)
            .await
            .map_err(Fail::runtime)?;
        println!("{}", t.tenant_id);
        Ok(())
    })
}

fn owner<F, Fut>(f: F) -> Result<(), Fail>
where
    F: FnOnce(aegis_db::OwnerDb) -> Fut,
    Fut: std::future::Future<Output = Result<(), Fail>>,
{
    let url = std::env::var("AEGIS_OWNER_DATABASE_URL")
        .map_err(|_| Fail::invalid("AEGIS_OWNER_DATABASE_URL is not set"))?;
    let url = secrecy::SecretString::from(url);
    let rt = tokio::runtime::Runtime::new().map_err(Fail::runtime)?;
    rt.block_on(async move {
        let db = aegis_db::OwnerDb::connect(&url)
            .await
            .map_err(|e| Fail::runtime(format!("cannot connect to the database: {}", e.code())))?;
        f(db).await
    })
}

#[cfg(test)]
mod hex_tests {
    #[test]
    fn hex32_round_trip_and_rejects() {
        let h = "00ff".repeat(16);
        let b = super::hex32(&h).unwrap();
        assert_eq!((b[0], b[1], b[31]), (0x00, 0xff, 0xff));
        assert!(super::hex32(&h.to_uppercase()).is_some());
        assert!(super::hex32(&h[..62]).is_none());
        assert!(super::hex32(&"zz".repeat(32)).is_none());
    }
}
