#![forbid(unsafe_code)]
// Query rows are decoded into tuples that mirror the SELECT list.
#![allow(clippy::type_complexity)]
//! The only door to PostgreSQL (ADR 0002, ADR 0004). Every piece of customer work runs inside a
//! [`TenantTx`]: a transaction that names the tenant with a transaction-local setting, so
//! row-level security hides every other tenant's rows. The pool is private.
//!
//! Shared operations (handoff Part B10) live in the modules below so the API, MCP server and CLI
//! behave the same. Every write operation takes an [`Actor`] and writes its audit entry in the
//! same transaction.

pub mod assessments;
pub mod assets;
pub mod atlas;
pub mod audit;
pub mod authz;
pub mod controls;
pub mod engine;
mod error;
pub mod evidence;
pub mod imports;
pub mod owner;
pub mod pre_auth;
pub mod review;
pub mod risk;
pub mod sessions;
pub mod tenancy;
pub mod tokens;
pub mod views;

use std::marker::PhantomData;
use std::net::IpAddr;
use std::time::Duration;

use secrecy::{ExposeSecret, SecretString};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

pub use error::DbError;
pub use owner::OwnerDb;
pub use pre_auth::PreAuth;

macro_rules! id_type {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize, sqlx::Type)]
        #[sqlx(transparent)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}
id_type!(
    /// A tenant ID.
    TenantId
);
id_type!(
    /// A user ID (one row per person per tenant, ADR 0018).
    UserId
);
id_type!(
    /// An API token ID.
    TokenId
);

/// Who is acting, for the audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    /// A signed-in person.
    User,
    /// A script or AI client with an API token.
    ApiToken,
    /// The operator's CLI or the system itself.
    System,
}

/// The caller of a write operation.
#[derive(Debug, Clone)]
pub struct Actor {
    /// Kind.
    pub kind: ActorKind,
    /// The user, or the token's owner.
    pub user_id: Option<UserId>,
    /// The token, for `ApiToken`.
    pub token_id: Option<TokenId>,
    /// The request ID.
    pub request_id: Option<Uuid>,
    /// Client IP.
    pub ip: Option<IpAddr>,
    /// Client user agent; truncated to 200 characters when recorded.
    pub user_agent: Option<String>,
}

impl Actor {
    /// The system actor (CLI, worker).
    pub fn system() -> Self {
        Self {
            kind: ActorKind::System,
            user_id: None,
            token_id: None,
            request_id: None,
            ip: None,
            user_agent: None,
        }
    }
}

/// One page request. `after` is the ID of the last row of the previous page (the API wraps it in
/// an opaque cursor).
#[derive(Debug, Clone, Copy, Default)]
pub struct PageReq {
    /// 1 to 200; 0 means the default of 50.
    pub limit: u32,
    /// Keyset cursor: the last row's ID.
    pub after: Option<Uuid>,
}

impl PageReq {
    pub(crate) fn fetch(&self) -> i64 {
        i64::from(self.limit_clamped()) + 1
    }
    fn limit_clamped(&self) -> u32 {
        if self.limit == 0 {
            50
        } else {
            self.limit.min(200)
        }
    }
}

/// One page of results.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Page<T> {
    /// Rows.
    pub items: Vec<T>,
    /// ID of the last row when more rows exist.
    pub next: Option<Uuid>,
}

impl<T> Page<T> {
    /// Build from `limit + 1` fetched rows.
    pub(crate) fn from_rows(mut rows: Vec<T>, req: PageReq, id: impl Fn(&T) -> Uuid) -> Self {
        let limit = req.limit_clamped() as usize;
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next = if more { rows.last().map(id) } else { None };
        Self { items: rows, next }
    }
}

/// Pool settings.
#[derive(Debug, Clone)]
pub struct DbOptions {
    /// Pool size (`AEGIS_DB_MAX_CONNECTIONS`, default 20).
    pub max_connections: u32,
    /// How long to wait for a free connection (5 s).
    pub acquire_timeout: Duration,
}

impl Default for DbOptions {
    fn default() -> Self {
        Self {
            max_connections: 20,
            acquire_timeout: Duration::from_secs(5),
        }
    }
}

impl DbOptions {
    /// Defaults, with `AEGIS_DB_MAX_CONNECTIONS` applied when it parses.
    pub fn from_env() -> Self {
        let mut o = Self::default();
        if let Some(n) = std::env::var("AEGIS_DB_MAX_CONNECTIONS")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|n| *n >= 1)
        {
            o.max_connections = n;
        }
        o
    }
}

/// The server's database handle, connected as `aegis_app`.
#[derive(Debug, Clone)]
pub struct Db {
    pool: PgPool,
}

impl Db {
    /// Connects as aegis_app. Fails if the role is superuser, has BYPASSRLS, or owns any table in `public`.
    pub async fn connect(url: &SecretString, opts: DbOptions) -> Result<Db, DbError> {
        let pool = PgPoolOptions::new()
            .max_connections(opts.max_connections)
            .acquire_timeout(opts.acquire_timeout)
            .connect(url.expose_secret())
            .await?;
        let (superuser, bypass, owns): (bool, bool, i64) = sqlx::query_as(
            "SELECT r.rolsuper, r.rolbypassrls,
                    (SELECT count(*) FROM pg_class c
                     WHERE c.relnamespace = 'public'::regnamespace AND c.relowner = r.oid)
             FROM pg_roles r WHERE r.rolname = current_user",
        )
        .fetch_one(&pool)
        .await?;
        if superuser {
            return Err(DbError::UnsafeRole("role is superuser"));
        }
        if bypass {
            return Err(DbError::UnsafeRole("role has BYPASSRLS"));
        }
        if owns > 0 {
            return Err(DbError::UnsafeRole("role owns objects in schema public"));
        }
        Ok(Db { pool })
    }

    /// Opens a transaction for one tenant.
    pub async fn begin_tenant(&self, tenant: TenantId) -> Result<TenantTx<'_>, DbError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "SELECT set_config('aegis.tenant_id', $1::text, true), set_config('statement_timeout', '5000', true)",
        )
        .bind(tenant.0.to_string())
        .execute(&mut *tx)
        .await?;
        Ok(TenantTx {
            tx,
            tenant,
            _db: PhantomData,
        })
    }

    /// Opens a transaction with no tenant set, for global tables only (ATLAS, rule sets).
    pub async fn begin_global(&self) -> Result<GlobalTx<'_>, DbError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SELECT set_config('statement_timeout', '5000', true)")
            .execute(&mut *tx)
            .await?;
        Ok(GlobalTx {
            tx,
            _db: PhantomData,
        })
    }

    /// The pre-sign-in functions and the login_attempts table, each in its own short transaction.
    pub fn pre_auth(&self) -> PreAuth<'_> {
        PreAuth { pool: &self.pool }
    }

    /// For /readyz.
    pub async fn ping(&self) -> Result<(), DbError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
}

/// A transaction for one tenant. Dropping it without [`TenantTx::commit`] rolls back.
#[derive(Debug)]
pub struct TenantTx<'a> {
    tx: Transaction<'static, Postgres>,
    tenant: TenantId,
    _db: PhantomData<&'a Db>,
}

impl TenantTx<'_> {
    /// The tenant this transaction is for.
    pub fn tenant(&self) -> TenantId {
        self.tenant
    }

    /// Commit.
    pub async fn commit(self) -> Result<(), DbError> {
        self.tx.commit().await?;
        Ok(())
    }

    pub(crate) fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Raw connection for the isolation tests only.
    #[cfg(feature = "testing")]
    pub fn raw(&mut self) -> &mut PgConnection {
        &mut self.tx
    }
}

/// A transaction with no tenant set: global tables are readable, every per-tenant table is empty.
#[derive(Debug)]
pub struct GlobalTx<'a> {
    tx: Transaction<'static, Postgres>,
    _db: PhantomData<&'a Db>,
}

impl GlobalTx<'_> {
    /// Commit (reads only; dropping is equivalent).
    pub async fn commit(self) -> Result<(), DbError> {
        self.tx.commit().await?;
        Ok(())
    }

    pub(crate) fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Raw connection for the isolation tests only.
    #[cfg(feature = "testing")]
    pub fn raw(&mut self) -> &mut PgConnection {
        &mut self.tx
    }
}

/// SHA-256.
pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).into()
}

/// Lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 32 bytes from the operating system generator, as base64url without padding (43 characters).
pub(crate) fn random_token() -> Result<String, DbError> {
    use base64::Engine as _;
    use rand::TryRng as _;
    let mut buf = [0u8; 32];
    rand::rngs::SysRng
        .try_fill_bytes(&mut buf)
        .map_err(|_| DbError::Internal("operating system random generator failed".into()))?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf))
}

/// Truncate to `n` characters.
pub(crate) fn trunc(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Escape `%`, `_` and `\` for ILIKE and wrap in `%`.
pub(crate) fn like_pattern(q: &str) -> String {
    let mut s = String::with_capacity(q.len() + 2);
    s.push('%');
    for c in q.chars() {
        if matches!(c, '%' | '_' | '\\') {
            s.push('\\');
        }
        s.push(c);
    }
    s.push('%');
    s
}
