//! Application service. The storage port cannot infer caller authority.
use async_trait::async_trait;
use atlas_domain::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

pub mod resolve;

#[async_trait]
pub trait CatalogStore: Send + Sync {
    async fn ready(&self) -> Result<()>;
    async fn current(&self, tenant: &str) -> Result<Snapshot>;
    async fn snapshot(&self, tenant: &str, revision: u64) -> Result<Snapshot>;
    async fn receipt(&self, tenant: &str, id: &str) -> Result<Option<MutationReceipt>>;
    /// Atomic compare-and-swap of one tenant head, immutable graph, and request receipt.
    async fn commit(
        &self,
        base: &Snapshot,
        next: &Snapshot,
        receipt: &MutationReceipt,
    ) -> Result<MutationReceipt>;
}
#[derive(Clone)]
pub struct Atlas {
    store: Arc<dyn CatalogStore>,
    trust: Arc<BTreeMap<String, Evidence>>,
    sources: Arc<BTreeSet<String>>,
}
impl Atlas {
    pub fn new(
        store: Arc<dyn CatalogStore>,
        trust: BTreeMap<String, Evidence>,
        sources: Vec<Provenance>,
    ) -> Result<Self> {
        let mut ids = BTreeSet::new();
        for p in sources {
            p.validate()?;
            ids.insert(digest(&p)?);
        }
        Ok(Self {
            store,
            trust: Arc::new(trust),
            sources: Arc::new(ids),
        })
    }
    fn source(&self, p: &Provenance) -> Result<()> {
        p.validate()?;
        if self.sources.contains(&digest(p)?) {
            Ok(())
        } else {
            Err(AtlasError::Invalid(
                "source digest not in approved manifest",
            ))
        }
    }
    pub async fn ready(&self) -> Result<()> {
        self.store.ready().await
    }
    pub async fn current(&self, p: &Principal) -> Result<Snapshot> {
        self.store.current(&p.tenant).await
    }
    pub async fn snapshot(&self, p: &Principal, rev: u64) -> Result<Snapshot> {
        self.store.snapshot(&p.tenant, rev).await
    }
    pub async fn receipt(&self, p: &Principal, id: &str) -> Result<MutationReceipt> {
        require_id(id)?;
        self.store
            .receipt(&p.tenant, id)
            .await?
            .ok_or(AtlasError::NotFound)
    }
    async fn prior(&self, p: &Principal, id: &str, hash: &str) -> Result<Option<MutationReceipt>> {
        require_id(id)?;
        match self.store.receipt(&p.tenant, id).await? {
            Some(r) if r.actor == p.subject && r.payload_digest == hash => Ok(Some(r)),
            Some(_) => Err(AtlasError::Conflict),
            None => Ok(None),
        }
    }
    async fn write(
        &self,
        p: &Principal,
        base: Snapshot,
        graph: Graph,
        id: String,
        hash: String,
    ) -> Result<MutationReceipt> {
        let revision = base.revision.checked_add(1).ok_or(AtlasError::Limit)?;
        let next = Snapshot::build(&p.tenant, revision, Some(base.digest.clone()), graph)?;
        let receipt = MutationReceipt {
            request_id: id,
            tenant: p.tenant.clone(),
            actor: p.subject.clone(),
            revision,
            snapshot_digest: next.digest.clone(),
            payload_digest: hash,
            issued_at: now()?,
        };
        match self.store.commit(&base, &next, &receipt).await {
            Err(AtlasError::Conflict) => self
                .prior(p, &receipt.request_id, &receipt.payload_digest)
                .await?
                .ok_or(AtlasError::Conflict),
            result => result,
        }
    }
    pub async fn change(&self, p: &Principal, req: ChangeRequest) -> Result<MutationReceipt> {
        p.require(Role::Author)?;
        let hash = digest(&("change", &req))?;
        if let Some(r) = self.prior(p, &req.request_id, &hash).await? {
            return Ok(r);
        }
        if req.changes.is_empty() || req.changes.len() > MAX_OPTIONS {
            return Err(AtlasError::Limit);
        }
        let base = self.current(p).await?;
        if base.revision != req.expected_revision {
            return Err(AtlasError::Conflict);
        }
        let mut graph = base.graph.clone();
        for change in req.changes {
            match change {
                Change::PutNode { node } => {
                    self.source(&node.source)?;
                    put_node(&mut graph, node, &p.tenant)?;
                }
                Change::PutEdge { edge } => {
                    self.source(&edge.source)?;
                    put_edge(&mut graph, edge, &p.tenant)?;
                }
                Change::Tombstone { id } => {
                    require_id(&id)?;
                    if let Some(n) = graph.nodes.remove(&id) {
                        graph.tombstones.insert(n.id);
                    } else if graph.edges.remove(&id).is_none() {
                        return Err(AtlasError::NotFound);
                    } else {
                        graph.tombstones.insert(id);
                    }
                }
                Change::ImportManifest { nodes, edges } => {
                    if nodes.len() > MAX_NODES || edges.len() > MAX_EDGES {
                        return Err(AtlasError::Limit);
                    }
                    for n in nodes {
                        self.source(&n.source)?;
                        put_node(&mut graph, n, &p.tenant)?;
                    }
                    for e in edges {
                        self.source(&e.source)?;
                        put_edge(&mut graph, e, &p.tenant)?;
                    }
                }
                Change::PutReport { report } => {
                    // Recompute the exact report from its pinned historic snapshot, not from caller claims.
                    let historical = self.snapshot(p, report.snapshot).await?;
                    let expected = resolve::compose(&historical, &report.request, now()?)?;
                    if expected != report {
                        return Err(AtlasError::Conflict);
                    }
                    if let Some(previous) = graph.reports.get(&report.id) {
                        if previous != &report {
                            return Err(AtlasError::Conflict);
                        }
                    }
                    graph.reports.insert(report.id.clone(), report);
                }
            }
        }
        graph.validate(&p.tenant)?;
        self.write(p, base, graph, req.request_id, hash).await
    }
    pub async fn evidence(&self, p: &Principal, req: EvidenceRequest) -> Result<MutationReceipt> {
        p.require(Role::Verifier)?;
        let hash = digest(&("evidence", &req))?;
        if let Some(r) = self.prior(p, &req.request_id, &hash).await? {
            return Ok(r);
        }
        let base = self.current(p).await?;
        if base.revision != req.expected_revision {
            return Err(AtlasError::Conflict);
        }
        let mut g = base.graph.clone();
        let e = req.receipt;
        e.validate(&p.tenant, &g.nodes)?;
        // Registry is separately controlled by the operator. An API-supplied digest alone is not proof.
        if self.trust.get(&e.id) != Some(&e)
            || e.class == EvidenceClass::ActualDeployment
            || e.issued_at > now()?
        {
            return Err(AtlasError::Forbidden);
        }
        if g.evidence.contains_key(&e.id) {
            return Err(AtlasError::Conflict);
        }
        if let Some(id) = &e.supersedes {
            let old = g.evidence.get(id).ok_or(AtlasError::NotFound)?;
            if old.subjects != e.subjects
                || old.environment != e.environment
                || old.fixture != e.fixture
            {
                return Err(AtlasError::Invalid("supersession scope"));
            }
        }
        g.evidence.insert(e.id.clone(), e);
        self.write(p, base, g, req.request_id, hash).await
    }
    pub async fn discover(&self, p: &Principal, query: Query) -> Result<Vec<Candidate>> {
        resolve::discover(&self.snapshot(p, query.snapshot).await?, &query, now()?)
    }
    pub async fn resolve(&self, p: &Principal, req: ComposeRequest) -> Result<Report> {
        resolve::compose(&self.snapshot(p, req.query.snapshot).await?, &req, now()?)
    }
    pub async fn validate(&self, p: &Principal, report: Report) -> Result<Report> {
        let base = self.snapshot(p, report.snapshot).await?;
        let actual = resolve::compose(&base, &report.request, now()?)?;
        if actual != report || self.current(p).await?.digest != report.snapshot_digest {
            return Err(AtlasError::Conflict);
        }
        Ok(actual)
    }
}

fn put_node(graph: &mut Graph, node: Node, tenant: &str) -> Result<()> {
    node.validate(tenant)?;
    if graph.tombstones.contains(&node.id) {
        return Err(AtlasError::Conflict);
    }
    if let Some(old) = graph.nodes.get(&node.id) {
        if old == &node {
            return Ok(());
        }
        return Err(AtlasError::Conflict);
    }
    if graph.nodes.values().any(|n| n.stable_id == node.stable_id) {
        return Err(AtlasError::Conflict);
    }
    graph.nodes.insert(node.id.clone(), node);
    Ok(())
}
fn put_edge(graph: &mut Graph, edge: Edge, tenant: &str) -> Result<()> {
    edge.validate(tenant, &graph.nodes)?;
    if graph.tombstones.contains(&edge.id) {
        return Err(AtlasError::Conflict);
    }
    if let Some(old) = graph.edges.get(&edge.id) {
        if old == &edge {
            return Ok(());
        }
        return Err(AtlasError::Conflict);
    }
    graph.edges.insert(edge.id.clone(), edge);
    Ok(())
}
pub fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .map_err(|_| AtlasError::Integrity)
}

/// An evidence-only mapping sidecar. The factory controller owns canonical
/// requirement references, order, approved effects, and release decisions.
pub fn planning_sidecar(report: &Report) -> serde_json::Value {
    serde_json::json!({
        "schemaVersion":"atlas-plan-candidate/1",
        "reportId":report.id,
        "snapshotDigest":report.snapshot_digest,
        "intentDigest":report.request.intent_digest,
        "approvedRequirementRefs":report.required,
        "informationalImpacts":report.informational_impacts,
        "selectedRevisions":report.selected,
        "evidenceReferences":report.evidence_ids,
        "disposition":report.disposition,
        "gaps":report.gaps,
        "authority":"candidate-evidence-only; controller preserves scope, owner, effects and closure"
    })
}
