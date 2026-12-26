use crate::HttpError;
use atlas_application::{Atlas, planning_sidecar};
use atlas_domain::*;
use axum::{
    Json, Router,
    extract::{Extension, Path, Query as Q, State},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

type H<T> = std::result::Result<T, HttpError>;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadAt {
    pub snapshot: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListAt {
    snapshot: u64,
    cursor: Option<String>,
    limit: Option<usize>,
    kind: Option<NodeKind>,
}
#[derive(Serialize)]
struct Page {
    snapshot: u64,
    snapshot_digest: String,
    items: Vec<Node>,
    next_cursor: Option<String>,
}
fn header(s: Snapshot) -> Value {
    json!({"tenant":s.tenant,"revision":s.revision,"digest":s.digest,"prior_digest":s.prior_digest})
}
fn page(s: Snapshot, q: ListAt, only_caps: bool) -> H<Json<Page>> {
    let limit = q.limit.unwrap_or(50);
    if limit == 0 || limit > MAX_OPTIONS {
        return Err(AtlasError::Limit.into());
    }
    if let Some(c) = &q.cursor {
        require_id(c)?;
    }
    let mut items: Vec<_> = s
        .graph
        .nodes
        .into_values()
        .filter(|n| {
            if only_caps {
                n.kind == NodeKind::Capability
            } else {
                matches!(
                    n.kind,
                    NodeKind::Component | NodeKind::Release | NodeKind::Skill
                )
            }
        })
        .filter(|n| {
            q.kind.is_none_or(|k| n.kind == k) && q.cursor.as_ref().is_none_or(|c| &n.id > c)
        })
        .take(limit + 1)
        .collect();
    let more = items.len() > limit;
    if more {
        items.pop();
    }
    let next_cursor = if more {
        items.last().map(|n| n.id.clone())
    } else {
        None
    };
    Ok(Json(Page {
        snapshot: s.revision,
        snapshot_digest: s.digest,
        items,
        next_cursor,
    }))
}
async fn current(State(a): State<Atlas>, Extension(p): Extension<Principal>) -> H<Json<Value>> {
    Ok(Json(header(a.current(&p).await?)))
}
async fn snapshot(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Path(revision): Path<u64>,
) -> H<Json<Value>> {
    Ok(Json(header(a.snapshot(&p, revision).await?)))
}
async fn components(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Q(q): Q<ListAt>,
) -> H<Json<Page>> {
    page(a.snapshot(&p, q.snapshot).await?, q, false)
}
async fn caps(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Q(q): Q<ListAt>,
) -> H<Json<Page>> {
    page(a.snapshot(&p, q.snapshot).await?, q, true)
}
pub async fn get_node(
    a: &Atlas,
    p: &Principal,
    snapshot: u64,
    id: &str,
    kind: Option<NodeKind>,
) -> Result<Node> {
    require_id(id)?;
    let s = a.snapshot(p, snapshot).await?;
    let n = s.graph.nodes.get(id).ok_or(AtlasError::NotFound)?;
    if kind.is_some_and(|k| n.kind != k) {
        return Err(AtlasError::NotFound);
    }
    Ok(n.clone())
}
async fn component(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
    Q(q): Q<ReadAt>,
) -> H<Json<Node>> {
    let n = get_node(&a, &p, q.snapshot, &id, None).await?;
    if !matches!(
        n.kind,
        NodeKind::Component | NodeKind::Release | NodeKind::Skill
    ) {
        return Err(AtlasError::NotFound.into());
    }
    Ok(Json(n))
}
async fn change(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Json(q): Json<ChangeRequest>,
) -> H<Json<MutationReceipt>> {
    Ok(Json(a.change(&p, q).await?))
}
async fn receipt(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
) -> H<Json<MutationReceipt>> {
    Ok(Json(a.receipt(&p, &id).await?))
}
async fn evidence(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Json(q): Json<EvidenceRequest>,
) -> H<Json<MutationReceipt>> {
    Ok(Json(a.evidence(&p, q).await?))
}
async fn discover(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Json(q): Json<Query>,
) -> H<Json<Vec<Candidate>>> {
    Ok(Json(a.discover(&p, q).await?))
}
async fn compose(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Json(q): Json<ComposeRequest>,
) -> H<Json<Value>> {
    let r = a.resolve(&p, q).await?;
    Ok(Json(
        json!({"report":r,"planningCandidate":planning_sidecar(&r)}),
    ))
}
async fn validate(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Json(q): Json<Report>,
) -> H<Json<Report>> {
    Ok(Json(a.validate(&p, q).await?))
}
async fn get_report(
    State(a): State<Atlas>,
    Extension(p): Extension<Principal>,
    Path(id): Path<String>,
    Q(q): Q<ReadAt>,
) -> H<Json<Report>> {
    require_id(&id)?;
    Ok(Json(
        a.snapshot(&p, q.snapshot)
            .await?
            .graph
            .reports
            .remove(&id)
            .ok_or(AtlasError::NotFound)?,
    ))
}
pub fn router() -> Router<Atlas> {
    Router::new()
        .route("/v1/catalog/snapshots/current", get(current))
        .route("/v1/catalog/snapshots/{revision}", get(snapshot))
        .route("/v1/components", get(components))
        .route("/v1/components/{*id}", get(component))
        .route("/v1/capabilities", get(caps))
        .route("/v1/catalog/changes", post(change))
        .route("/v1/catalog/changes/{id}", get(receipt))
        .route("/v1/evidence/receipts", post(evidence))
        .route("/v1/discovery", post(discover))
        .route("/v1/compositions/resolve", post(compose))
        .route("/v1/compositions/validate", post(validate))
        .route("/v1/reports/{id}", get(get_report))
}
