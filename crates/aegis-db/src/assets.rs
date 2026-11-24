//! Assets, their attributes and links (handoff B6, B10).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::audit::{self, AuditAction, Outcome, Target};
use crate::engine::Engine;
use crate::{Actor, DbError, Page, PageReq, TenantTx, UserId, like_pattern};

const MAX_LIVE_ASSETS: i64 = 10_000;
const MAX_OUTGOING_LINKS: i64 = 100;
const MAX_ATTRIBUTES_PER_CALL: usize = 100;
/// Audit details must stay under the 16 KiB check; above this, attribute values are left out.
const MAX_DETAILS_BYTES: usize = 15_000;

/// `{ id, type, name }`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct AssetRef {
    pub id: Uuid,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    pub asset_type: String,
    pub name: String,
}

/// One attribute.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct Attribute {
    pub name: String,
    pub value: Value,
    pub source: String,
    pub source_ref: Option<String>,
    pub set_by_user_id: Option<Uuid>,
    pub set_by_token_id: Option<Uuid>,
    pub set_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub confirmed_by_user_id: Option<Uuid>,
}

/// An asset. `attributes` is empty in list results.
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
#[allow(missing_docs)]
pub struct Asset {
    pub id: Uuid,
    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    pub asset_type: String,
    pub name: String,
    pub description: String,
    pub owner_user_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub origin: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(skip)]
    pub attributes: Vec<Attribute>,
}

/// A link with both ends.
#[derive(Debug, Clone, serde::Serialize)]
#[allow(missing_docs)]
pub struct AssetLink {
    pub id: Uuid,
    pub from: AssetRef,
    pub rel: String,
    pub to: AssetRef,
    pub created_at: DateTime<Utc>,
}

/// How an asset entered AEGIS (`origin`) and where an attribute came from (`source`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Source {
    Manual,
    Api,
    Mcp,
    Scan,
    Discovery,
    Import,
}

impl Source {
    /// Stored spelling. `Import` is not a valid asset origin (the database refuses it).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Api => "api",
            Self::Mcp => "mcp",
            Self::Scan => "scan",
            Self::Discovery => "discovery",
            Self::Import => "import",
        }
    }
}

/// A new asset. Attribute values are validated by the engine's vocabulary.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct NewAsset {
    pub asset_type: String,
    pub name: String,
    pub description: String,
    pub owner_user_id: Option<UserId>,
    pub tags: Vec<String>,
    pub attributes: BTreeMap<String, Value>,
    /// `origin` of the asset and `source` of its attributes.
    pub source: Source,
}

/// Changes to an asset. `None` leaves a field as it is.
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct AssetPatch {
    pub name: Option<String>,
    pub description: Option<String>,
    pub owner_user_id: Option<Option<UserId>>,
    pub tags: Option<Vec<String>>,
}

/// Filters for [`list_assets`].
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct AssetFilter {
    pub asset_type: Option<String>,
    /// Matched against the name with ILIKE after escaping.
    pub q: Option<String>,
    pub owner_user_id: Option<UserId>,
    pub tag: Option<String>,
}

/// Link direction for [`list_links`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(missing_docs)]
pub enum Direction {
    #[default]
    Outgoing,
    Incoming,
}

fn validate_attrs(
    engine: &dyn Engine,
    asset_type: &str,
    attrs: &BTreeMap<String, Option<Value>>,
) -> Result<BTreeMap<String, Option<Value>>, DbError> {
    if attrs.len() > MAX_ATTRIBUTES_PER_CALL {
        return Err(DbError::invalid(
            "validation_failed",
            "attributes: at most 100 entries",
        ));
    }
    let mut out = BTreeMap::new();
    let mut errors = Vec::new();
    for (name, v) in attrs {
        match v {
            None => {
                out.insert(name.clone(), None);
            }
            Some(v) => match engine.validate_attribute(asset_type, name, v) {
                Ok(n) => {
                    out.insert(name.clone(), Some(n));
                }
                Err(m) => errors.push(format!("attributes.{}: {m}", crate::trunc(name, 64))),
            },
        }
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(DbError::invalid("validation_failed", errors.join("; ")))
    }
}

async fn owner_exists(tx: &mut TenantTx<'_>, owner: Option<UserId>) -> Result<(), DbError> {
    if let Some(u) = owner {
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE id = $1")
            .bind(u)
            .fetch_one(tx.conn())
            .await?;
        if n == 0 {
            return Err(DbError::NotFound);
        }
    }
    Ok(())
}

/// Writes `changes` and returns `[{name, old, new}]` for the ones that changed.
async fn write_attributes(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    asset_id: Uuid,
    changes: &BTreeMap<String, Option<Value>>,
    source: Source,
    source_ref: Option<&str>,
) -> Result<Vec<Value>, DbError> {
    let old: Vec<(String, Value)> =
        sqlx::query_as("SELECT name, value FROM asset_attributes WHERE asset_id = $1")
            .bind(asset_id)
            .fetch_all(tx.conn())
            .await?;
    let old: BTreeMap<String, Value> = old.into_iter().collect();
    let mut changed = Vec::new();
    for (name, new) in changes {
        let before = old.get(name);
        if before == new.as_ref() {
            continue;
        }
        match new {
            None => {
                sqlx::query("DELETE FROM asset_attributes WHERE asset_id = $1 AND name = $2")
                    .bind(asset_id)
                    .bind(name)
                    .execute(tx.conn())
                    .await?;
            }
            Some(v) => {
                sqlx::query(
                    "INSERT INTO asset_attributes (asset_id, name, value, source, set_by_user_id, set_by_token_id, source_ref)
                     VALUES ($1, $2, $3, $4, $5, $6, $7)
                     ON CONFLICT (tenant_id, asset_id, name) DO UPDATE
                     SET value = EXCLUDED.value, source = EXCLUDED.source, source_ref = EXCLUDED.source_ref,
                         set_by_user_id = EXCLUDED.set_by_user_id,
                         set_by_token_id = EXCLUDED.set_by_token_id, set_at = now(),
                         confirmed_at = NULL, confirmed_by_user_id = NULL",
                )
                .bind(asset_id)
                .bind(name)
                .bind(v)
                .bind(source.as_str())
                .bind(actor.user_id)
                .bind(actor.token_id)
                .bind(source_ref)
                .execute(tx.conn())
                .await?;
            }
        }
        changed.push(json!({ "name": name, "old": before, "new": new }));
    }
    Ok(changed)
}

fn bounded_details(mut details: Value) -> Value {
    if details.to_string().len() > MAX_DETAILS_BYTES {
        if let Some(list) = details.get_mut("attributes").and_then(Value::as_array_mut) {
            for c in list.iter_mut() {
                if let Some(o) = c.as_object_mut() {
                    o.remove("old");
                    o.remove("new");
                }
            }
        }
        if let Some(o) = details.as_object_mut() {
            o.insert("values_omitted".into(), Value::Bool(true));
        }
    }
    details
}

/// Register an asset with its initial attributes; audit `asset.create`.
pub async fn create_asset(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    engine: &dyn Engine,
    a: &NewAsset,
) -> Result<Asset, DbError> {
    let attrs: BTreeMap<String, Option<Value>> = a
        .attributes
        .iter()
        .map(|(k, v)| (k.clone(), Some(v.clone())))
        .collect();
    let attrs = validate_attrs(engine, &a.asset_type, &attrs)?;
    owner_exists(tx, a.owner_user_id).await?;
    let live: i64 = sqlx::query_scalar("SELECT count(*) FROM assets WHERE deleted_at IS NULL")
        .fetch_one(tx.conn())
        .await?;
    if live >= MAX_LIVE_ASSETS {
        return Err(DbError::Conflict("quota_exceeded"));
    }
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO assets (id, type, name, description, owner_user_id, tags, origin)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(&a.asset_type)
    .bind(&a.name)
    .bind(&a.description)
    .bind(a.owner_user_id)
    .bind(&a.tags)
    .bind(a.source.as_str())
    .execute(tx.conn())
    .await?;
    write_attributes(tx, actor, id, &attrs, a.source, None).await?;
    audit::record(
        tx,
        actor,
        AuditAction::AssetCreate,
        Some(Target::new("asset", id)),
        Outcome::Success,
        json!({ "type": a.asset_type, "attributes": attrs.keys().collect::<Vec<_>>() }),
    )
    .await?;
    get_asset(tx, id).await
}

/// A live asset with its attributes.
pub async fn get_asset(tx: &mut TenantTx<'_>, id: Uuid) -> Result<Asset, DbError> {
    let mut a: Asset = sqlx::query_as(
        "SELECT id, type, name, description, owner_user_id, tags, origin, created_at, updated_at
         FROM assets WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    a.attributes = sqlx::query_as(
        "SELECT name, value, source, source_ref, set_by_user_id, set_by_token_id, set_at,
                confirmed_at, confirmed_by_user_id
         FROM asset_attributes WHERE asset_id = $1 ORDER BY name",
    )
    .bind(id)
    .fetch_all(tx.conn())
    .await?;
    Ok(a)
}

/// Live assets by `created_at`, `id`, without attributes.
pub async fn list_assets(
    tx: &mut TenantTx<'_>,
    f: &AssetFilter,
    page: PageReq,
) -> Result<Page<Asset>, DbError> {
    let rows: Vec<Asset> = sqlx::query_as(
        "SELECT id, type, name, description, owner_user_id, tags, origin, created_at, updated_at
         FROM assets
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR type = $1)
           AND ($2::text IS NULL OR name ILIKE $2)
           AND ($3::uuid IS NULL OR owner_user_id = $3)
           AND ($4::text IS NULL OR $4 = ANY (tags))
           AND ($5::uuid IS NULL OR (created_at, id) > (SELECT created_at, id FROM assets WHERE id = $5))
         ORDER BY created_at, id LIMIT $6",
    )
    .bind(&f.asset_type)
    .bind(f.q.as_deref().map(like_pattern))
    .bind(f.owner_user_id)
    .bind(&f.tag)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    Ok(Page::from_rows(rows, page, |a| a.id))
}

/// Change name, description, owner or tags; audit `asset.update` with the changed fields.
pub async fn update_asset(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    id: Uuid,
    p: &AssetPatch,
) -> Result<Asset, DbError> {
    let old: Asset = sqlx::query_as(
        "SELECT id, type, name, description, owner_user_id, tags, origin, created_at, updated_at
         FROM assets WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    if let Some(o) = p.owner_user_id {
        owner_exists(tx, o).await?;
    }
    let name = p.name.clone().unwrap_or_else(|| old.name.clone());
    let description = p
        .description
        .clone()
        .unwrap_or_else(|| old.description.clone());
    let owner = p
        .owner_user_id
        .map_or(old.owner_user_id, |o| o.map(|u| u.0));
    let tags = p.tags.clone().unwrap_or_else(|| old.tags.clone());
    let mut details = serde_json::Map::new();
    if name != old.name {
        details.insert("name".into(), json!({ "old": old.name, "new": name }));
    }
    if description != old.description {
        details.insert("description".into(), json!({ "changed": true }));
    }
    if owner != old.owner_user_id {
        details.insert(
            "owner_user_id".into(),
            json!({ "old": old.owner_user_id, "new": owner }),
        );
    }
    if tags != old.tags {
        details.insert("tags".into(), json!({ "old": old.tags, "new": tags }));
    }
    if details.is_empty() {
        return get_asset(tx, id).await;
    }
    sqlx::query(
        "UPDATE assets SET name = $2, description = $3, owner_user_id = $4, tags = $5, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&name)
    .bind(&description)
    .bind(owner)
    .bind(&tags)
    .execute(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::AssetUpdate,
        Some(Target::new("asset", id)),
        Outcome::Success,
        Value::Object(details),
    )
    .await?;
    get_asset(tx, id).await
}

/// Soft-delete an asset and delete every link to and from it; audit `asset.delete`.
pub async fn delete_asset(tx: &mut TenantTx<'_>, actor: &Actor, id: Uuid) -> Result<(), DbError> {
    let r = sqlx::query("UPDATE assets SET deleted_at = now(), updated_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(tx.conn())
        .await?;
    if r.rows_affected() != 1 {
        return Err(DbError::NotFound);
    }
    let links = sqlx::query("DELETE FROM asset_links WHERE from_asset_id = $1 OR to_asset_id = $1")
        .bind(id)
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::AssetDelete,
        Some(Target::new("asset", id)),
        Outcome::Success,
        json!({ "links_removed": links.rows_affected() }),
    )
    .await?;
    Ok(())
}

/// Merge attributes: a value sets, `None` clears. Audit `asset.update` with
/// `details.attributes = [{name, old, new}]` when anything changed.
pub async fn set_attributes(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    engine: &dyn Engine,
    id: Uuid,
    changes: &BTreeMap<String, Option<Value>>,
    source: Source,
) -> Result<Asset, DbError> {
    let asset_type: String = sqlx::query_scalar(
        "SELECT type FROM assets WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let changes = validate_attrs(engine, &asset_type, changes)?;
    let changed = write_attributes(tx, actor, id, &changes, source, None).await?;
    if !changed.is_empty() {
        sqlx::query("UPDATE assets SET updated_at = now() WHERE id = $1")
            .bind(id)
            .execute(tx.conn())
            .await?;
        audit::record(
            tx,
            actor,
            AuditAction::AssetUpdate,
            Some(Target::new("asset", id)),
            Outcome::Success,
            bounded_details(json!({ "attributes": changed })),
        )
        .await?;
    }
    get_asset(tx, id).await
}

/// Write one confirmed import fact (phase 2b handoff, Part D) with `source = import` and
/// `source_ref`. A set is written as `current ∪ value` (ADR 0031: sets only grow). When the result
/// equals the current value only the provenance and the confirmation change (re-confirmation,
/// ADR 0027), audited `asset.confirm`; otherwise as [`set_attributes`]. Returns true when the
/// value changed.
pub async fn import_attribute(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    engine: &dyn Engine,
    id: Uuid,
    name: &str,
    value: &Value,
    source_ref: &str,
) -> Result<bool, DbError> {
    let asset_type: String = sqlx::query_scalar(
        "SELECT type FROM assets WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    let current: Option<Value> =
        sqlx::query_scalar("SELECT value FROM asset_attributes WHERE asset_id = $1 AND name = $2")
            .bind(id)
            .bind(name)
            .fetch_optional(tx.conn())
            .await?;
    let value = match (value, &current) {
        (Value::Array(new), Some(Value::Array(old))) => {
            let mut all = old.clone();
            all.extend(new.iter().filter(|v| !old.contains(v)).cloned());
            Value::Array(all)
        }
        _ => value.clone(),
    };
    let one = BTreeMap::from([(name.to_owned(), Some(value))]);
    let changes = validate_attrs(engine, &asset_type, &one)?;
    if current.is_some() && changes.get(name) == Some(&current) {
        let by = (actor.kind == crate::ActorKind::User)
            .then_some(actor.user_id)
            .flatten();
        sqlx::query(
            "UPDATE asset_attributes SET source = 'import', source_ref = $3, confirmed_at = now(),
                    confirmed_by_user_id = $4
             WHERE asset_id = $1 AND name = $2",
        )
        .bind(id)
        .bind(name)
        .bind(source_ref)
        .bind(by)
        .execute(tx.conn())
        .await?;
        audit::record(
            tx,
            actor,
            AuditAction::AssetConfirm,
            Some(Target::new("asset", id)),
            Outcome::Success,
            json!({ "names": [name], "source": "import" }),
        )
        .await?;
        return Ok(false);
    }
    let changed =
        write_attributes(tx, actor, id, &changes, Source::Import, Some(source_ref)).await?;
    sqlx::query("UPDATE assets SET updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(tx.conn())
        .await?;
    audit::record(
        tx,
        actor,
        AuditAction::AssetUpdate,
        Some(Target::new("asset", id)),
        Outcome::Success,
        bounded_details(json!({ "attributes": changed, "source": "import" })),
    )
    .await?;
    Ok(true)
}

#[derive(sqlx::FromRow)]
struct LinkRow {
    id: Uuid,
    rel: String,
    created_at: DateTime<Utc>,
    from_id: Uuid,
    from_type: String,
    from_name: String,
    to_id: Uuid,
    to_type: String,
    to_name: String,
}

impl From<LinkRow> for AssetLink {
    fn from(r: LinkRow) -> Self {
        AssetLink {
            id: r.id,
            from: AssetRef {
                id: r.from_id,
                asset_type: r.from_type,
                name: r.from_name,
            },
            rel: r.rel,
            to: AssetRef {
                id: r.to_id,
                asset_type: r.to_type,
                name: r.to_name,
            },
            created_at: r.created_at,
        }
    }
}

async fn live_ref(tx: &mut TenantTx<'_>, id: Uuid) -> Result<AssetRef, DbError> {
    Ok(
        sqlx::query_as("SELECT id, type, name FROM assets WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_one(tx.conn())
            .await?,
    )
}

/// Links of a live asset, by `created_at`, `id`.
pub async fn list_links(
    tx: &mut TenantTx<'_>,
    asset_id: Uuid,
    direction: Direction,
    page: PageReq,
) -> Result<Page<AssetLink>, DbError> {
    live_ref(tx, asset_id).await?;
    let rows: Vec<LinkRow> = sqlx::query_as(
        "SELECT l.id, l.rel, l.created_at, f.id AS from_id, f.type AS from_type, f.name AS from_name,
                t.id AS to_id, t.type AS to_type, t.name AS to_name
         FROM asset_links l
         JOIN assets f ON f.tenant_id = l.tenant_id AND f.id = l.from_asset_id
         JOIN assets t ON t.tenant_id = l.tenant_id AND t.id = l.to_asset_id
         WHERE (CASE WHEN $2 THEN l.from_asset_id ELSE l.to_asset_id END) = $1
           AND ($3::uuid IS NULL OR (l.created_at, l.id) > (SELECT created_at, id FROM asset_links WHERE id = $3))
         ORDER BY l.created_at, l.id LIMIT $4",
    )
    .bind(asset_id)
    .bind(direction == Direction::Outgoing)
    .bind(page.after)
    .bind(page.fetch())
    .fetch_all(tx.conn())
    .await?;
    let rows: Vec<AssetLink> = rows.into_iter().map(AssetLink::from).collect();
    Ok(Page::from_rows(rows, page, |l| l.id))
}

/// Link two live assets; audit `asset_link.create`.
pub async fn create_link(
    tx: &mut TenantTx<'_>,
    actor: &Actor,
    engine: &dyn Engine,
    from: Uuid,
    rel: &str,
    to: Uuid,
) -> Result<AssetLink, DbError> {
    let f = live_ref(tx, from).await?;
    let t = live_ref(tx, to).await?;
    if from == to || !engine.link_allowed(&f.asset_type, rel, &t.asset_type) {
        return Err(DbError::invalid(
            "link_not_allowed",
            "this link is not allowed by the vocabulary",
        ));
    }
    let (out, dup): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE rel = $2 AND to_asset_id = $3)
         FROM asset_links WHERE from_asset_id = $1",
    )
    .bind(from)
    .bind(rel)
    .bind(to)
    .fetch_one(tx.conn())
    .await?;
    if dup > 0 {
        return Err(DbError::Conflict("link_exists"));
    }
    if out >= MAX_OUTGOING_LINKS {
        return Err(DbError::Conflict("quota_exceeded"));
    }
    let id = Uuid::now_v7();
    let created_at: DateTime<Utc> = sqlx::query_scalar(
        "INSERT INTO asset_links (id, from_asset_id, rel, to_asset_id, created_by_user_id, created_by_token_id)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING created_at",
    )
    .bind(id)
    .bind(from)
    .bind(rel)
    .bind(to)
    .bind(actor.user_id)
    .bind(actor.token_id)
    .fetch_one(tx.conn())
    .await
    .map_err(|e| crate::error::unique_to(e, "asset_links_tenant_id_from_asset_id_rel_to_asset_id_key", "link_exists"))?;
    audit::record(
        tx,
        actor,
        AuditAction::AssetLinkCreate,
        Some(Target::new("asset_link", id)),
        Outcome::Success,
        json!({ "from_asset_id": from, "rel": rel, "to_asset_id": to }),
    )
    .await?;
    Ok(AssetLink {
        id,
        from: f,
        rel: rel.to_owned(),
        to: t,
        created_at,
    })
}

/// Delete a link; audit `asset_link.delete`.
pub async fn delete_link(tx: &mut TenantTx<'_>, actor: &Actor, id: Uuid) -> Result<(), DbError> {
    let row: (Uuid, String, Uuid) = sqlx::query_as(
        "DELETE FROM asset_links WHERE id = $1 RETURNING from_asset_id, rel, to_asset_id",
    )
    .bind(id)
    .fetch_one(tx.conn())
    .await?;
    audit::record(
        tx,
        actor,
        AuditAction::AssetLinkDelete,
        Some(Target::new("asset_link", id)),
        Outcome::Success,
        json!({ "from_asset_id": row.0, "rel": row.1, "to_asset_id": row.2 }),
    )
    .await?;
    Ok(())
}
