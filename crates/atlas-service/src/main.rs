mod auth;
mod mcp;
mod rest;
use atlas_application::Atlas;
use atlas_domain::{AtlasError, Evidence, MAX_BYTES, Provenance, require_id};
use atlas_surreal::SurrealStore;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::StatusCode,
    middleware,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    net::SocketAddr,
    os::unix::fs::PermissionsExt,
    path::Path,
    sync::Arc,
    time::Duration,
};

pub struct HttpError(AtlasError);
impl From<AtlasError> for HttpError {
    fn from(e: AtlasError) -> Self {
        Self(e)
    }
}
impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let (code, label, retry) = match self.0 {
            AtlasError::Invalid(_) => (StatusCode::BAD_REQUEST, "INVALID_INPUT", false),
            AtlasError::Unauthenticated => (StatusCode::UNAUTHORIZED, "UNAUTHENTICATED", false),
            AtlasError::Forbidden => (StatusCode::FORBIDDEN, "FORBIDDEN", false),
            AtlasError::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND", false),
            AtlasError::Conflict => (StatusCode::CONFLICT, "CONFLICT", true),
            AtlasError::Unsupported(_) => (StatusCode::UNPROCESSABLE_ENTITY, "UNSUPPORTED", false),
            AtlasError::Limit => (StatusCode::TOO_MANY_REQUESTS, "LIMIT_EXCEEDED", false),
            AtlasError::Unavailable | AtlasError::Integrity => {
                (StatusCode::SERVICE_UNAVAILABLE, "CATALOG_UNAVAILABLE", true)
            }
        };
        (code, Json(json!({"error":label,"retryable":retry}))).into_response()
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    bind: SocketAddr,
    db_endpoint: String,
    namespace: String,
    database: String,
    db_user: String,
    db_password: String,
    tenants: BTreeSet<String>,
    grants: Vec<auth::Grant>,
    #[serde(default)]
    trusted_evidence: BTreeMap<String, Evidence>,
    #[serde(default)]
    trusted_sources: Vec<Provenance>,
}
fn read_config(path: &Path) -> anyhow::Result<Config> {
    let md = fs::symlink_metadata(path)?;
    anyhow::ensure!(
        md.is_file() && md.permissions().mode() & 0o077 == 0 && md.len() <= MAX_BYTES as u64,
        "config must be private and bounded"
    );
    let cfg: Config =
        serde_json::from_slice(&fs::read(path)?).map_err(|_| anyhow::anyhow!("invalid config"))?;
    anyhow::ensure!(
        cfg.bind.ip().is_loopback() && cfg.bind.port() != 0,
        "explicit loopback listen required"
    );
    anyhow::ensure!(
        cfg.tenants.len() <= 50 && !cfg.tenants.is_empty(),
        "invalid tenants"
    );
    for t in &cfg.tenants {
        require_id(t)?;
    }
    for g in &cfg.grants {
        anyhow::ensure!(cfg.tenants.contains(&g.tenant), "unknown grant tenant");
    }
    for (id, e) in &cfg.trusted_evidence {
        anyhow::ensure!(
            id == &e.id && cfg.tenants.contains(&e.tenant),
            "invalid evidence authority"
        );
    }
    Ok(cfg)
}
async fn health(State(a): State<Atlas>) -> Response {
    match tokio::time::timeout(Duration::from_secs(3), a.ready()).await {
        Ok(Ok(())) => (StatusCode::OK, Json(json!({"ready":true}))).into_response(),
        _ => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"ready":false})),
        )
            .into_response(),
    }
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("usage: prometheus-atlas <private-config.json>"))?;
    let cfg = read_config(Path::new(&path))?;
    let auth = auth::Auth::new(cfg.grants)?;
    let store = SurrealStore::connect(
        &cfg.db_endpoint,
        &cfg.namespace,
        &cfg.database,
        &cfg.db_user,
        &cfg.db_password,
    )
    .await?;
    for tenant in &cfg.tenants {
        store.bootstrap(tenant).await?;
    }
    let atlas = Atlas::new(Arc::new(store), cfg.trusted_evidence, cfg.trusted_sources)?;
    let protected = rest::router()
        .route_service("/mcp", mcp::service(atlas.clone()))
        .layer(DefaultBodyLimit::max(MAX_BYTES))
        .layer(middleware::from_fn_with_state(auth, auth::authorize));
    let app = Router::new()
        .route("/healthz", get(health))
        .merge(protected)
        .with_state(atlas);
    let listener = tokio::net::TcpListener::bind(cfg.bind).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
