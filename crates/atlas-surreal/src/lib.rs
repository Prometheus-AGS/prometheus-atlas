//! SurrealDB 4.1.5 adapter. Native edges and their endpoints are persisted
//! alongside immutable snapshot metadata, then independently reconstructed.
use async_trait::async_trait;
use atlas_application::CatalogStore;
use atlas_domain::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use surrealdb::{
    Surreal,
    engine::remote::ws::{Client, Ws},
    opt::auth::Database,
};

#[derive(Clone)]
pub struct SurrealStore {
    db: Surreal<Client>,
}
fn unavailable<T>(r: surrealdb::Result<T>) -> Result<T> {
    r.map_err(|_| AtlasError::Unavailable)
}
fn encode<T: serde::Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|_| AtlasError::Integrity)
}
fn decode<T: serde::de::DeserializeOwned>(v: &str) -> Result<T> {
    serde_json::from_str(v).map_err(|_| AtlasError::Integrity)
}
fn nonempty(rows: Vec<Value>) -> Result<Value> {
    if rows.len() != 1 {
        return Err(if rows.is_empty() {
            AtlasError::NotFound
        } else {
            AtlasError::Integrity
        });
    }
    rows.into_iter().next().ok_or(AtlasError::Integrity)
}
fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v.get(k)
        .and_then(Value::as_str)
        .ok_or(AtlasError::Integrity)
}
fn row_id(tenant: &str, rev: u64, id: &str) -> Result<String> {
    digest(&(tenant, rev, id))
}

impl SurrealStore {
    pub async fn connect(
        endpoint: &str,
        ns: &str,
        database: &str,
        user: &str,
        password: &str,
    ) -> Result<Self> {
        // First phase is local-only; no arbitrary remote connection or cloud fallback.
        if !endpoint.starts_with("127.0.0.1:") || endpoint.split(':').count() != 2 {
            return Err(AtlasError::Invalid("DB endpoint must be loopback"));
        }
        require_id(ns)?;
        require_id(database)?;
        let db = unavailable(Surreal::new::<Ws>(endpoint).await)?;
        unavailable(
            db.signin(Database {
                namespace: ns.into(),
                database: database.into(),
                username: user.into(),
                password: password.into(),
            })
            .await,
        )?;
        unavailable(db.use_ns(ns).use_db(database).await)?;
        let version = unavailable(db.version().await)?;
        if version.to_string() != "4.1.5" {
            return Err(AtlasError::Unsupported("expected SurrealDB 4.1.5"));
        }
        let store = Self { db };
        unavailable(unavailable(store.db.query(include_str!("schema.surql")).await)?.check())?;
        Ok(store)
    }
    /// Initialize an explicitly configured tenant only, not on an arbitrary read path.
    pub async fn bootstrap(&self, tenant: &str) -> Result<()> {
        require_id(tenant)?;
        match self.current(tenant).await {
            Ok(_) => return Ok(()),
            Err(AtlasError::NotFound) => {}
            Err(e) => return Err(e),
        }
        let s = Snapshot::build(tenant, 0, None, Graph::default())?;
        let key = row_id(tenant, 0, "snapshot")?;
        let hkey = digest(&tenant)?;
        let sql = "BEGIN TRANSACTION; CREATE ONLY type::record('atlas_snapshot',$key) CONTENT {tenant:$tenant,revision:0,digest:$digest,evidence:'{}',reports:'{}',tombstones:'[]'}; CREATE ONLY type::record('atlas_head',$hkey) CONTENT {tenant:$tenant,revision:0,digest:$digest}; COMMIT TRANSACTION;";
        let result = self
            .db
            .query(sql)
            .bind(("tenant", tenant.to_owned()))
            .bind(("key", key))
            .bind(("hkey", hkey))
            .bind(("digest", s.digest))
            .await;
        match result.and_then(|r| r.check()) {
            Ok(_) => Ok(()),
            Err(_) => {
                self.current(tenant).await?;
                Ok(())
            }
        }
    }
    async fn head(&self, tenant: &str) -> Result<(u64, String)> {
        let mut r = unavailable(
            unavailable(
                self.db
                    .query("SELECT revision,digest FROM atlas_head WHERE tenant=$tenant LIMIT 2")
                    .bind(("tenant", tenant.to_owned()))
                    .await,
            )?
            .check(),
        )?;
        let rows: Vec<Value> = unavailable(r.take(0))?;
        let v = nonempty(rows)?;
        let rev = v["revision"].as_u64().ok_or(AtlasError::Integrity)?;
        Ok((rev, text(&v, "digest")?.into()))
    }
}

#[async_trait]
impl CatalogStore for SurrealStore {
    async fn ready(&self) -> Result<()> {
        let v = unavailable(self.db.version().await)?;
        if v.to_string() == "4.1.5" {
            Ok(())
        } else {
            Err(AtlasError::Unavailable)
        }
    }
    async fn current(&self, tenant: &str) -> Result<Snapshot> {
        let (rev, digest) = self.head(tenant).await?;
        let snap = self.snapshot(tenant, rev).await?;
        if snap.digest != digest {
            return Err(AtlasError::Integrity);
        }
        Ok(snap)
    }
    async fn snapshot(&self, tenant: &str, revision: u64) -> Result<Snapshot> {
        // One immutable revision, independently reconstructed from real native graph rows.
        let sql = "SELECT digest,prior_digest,evidence,reports,tombstones FROM atlas_snapshot WHERE tenant=$tenant AND revision=$revision LIMIT 2; SELECT logical_id,kind,payload FROM atlas_node WHERE tenant=$tenant AND revision=$revision ORDER BY logical_id LIMIT 501; SELECT logical_id,kind,payload,in.logical_id AS source_id,out.logical_id AS target_id,in.tenant AS source_tenant,out.tenant AS target_tenant,in.revision AS source_revision,out.revision AS target_revision FROM atlas_edge WHERE tenant=$tenant AND revision=$revision ORDER BY logical_id LIMIT 2001; SELECT logical_id,payload FROM atlas_evidence WHERE tenant=$tenant AND revision=$revision ORDER BY logical_id LIMIT 2001; SELECT in.logical_id AS subject,out.logical_id AS evidence_id,in.tenant AS subject_tenant,out.tenant AS evidence_tenant,in.revision AS subject_revision,out.revision AS evidence_revision FROM atlas_qualified_by WHERE tenant=$tenant AND revision=$revision LIMIT 2001;";
        let mut q = unavailable(
            unavailable(
                self.db
                    .query(sql)
                    .bind(("tenant", tenant.to_owned()))
                    .bind(("revision", revision))
                    .await,
            )?
            .check(),
        )?;
        let meta = nonempty(unavailable(q.take::<Vec<Value>>(0))?)?;
        let nodes: Vec<Value> = unavailable(q.take(1))?;
        let edges: Vec<Value> = unavailable(q.take(2))?;
        let evidence: Vec<Value> = unavailable(q.take(3))?;
        let proofs: Vec<Value> = unavailable(q.take(4))?;
        if nodes.len() > MAX_NODES
            || edges.len() > MAX_EDGES
            || evidence.len() > MAX_EDGES
            || proofs.len() > MAX_EDGES
        {
            return Err(AtlasError::Integrity);
        }
        let mut nmap = BTreeMap::new();
        for v in nodes {
            let n: Node = decode(text(&v, "payload")?)?;
            if n.id != text(&v, "logical_id")?
                || serde_json::to_value(n.kind).map_err(|_| AtlasError::Integrity)? != v["kind"]
                || nmap.insert(n.id.clone(), n).is_some()
            {
                return Err(AtlasError::Integrity);
            }
        }
        let mut emap = BTreeMap::new();
        for v in edges {
            let e: Edge = decode(text(&v, "payload")?)?;
            if e.id != text(&v, "logical_id")?
                || e.from != text(&v, "source_id")?
                || e.to != text(&v, "target_id")?
                || text(&v, "source_tenant")? != tenant
                || text(&v, "target_tenant")? != tenant
                || v["source_revision"].as_u64() != Some(revision)
                || v["target_revision"].as_u64() != Some(revision)
                || serde_json::to_value(e.relation).map_err(|_| AtlasError::Integrity)? != v["kind"]
                || emap.insert(e.id.clone(), e).is_some()
            {
                return Err(AtlasError::Integrity);
            }
        }
        let mut receipts = BTreeMap::new();
        for v in evidence {
            let e: Evidence = decode(text(&v, "payload")?)?;
            if e.id != text(&v, "logical_id")? || receipts.insert(e.id.clone(), e).is_some() {
                return Err(AtlasError::Integrity);
            }
        }
        let expected: BTreeMap<String, Evidence> = decode(text(&meta, "evidence")?)?;
        if receipts != expected {
            return Err(AtlasError::Integrity);
        }
        let mut expected_proofs = std::collections::BTreeSet::new();
        for e in receipts.values() {
            for id in &e.subjects {
                if nmap.contains_key(id) {
                    expected_proofs.insert((id.clone(), e.id.clone()));
                }
            }
        }
        let mut actual_proofs = std::collections::BTreeSet::new();
        for p in proofs {
            if text(&p, "subject_tenant")? != tenant
                || text(&p, "evidence_tenant")? != tenant
                || p["subject_revision"].as_u64() != Some(revision)
                || p["evidence_revision"].as_u64() != Some(revision)
                || !actual_proofs.insert((
                    text(&p, "subject")?.to_owned(),
                    text(&p, "evidence_id")?.to_owned(),
                ))
            {
                return Err(AtlasError::Integrity);
            }
        }
        if actual_proofs != expected_proofs {
            return Err(AtlasError::Integrity);
        }
        let graph = Graph {
            nodes: nmap,
            edges: emap,
            evidence: receipts,
            reports: decode(text(&meta, "reports")?)?,
            tombstones: decode(text(&meta, "tombstones")?)?,
        };
        let s = Snapshot {
            tenant: tenant.into(),
            revision,
            digest: text(&meta, "digest")?.into(),
            prior_digest: meta
                .get("prior_digest")
                .and_then(Value::as_str)
                .map(str::to_owned),
            graph,
        };
        s.verify()?;
        Ok(s)
    }
    async fn receipt(&self, tenant: &str, id: &str) -> Result<Option<MutationReceipt>> {
        let mut r=unavailable(unavailable(self.db.query("SELECT VALUE payload FROM atlas_receipt WHERE tenant=$tenant AND request_id=$request LIMIT 2").bind(("tenant",tenant.to_owned())).bind(("request",id.to_owned())).await)?.check())?;
        let rows: Vec<String> = unavailable(r.take(0))?;
        match rows.as_slice() {
            [] => Ok(None),
            [s] => Ok(Some(decode(s)?)),
            _ => Err(AtlasError::Integrity),
        }
    }
    async fn commit(
        &self,
        base: &Snapshot,
        next: &Snapshot,
        receipt: &MutationReceipt,
    ) -> Result<MutationReceipt> {
        if base.tenant != next.tenant
            || receipt.tenant != next.tenant
            || next.revision != base.revision + 1
            || next.prior_digest.as_ref() != Some(&base.digest)
            || receipt.revision != next.revision
            || receipt.snapshot_digest != next.digest
        {
            return Err(AtlasError::Integrity);
        }
        next.verify()?;
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        for n in next.graph.nodes.values() {
            nodes.push(json!({"key":row_id(&next.tenant,next.revision,&n.id)?,"logical_id":n.id,"kind":n.kind,"payload":encode(n)?}));
        }
        for e in next.graph.edges.values() {
            edges.push(json!({"key":row_id(&next.tenant,next.revision,&e.id)?,"logical_id":e.id,"kind":e.relation,"from":row_id(&next.tenant,next.revision,&e.from)?,"to":row_id(&next.tenant,next.revision,&e.to)?,"payload":encode(e)?}));
        }
        let mut evidence_rows = Vec::new();
        let mut proof_rows = Vec::new();
        for e in next.graph.evidence.values() {
            let key = row_id(&next.tenant, next.revision, &e.id)?;
            evidence_rows.push(json!({"key":key,"logical_id":e.id,"payload":encode(e)?}));
            for subject in e
                .subjects
                .iter()
                .filter(|id| next.graph.nodes.contains_key(*id))
            {
                proof_rows.push(json!({"key":digest(&(&next.tenant,next.revision,subject,&e.id))?,"subject":row_id(&next.tenant,next.revision,subject)?,"evidence_key":key}));
            }
        }
        if proof_rows.len() > MAX_EDGES {
            return Err(AtlasError::Limit);
        }
        let snapshot_key = row_id(&next.tenant, next.revision, "snapshot")?;
        let head_key = digest(&next.tenant)?;
        let receipt_key = digest(&(&receipt.tenant, &receipt.request_id))?;
        let sql = include_str!("commit.surql");
        let result = self
            .db
            .query(sql)
            .bind(("tenant", next.tenant.clone()))
            .bind(("expected", base.revision))
            .bind(("prior", base.digest.clone()))
            .bind(("revision", next.revision))
            .bind(("digest", next.digest.clone()))
            .bind(("snapshot_key", snapshot_key))
            .bind(("head_key", head_key))
            .bind(("receipt_key", receipt_key))
            .bind(("request", receipt.request_id.clone()))
            .bind(("receipt", encode(receipt)?))
            .bind(("nodes", json!(nodes)))
            .bind(("edges", json!(edges)))
            .bind(("evidence_rows", json!(evidence_rows)))
            .bind(("proof_rows", json!(proof_rows)))
            .bind(("evidence", encode(&next.graph.evidence)?))
            .bind(("reports", encode(&next.graph.reports)?))
            .bind(("tombstones", encode(&next.graph.tombstones)?))
            .await;
        match result.and_then(|r| r.check()) {
            Ok(_) => {
                let actual = self
                    .receipt(&receipt.tenant, &receipt.request_id)
                    .await?
                    .ok_or(AtlasError::Integrity)?;
                if &actual != receipt {
                    return Err(AtlasError::Integrity);
                }
                Ok(actual)
            }
            Err(_) => {
                // A lost response can be reconciled without performing another mutation.
                if let Some(actual) = self.receipt(&receipt.tenant, &receipt.request_id).await? {
                    if actual.actor == receipt.actor
                        && actual.payload_digest == receipt.payload_digest
                    {
                        return Ok(actual);
                    }
                    return Err(AtlasError::Conflict);
                }
                let (rev, d) = self.head(&base.tenant).await?;
                if rev != base.revision || d != base.digest {
                    return Err(AtlasError::Conflict);
                }
                Err(AtlasError::Unavailable)
            }
        }
    }
}
