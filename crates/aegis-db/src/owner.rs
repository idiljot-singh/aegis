//! Owner-only work for `aegis-cli`: migrations and content loading (B12), tenant creation, purging
//! expired rows (B13), and the RLS coverage check. Connects as `aegis_owner`; never used by a server.

use aegis_data::{
    Atlas, CaseStudyType, DateGranularity, LifecyclePhase, Maturity, MitigationCategory, Platform,
    Reference,
};
use secrecy::{ExposeSecret, SecretString};
use serde_json::{Value, json};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::audit::{self, AuditAction, Outcome, Target};
use crate::engine::RuleSetInfo;
use crate::{Actor, DbError, TenantId};

/// Tables without `tenant_id` that are allowed to exist (B2: global and pre-sign-in).
pub const NON_TENANT_TABLES: &[&str] = &[
    "_sqlx_migrations",
    "atlas_case_studies",
    "atlas_mitigation_links",
    "atlas_mitigations",
    "atlas_tactics",
    "atlas_techniques",
    "atlas_versions",
    "login_attempts",
    "rule_sets",
    "signoffs",
];

/// The owner's database handle.
#[derive(Debug, Clone)]
pub struct OwnerDb {
    pool: PgPool,
}

/// What `migrate` did, for the CLI to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrateReport {
    /// Migrations recorded as applied after the run.
    pub migrations_applied: i64,
    /// True when the ATLAS release was inserted by this run (false: already present).
    pub atlas_loaded: bool,
    /// The release.
    pub atlas_release: String,
    /// True when the rule set row was inserted by this run.
    pub rule_set_loaded: bool,
    /// True when the sign-off row was inserted by this run.
    pub signoff_loaded: bool,
}

/// A tenant created by the CLI.
#[derive(Debug, Clone, Copy)]
pub struct CreatedTenant {
    /// The tenant.
    pub tenant_id: TenantId,
    /// The first admin's invitation.
    pub invitation_id: Uuid,
}

/// One `crosswalks/signoff.yaml` entry as stored in `signoffs`.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct CrosswalkSignoffRow {
    pub content_id: String,
    pub version: String,
    /// The crosswalk fingerprint.
    pub bundle_sha256: [u8; 32],
    pub atlas_release: String,
    pub approved_by: String,
    pub approved_on: chrono::NaiveDate,
    pub review_sheet: String,
}

impl OwnerDb {
    /// Connect as `aegis_owner` (small pool).
    pub async fn connect(url: &SecretString) -> Result<OwnerDb, DbError> {
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(url.expose_secret())
            .await?;
        Ok(OwnerDb { pool })
    }

    /// B12: apply migrations, load the pinned ATLAS release, the rule set and its sign-off, then
    /// fail if any per-tenant table lacks row-level security. Idempotent.
    pub async fn migrate(
        &self,
        atlas: &Atlas,
        rule_set: Option<&RuleSetInfo>,
    ) -> Result<MigrateReport, DbError> {
        sqlx::migrate!("../../migrations").run(&self.pool).await?;
        let migrations_applied: i64 =
            sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success")
                .fetch_one(&self.pool)
                .await?;
        let atlas_loaded = self.load_atlas(atlas).await?;
        let (rule_set_loaded, signoff_loaded) = match rule_set {
            Some(r) => self.load_rule_set(r).await?,
            None => (false, false),
        };
        let problems = self.rls_coverage_problems().await?;
        if !problems.is_empty() {
            return Err(DbError::Migration(format!(
                "row-level security missing: {}",
                problems.join(", ")
            )));
        }
        Ok(MigrateReport {
            migrations_applied,
            atlas_loaded,
            atlas_release: atlas.release().to_owned(),
            rule_set_loaded,
            signoff_loaded,
        })
    }

    async fn load_atlas(&self, atlas: &Atlas) -> Result<bool, DbError> {
        let sha = decode_hex(&atlas.sha256_hex())?;
        let existing: Option<Vec<u8>> =
            sqlx::query_scalar("SELECT sha256 FROM atlas_versions WHERE release = $1")
                .bind(atlas.release())
                .fetch_optional(&self.pool)
                .await?;
        if let Some(s) = existing {
            return if s == sha {
                Ok(false)
            } else {
                Err(DbError::Migration(format!(
                    "release {} already loaded with different content",
                    atlas.release()
                )))
            };
        }
        let mut tx = self.pool.begin().await?;
        insert_atlas(&mut tx, atlas, &sha).await?;
        tx.commit().await?;
        Ok(true)
    }

    async fn load_rule_set(&self, r: &RuleSetInfo) -> Result<(bool, bool), DbError> {
        let mut tx = self.pool.begin().await?;
        let rs = sqlx::query(
            "INSERT INTO rule_sets (bundle_sha256, id, version, title, atlas_release, vocabulary_version)
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (bundle_sha256) DO NOTHING",
        )
        .bind(&r.bundle_sha256[..])
        .bind(&r.id)
        .bind(&r.version)
        .bind(&r.title)
        .bind(&r.atlas_release)
        .bind(i32::try_from(r.vocabulary_version).map_err(|_| DbError::Migration("vocabulary version".into()))?)
        .execute(&mut *tx)
        .await?
        .rows_affected()
            == 1;
        let mut so = false;
        if let Some(s) = &r.signoff {
            let existing: Option<Vec<u8>> = sqlx::query_scalar(
                "SELECT bundle_sha256 FROM signoffs
                 WHERE content_kind = 'rule_set' AND content_id = $1 AND version = $2",
            )
            .bind(&r.id)
            .bind(&r.version)
            .fetch_optional(&mut *tx)
            .await?;
            match existing {
                Some(b) if b[..] != r.bundle_sha256[..] => {
                    return Err(DbError::Migration(format!(
                        "sign-off for rule set {} {} already recorded with a different fingerprint",
                        r.id, r.version
                    )));
                }
                Some(_) => {}
                None => {
                    sqlx::query(
                        "INSERT INTO signoffs (content_kind, content_id, version, bundle_sha256, atlas_release,
                           approved_by, approved_on, review_sheet)
                         VALUES ('rule_set', $1, $2, $3, $4, $5, $6, $7)",
                    )
                    .bind(&r.id)
                    .bind(&r.version)
                    .bind(&r.bundle_sha256[..])
                    .bind(&r.atlas_release)
                    .bind(&s.approved_by)
                    .bind(s.approved_on)
                    .bind(&s.review_sheet)
                    .execute(&mut *tx)
                    .await?;
                    so = true;
                }
            }
        }
        tx.commit().await?;
        Ok((rs, so))
    }

    /// Record crosswalk sign-offs (`content_kind = 'crosswalk'`). Idempotent: a row already stored
    /// with the same fingerprint is left alone, one with a different fingerprint is refused.
    /// Returns how many rows were inserted.
    pub async fn load_crosswalk_signoffs(
        &self,
        rows: &[CrosswalkSignoffRow],
    ) -> Result<u64, DbError> {
        let mut tx = self.pool.begin().await?;
        let mut inserted = 0;
        for r in rows {
            let existing: Option<Vec<u8>> = sqlx::query_scalar(
                "SELECT bundle_sha256 FROM signoffs
                 WHERE content_kind = 'crosswalk' AND content_id = $1 AND version = $2",
            )
            .bind(&r.content_id)
            .bind(&r.version)
            .fetch_optional(&mut *tx)
            .await?;
            match existing {
                Some(b) if b[..] != r.bundle_sha256[..] => {
                    return Err(DbError::Migration(format!(
                        "sign-off for crosswalk {} {} already recorded with a different fingerprint",
                        r.content_id, r.version
                    )));
                }
                Some(_) => {}
                None => {
                    sqlx::query(
                        "INSERT INTO signoffs (content_kind, content_id, version, bundle_sha256, atlas_release,
                           approved_by, approved_on, review_sheet)
                         VALUES ('crosswalk', $1, $2, $3, $4, $5, $6, $7)",
                    )
                    .bind(&r.content_id)
                    .bind(&r.version)
                    .bind(&r.bundle_sha256[..])
                    .bind(&r.atlas_release)
                    .bind(&r.approved_by)
                    .bind(r.approved_on)
                    .bind(&r.review_sheet)
                    .execute(&mut *tx)
                    .await?;
                    inserted += 1;
                }
            }
        }
        tx.commit().await?;
        Ok(inserted)
    }

    /// Tables that hold tenant data without RLS, `FORCE` and a policy, plus tables without
    /// `tenant_id` that are not in [`NON_TENANT_TABLES`]. Empty means safe.
    pub async fn rls_coverage_problems(&self) -> Result<Vec<String>, DbError> {
        let mut problems: Vec<String> = sqlx::query_scalar(
            "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = 'public' AND c.relkind = 'r'
               AND (EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped)
                    OR c.relname = 'tenants')
               AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity
                    OR NOT EXISTS (SELECT 1 FROM pg_policy p WHERE p.polrelid = c.oid))
             ORDER BY 1",
        )
        .fetch_all(&self.pool)
        .await?;
        let unlisted: Vec<String> = sqlx::query_scalar(
            "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND c.relname <> 'tenants'
               AND NOT EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped)
               AND NOT (c.relname = ANY ($1))
             ORDER BY 1",
        )
        .bind(NON_TENANT_TABLES)
        .fetch_all(&self.pool)
        .await?;
        problems.extend(
            unlisted
                .into_iter()
                .map(|t| format!("{t} (no tenant_id and not a known global table)")),
        );
        Ok(problems)
    }

    /// [`OwnerDb::create_tenant_with`] with the default 7-day invitation.
    pub async fn create_tenant(
        &self,
        name: &str,
        admin_email: &str,
    ) -> Result<CreatedTenant, DbError> {
        self.create_tenant_with(name, admin_email, 7).await
    }

    /// Number of tenants (the owner role bypasses row-level security). Used by the self-hosted
    /// one-tenant check.
    pub async fn tenant_count(&self) -> Result<i64, DbError> {
        Ok(sqlx::query_scalar("SELECT count(*) FROM tenants")
            .fetch_one(&self.pool)
            .await?)
    }

    /// `aegis-cli tenant create`: the tenant plus an admin invitation valid `invite_days` days,
    /// audit `tenant.create` with actor `system`, in one transaction.
    pub async fn create_tenant_with(
        &self,
        name: &str,
        admin_email: &str,
        invite_days: u32,
    ) -> Result<CreatedTenant, DbError> {
        let days = i32::try_from(invite_days).unwrap_or(i32::MAX);
        let tenant_id = TenantId(Uuid::now_v7());
        let invitation_id = Uuid::now_v7();
        let mut tx = self.pool.begin().await?;
        sqlx::query("SELECT set_config('aegis.tenant_id', $1::text, true)")
            .bind(tenant_id.0.to_string())
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO tenants (id, name) VALUES ($1, $2)")
            .bind(tenant_id)
            .bind(name)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO invitations (id, tenant_id, email, role, expires_at)
             VALUES ($1, $2, $3, 'admin', now() + make_interval(days => $4))",
        )
        .bind(invitation_id)
        .bind(tenant_id)
        .bind(admin_email)
        .bind(days)
        .execute(&mut *tx)
        .await?;
        audit::insert(
            &mut tx,
            tenant_id,
            &Actor::system(),
            AuditAction::TenantCreate,
            Some(Target::new("tenant", tenant_id)),
            Outcome::Success,
            json!({ "name": name, "invitation_id": invitation_id }),
        )
        .await?;
        tx.commit().await?;
        Ok(CreatedTenant {
            tenant_id,
            invitation_id,
        })
    }

    /// B13: delete expired sessions and login attempts, and import runs older than 90 days
    /// (phase 2b Part D; confirmed facts keep their `source_ref`). Returns (sessions, login
    /// attempts, import runs).
    pub async fn purge_expired(&self) -> Result<(u64, u64, u64), DbError> {
        let s = sqlx::query(
            "DELETE FROM sessions WHERE expires_at <= now() OR idle_expires_at <= now()",
        )
        .execute(&self.pool)
        .await?;
        let l = sqlx::query("DELETE FROM login_attempts WHERE expires_at <= now()")
            .execute(&self.pool)
            .await?;
        let i =
            sqlx::query("DELETE FROM import_runs WHERE created_at < now() - interval '90 days'")
                .execute(&self.pool)
                .await?;
        Ok((s.rows_affected(), l.rows_affected(), i.rows_affected()))
    }
}

fn decode_hex(s: &str) -> Result<Vec<u8>, DbError> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(DbError::Migration("bad SHA-256".into()));
    }
    bytes
        .chunks(2)
        .map(|c| {
            std::str::from_utf8(c)
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
                .ok_or_else(|| DbError::Migration("bad SHA-256".into()))
        })
        .collect()
}

fn refs(r: &[Reference]) -> Value {
    Value::Array(
        r.iter()
            .map(|r| json!({ "id": r.id, "title": r.title, "url": r.url }))
            .collect(),
    )
}

fn platform(p: Platform) -> &'static str {
    match p {
        Platform::Enterprise => "Enterprise",
        Platform::PredictiveAi => "Predictive AI",
        Platform::GenerativeAi => "Generative AI",
        Platform::AgenticAi => "Agentic AI",
    }
}

fn maturity(m: Maturity) -> &'static str {
    match m {
        Maturity::Feasible => "Feasible",
        Maturity::Demonstrated => "Demonstrated",
        Maturity::Realized => "Realized",
    }
}

fn category(c: MitigationCategory) -> &'static str {
    match c {
        MitigationCategory::Policy => "Policy",
        MitigationCategory::TechnicalAi => "Technical - AI",
        MitigationCategory::TechnicalCyber => "Technical - Cyber",
    }
}

fn phase(p: LifecyclePhase) -> &'static str {
    match p {
        LifecyclePhase::BusinessAndDataUnderstanding => "Business and Data Understanding",
        LifecyclePhase::DataPreparation => "Data Preparation",
        LifecyclePhase::AiModelEngineering => "AI Model Engineering",
        LifecyclePhase::AiModelEvaluation => "AI Model Evaluation",
        LifecyclePhase::Deployment => "Deployment",
        LifecyclePhase::MonitoringAndMaintenance => "Monitoring and Maintenance",
    }
}

fn granularity(g: DateGranularity) -> &'static str {
    match g {
        DateGranularity::Year => "Year",
        DateGranularity::Month => "Month",
        DateGranularity::Day => "Day",
    }
}

async fn insert_atlas(
    tx: &mut Transaction<'static, Postgres>,
    a: &Atlas,
    sha: &[u8],
) -> Result<(), DbError> {
    let c: &mut PgConnection = tx;
    let release = a.release();
    sqlx::query("INSERT INTO atlas_versions (release, format_version, sha256, modified) VALUES ($1, $2, $3, $4)")
        .bind(release)
        .bind(a.format_version())
        .bind(sha)
        .bind(a.modified())
        .execute(&mut *c)
        .await?;
    for (i, t) in a.tactics().enumerate() {
        sqlx::query(
            "INSERT INTO atlas_tactics (release, id, position, name, description, refs, created, modified)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(release)
        .bind(t.id.as_str())
        .bind(i32::try_from(i + 1).map_err(|_| DbError::Migration("too many tactics".into()))?)
        .bind(&t.name)
        .bind(&t.description)
        .bind(refs(&t.references))
        .bind(t.created)
        .bind(t.modified)
        .execute(&mut *c)
        .await?;
    }
    // Ascending ID order puts each parent before its sub-techniques.
    for t in a.techniques() {
        sqlx::query(
            "INSERT INTO atlas_techniques (release, id, parent_id, name, description, refs, maturity,
               platforms, tactic_ids, created, modified)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(release)
        .bind(t.id.as_str())
        .bind(t.parent.as_ref().map(|p| p.as_str()))
        .bind(&t.name)
        .bind(&t.description)
        .bind(refs(&t.references))
        .bind(maturity(t.maturity))
        .bind(t.platforms.iter().map(|p| platform(*p)).collect::<Vec<_>>())
        .bind(t.tactics.iter().map(|x| x.as_str()).collect::<Vec<_>>())
        .bind(t.created)
        .bind(t.modified)
        .execute(&mut *c)
        .await?;
    }
    for m in a.mitigations() {
        sqlx::query(
            "INSERT INTO atlas_mitigations (release, id, name, description, refs, categories,
               lifecycle_phases, created, modified)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(release)
        .bind(m.id.as_str())
        .bind(&m.name)
        .bind(&m.description)
        .bind(refs(&m.references))
        .bind(
            m.categories
                .iter()
                .map(|x| category(*x))
                .collect::<Vec<_>>(),
        )
        .bind(
            m.lifecycle_phases
                .iter()
                .map(|x| phase(*x))
                .collect::<Vec<_>>(),
        )
        .bind(m.created)
        .bind(m.modified)
        .execute(&mut *c)
        .await?;
    }
    for l in a.mitigation_links() {
        sqlx::query(
            "INSERT INTO atlas_mitigation_links (release, mitigation_id, technique_id, description)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(release)
        .bind(l.mitigation.as_str())
        .bind(l.technique.as_str())
        .bind(&l.description)
        .execute(&mut *c)
        .await?;
    }
    for s in a.case_studies() {
        let procedure: Vec<Value> = s
            .procedure
            .iter()
            .map(|p| {
                json!({
                    "step_id": p.step_id,
                    "technique_id": p.technique.as_str(),
                    "tactic_id": p.tactic.as_str(),
                    "description": p.description,
                    "leads_to": p.leads_to,
                })
            })
            .collect();
        let technique_ids: Vec<&str> = s
            .procedure
            .iter()
            .map(|p| p.technique.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        sqlx::query(
            "INSERT INTO atlas_case_studies (release, id, name, description, refs, kind, target, actor,
               reporter, start_date, start_granularity, end_date, end_granularity, procedure,
               technique_ids, created, modified)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)",
        )
        .bind(release)
        .bind(s.id.as_str())
        .bind(&s.name)
        .bind(&s.description)
        .bind(refs(&s.references))
        .bind(match s.kind {
            CaseStudyType::Exercise => "Exercise",
            CaseStudyType::Incident => "Incident",
        })
        .bind(&s.target)
        .bind(&s.actor)
        .bind(&s.reporter)
        .bind(s.start.date)
        .bind(granularity(s.start.granularity))
        .bind(s.end.map(|e| e.date))
        .bind(s.end.map(|e| granularity(e.granularity)))
        .bind(Value::Array(procedure))
        .bind(&technique_ids)
        .bind(s.created)
        .bind(s.modified)
        .execute(&mut *c)
        .await?;
    }
    Ok(())
}
