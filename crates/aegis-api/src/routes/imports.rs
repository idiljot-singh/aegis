//! Config import (phase 2b handoff, Part A; ADR 0031). The uploaded file is parsed in memory by
//! `aegis-scan` and dropped; only its name, size and SHA-256 are kept. File content is never
//! logged.

use aegis_db::imports::{self, NewProposal, NewRun};
use axum::body::Body as RawBody;
use axum::extract::{FromRequest, Multipart, Request, State};
use axum::http::{StatusCode, header};
use axum::response::Response;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::tenant::{PageQ, created, ok};
use super::{Body, Id, Q, page, page_out, sha256_hex, tx};
use crate::AppState;
use crate::auth::Ctx;
use crate::error::{ApiError, ApiResult};
use crate::schema as s;

/// Largest accepted file (checked before parsing).
const MAX_FILE: usize = aegis_scan::MAX_FILE;
/// The file plus multipart framing and the small text parts.
const MAX_BODY: usize = MAX_FILE + 16 * 1024;

fn invalid(field: &str, msg: &str) -> ApiError {
    ApiError::field(field, "invalid", msg)
}

struct Upload {
    file_name: String,
    bytes: Vec<u8>,
    kind: Option<String>,
    target_asset_id: Option<String>,
    server_name: Option<String>,
    provider: Option<String>,
}

async fn parse_upload(req: Request) -> ApiResult<Upload> {
    let multipart = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("multipart/form-data"));
    if !multipart {
        return Err(ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
        ));
    }
    let (parts, body) = req.into_parts();
    let bytes = axum::body::to_bytes(body, MAX_BODY)
        .await
        .map_err(|_| ApiError::too_large().detail("files are limited to 1 MiB"))?;
    let mut mp = Multipart::from_request(Request::from_parts(parts, RawBody::from(bytes)), &())
        .await
        .map_err(|_| invalid("body", "malformed multipart body"))?;
    let mut file = None;
    let (mut kind, mut target, mut server, mut provider) = (None, None, None, None);
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|_| invalid("body", "malformed multipart body"))?
    {
        let name = field.name().unwrap_or_default().to_owned();
        if name == "file" && file.is_none() {
            let fname = field
                .file_name()
                .map(str::to_owned)
                .ok_or_else(|| invalid("file", "the file part needs a file name"))?;
            let data = field
                .bytes()
                .await
                .map_err(|_| invalid("body", "malformed multipart body"))?;
            file = Some((fname, data));
            continue;
        }
        let slot = match name.as_str() {
            "kind" => &mut kind,
            "target_asset_id" => &mut target,
            "server_name" => &mut server,
            "provider" => &mut provider,
            _ => {
                return Err(invalid(
                    "body",
                    "allowed parts: file, kind, target_asset_id, server_name, provider (each once)",
                ));
            }
        };
        if slot.is_some() {
            return Err(invalid(&name, "each part may appear once"));
        }
        let t = field
            .text()
            .await
            .map_err(|_| invalid(&name, "must be UTF-8 text"))?;
        let mut c = super::Check::default();
        c.text(&name, &t, 1, 200, false);
        c.done()?;
        *slot = Some(t);
    }
    let Some((raw_name, data)) = file else {
        return Err(invalid("file", "the file part is required"));
    };
    if data.len() > MAX_FILE {
        return Err(ApiError::too_large().detail("files are limited to 1 MiB"));
    }
    if data.is_empty() {
        return Err(ApiError::field("file", "length", "the file is empty"));
    }
    let file_name = crate::evidence::clean_file_name(&raw_name)
        .map(|n| n.chars().take(120).collect::<String>())
        .ok_or_else(|| ApiError::field("file", "file_name", "file name must not be empty"))?;
    Ok(Upload {
        file_name,
        bytes: data.to_vec(),
        kind,
        target_asset_id: target,
        server_name: server,
        provider,
    })
}

#[utoipa::path(post, path = "/api/v1/imports", tag = "imports",
    request_body(content = s::ImportUpload, content_type = "multipart/form-data"),
    responses((status = 201, body = s::ImportDetail),
        (status = 404, description = "Target asset not found"),
        (status = 422, description = "`unsupported_file`, `invalid_json`, `missing_target`, `too_many_items`, `unknown_provider` or `validation_failed`")))]
pub async fn create_import(
    State(st): State<AppState>,
    ctx: Ctx,
    req: Request,
) -> ApiResult<Response> {
    let up = parse_upload(req).await?;
    let kind = match up.kind.as_deref() {
        None | Some("auto") => None,
        Some(k) => Some(aegis_scan::Kind::parse(k).ok_or_else(|| {
            ApiError::field(
                "kind",
                "unknown",
                "kind must be auto, mcp_config, tools_list or oauth_scopes",
            )
        })?),
    };
    let target = up
        .target_asset_id
        .as_deref()
        .map(|t| {
            t.parse::<Uuid>()
                .map_err(|_| ApiError::field("target_asset_id", "format", "must be a UUID"))
        })
        .transpose()?;
    let catalogue = aegis_scan::catalogue::bundled()
        .map_err(|_| ApiError::internal(&"compiled catalogue is invalid"))?;
    let mut tx = tx(&st, &ctx).await?;
    let target_type = match target {
        Some(t) => Some(aegis_db::assets::get_asset(&mut tx, t).await?.asset_type),
        None => None,
    };
    let opts = aegis_scan::Options {
        kind,
        target_type: target_type.as_deref(),
        server_name: up.server_name.as_deref(),
        provider: up.provider.as_deref(),
    };
    let sha256 = sha256_hex(&up.bytes);
    let size = i32::try_from(up.bytes.len()).map_err(|e| ApiError::internal(&e))?;
    let scan = aegis_scan::scan(&up.bytes, &opts, catalogue).map_err(|e| match e {
        aegis_scan::ScanError::TooLarge => ApiError::too_large(),
        e => ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, e.code()).detail(e.to_string()),
    })?;
    drop(up.bytes);
    let proposals: Vec<NewProposal> = scan
        .proposals
        .iter()
        .map(|p| NewProposal {
            op: p.op_name().to_owned(),
            payload: p.payload(),
            parent_seq: p.parent(),
            notes: p.notes_json(),
        })
        .collect();
    let run = NewRun {
        kind: scan.kind.as_str().to_owned(),
        file_name: up.file_name,
        file_sha256: sha256,
        file_size: size,
        target_asset_id: target,
        notes: scan.notes_json(),
    };
    let id = imports::create_import(&mut tx, &ctx.actor(), &run, &proposals).await?;
    let out = imports::get_import(&mut tx, id).await?;
    tx.commit().await?;
    tracing::info!(run_id = %id, kind = %run.kind, size = run.file_size, sha256 = %run.file_sha256,
        proposals = proposals.len(), "import run created");
    created(out)
}

#[utoipa::path(get, path = "/api/v1/imports", tag = "imports", params(PageQ),
    responses((status = 200, body = s::Page<s::ImportRun>)))]
pub async fn list_imports(
    State(st): State<AppState>,
    ctx: Ctx,
    Q(q): Q<PageQ>,
) -> ApiResult<Response> {
    let p = page(q.cursor.as_deref(), q.limit)?;
    let mut tx = tx(&st, &ctx).await?;
    ok(page_out(imports::list_imports(&mut tx, p).await?))
}

#[utoipa::path(get, path = "/api/v1/imports/{id}", tag = "imports", params(("id" = Uuid, Path)),
    responses((status = 200, body = s::ImportDetail), (status = 404)))]
pub async fn get_import(State(st): State<AppState>, ctx: Ctx, Id(id): Id) -> ApiResult<Response> {
    let mut tx = tx(&st, &ctx).await?;
    ok(imports::get_import(&mut tx, id).await?)
}

/// `POST /imports/{id}/decide`: either the two lists or `all`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DecideReq {
    /// Proposal IDs to confirm (their parents are confirmed too).
    pub confirm: Option<Vec<Uuid>>,
    /// Proposal IDs to ignore (their children are ignored too).
    pub ignore: Option<Vec<Uuid>>,
    /// `confirm` or `ignore` every open proposal.
    pub all: Option<String>,
}

#[utoipa::path(post, path = "/api/v1/imports/{id}/decide", tag = "imports",
    params(("id" = Uuid, Path)), request_body = DecideReq,
    responses((status = 200, body = s::ImportDecided), (status = 404),
        (status = 409, description = "`parent_ignored`, `quota_exceeded` or `link_exists`")))]
pub async fn decide(
    State(st): State<AppState>,
    ctx: Ctx,
    Id(id): Id,
    Body(b): Body<DecideReq>,
) -> ApiResult<Response> {
    let lists = b.confirm.is_some() || b.ignore.is_some();
    if lists == b.all.is_some() {
        return Err(ApiError::field(
            "body",
            "invalid",
            "give either confirm and ignore, or all",
        ));
    }
    let (confirm, ignore) = (b.confirm.unwrap_or_default(), b.ignore.unwrap_or_default());
    if confirm.len() + ignore.len() > aegis_scan::MAX_PROPOSALS {
        return Err(ApiError::field(
            "body",
            "too_many",
            "at most 2000 proposal IDs",
        ));
    }
    let mut tx = tx(&st, &ctx).await?;
    let (confirm, ignore) = match b.all.as_deref() {
        None => (confirm, ignore),
        Some(all @ ("confirm" | "ignore")) => {
            let open: Vec<Uuid> = imports::get_import(&mut tx, id)
                .await?
                .proposals
                .into_iter()
                .filter(|p| p.status == "new")
                .map(|p| p.id)
                .collect();
            if all == "confirm" {
                (open, Vec::new())
            } else {
                (Vec::new(), open)
            }
        }
        Some(_) => {
            return Err(ApiError::field(
                "all",
                "unknown",
                "all must be confirm or ignore",
            ));
        }
    };
    let out = imports::decide(
        &mut tx,
        &ctx.actor(),
        st.eng.engine.as_ref(),
        id,
        &confirm,
        &ignore,
    )
    .await?;
    tx.commit().await?;
    ok(out)
}
