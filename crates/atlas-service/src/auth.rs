use crate::HttpError;
use atlas_application::now;
use atlas_domain::*;
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::sync::Arc;
use subtle::ConstantTimeEq;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub token_sha256: String,
    pub subject: String,
    pub tenant: String,
    pub role: Role,
    pub expires_at: u64,
}
#[derive(Clone)]
pub struct Auth(pub Arc<Vec<Grant>>);
impl Auth {
    pub fn new(grants: Vec<Grant>) -> Result<Self> {
        if grants.is_empty() || grants.len() > 500 {
            return Err(AtlasError::Invalid("grants"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for g in &grants {
            require_id(&g.subject)?;
            require_id(&g.tenant)?;
            if !valid_hash(&g.token_sha256) || !seen.insert(g.token_sha256.clone()) {
                return Err(AtlasError::Invalid("token digest"));
            }
        }
        Ok(Self(Arc::new(grants)))
    }
    fn identity(&self, header: Option<&str>) -> Result<Principal> {
        let value = header
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AtlasError::Unauthenticated)?;
        if value.len() < 32 || value.len() > 512 || value.chars().any(char::is_whitespace) {
            return Err(AtlasError::Unauthenticated);
        }
        let digest = hash_bytes(value.as_bytes());
        let t = now()?;
        let mut identity = None;
        for g in self.0.iter() {
            if digest
                .as_bytes()
                .ct_eq(g.token_sha256.as_bytes())
                .unwrap_u8()
                == 1
                && t < g.expires_at
            {
                identity = Some(Principal {
                    tenant: g.tenant.clone(),
                    subject: g.subject.clone(),
                    role: g.role,
                });
            }
        }
        identity.ok_or(AtlasError::Unauthenticated)
    }
}
pub async fn authorize(State(auth): State<Auth>, mut req: Request, next: Next) -> Response {
    if req
        .headers()
        .get_all(axum::http::header::AUTHORIZATION)
        .iter()
        .count()
        != 1
    {
        return HttpError(AtlasError::Unauthenticated).into_response();
    }
    match auth.identity(
        req.headers()
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok()),
    ) {
        Ok(p) => {
            req.extensions_mut().insert(p);
            match tokio::time::timeout(std::time::Duration::from_secs(5), next.run(req)).await {
                Ok(response) => response,
                Err(_) => HttpError(AtlasError::Unavailable).into_response(),
            }
        }
        Err(e) => HttpError(e).into_response(),
    }
}
