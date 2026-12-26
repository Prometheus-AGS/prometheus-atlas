//! Transport-independent Atlas contracts. No ambient identity or deployment authority.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

pub const MAX_NODES: usize = 500;
pub const MAX_EDGES: usize = 2_000;
pub const MAX_DEPTH: usize = 8;
pub const MAX_OPTIONS: usize = 50;
pub const MAX_BYTES: usize = 256 * 1024;
pub const ALGORITHM: &str = "atlas-directed-constraints/1";
pub type Result<T> = std::result::Result<T, AtlasError>;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AtlasError {
    #[error("invalid input: {0}")]
    Invalid(&'static str),
    #[error("authentication required")]
    Unauthenticated,
    #[error("forbidden")]
    Forbidden,
    #[error("not found")]
    NotFound,
    #[error("snapshot or request conflict")]
    Conflict,
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    #[error("limit exceeded")]
    Limit,
    #[error("catalog unavailable")]
    Unavailable,
    #[error("catalog integrity failure")]
    Integrity,
}

pub fn digest<T: Serialize>(value: &T) -> Result<String> {
    let bytes = serde_json::to_vec(value).map_err(|_| AtlasError::Integrity)?;
    Ok(hash_bytes(&bytes))
}
pub fn hash_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn valid_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
pub fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 200
        && !s.contains("..")
        && !s.starts_with('/')
        && !s.ends_with('/')
        && s.split('/').all(|part| !part.is_empty())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.@:/".contains(&c))
}
pub fn require_id(s: &str) -> Result<()> {
    if valid_id(s) {
        Ok(())
    } else {
        Err(AtlasError::Invalid("identifier"))
    }
}
pub fn require_text(s: &str, max: usize) -> Result<()> {
    if s.len() <= max && !s.chars().any(char::is_control) {
        Ok(())
    } else {
        Err(AtlasError::Invalid("text"))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    Reader,
    Author,
    Verifier,
}
#[derive(Debug, Clone)]
pub struct Principal {
    pub tenant: String,
    pub subject: String,
    pub role: Role,
}
impl Principal {
    pub fn require(&self, role: Role) -> Result<()> {
        if self.role == role {
            Ok(())
        } else {
            Err(AtlasError::Forbidden)
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum NodeKind {
    Component,
    Release,
    Capability,
    Contract,
    Deployment,
    Skill,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ClaimStatus {
    DocumentedCandidate,
    Planned,
    Built,
    Released,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub repository: String,
    pub revision: String,
    pub relative_path: String,
    pub sha256: String,
}
impl Provenance {
    pub fn validate(&self) -> Result<()> {
        require_id(&self.repository)?;
        require_id(&self.revision)?;
        if !valid_hash(&self.sha256)
            || self.relative_path.is_empty()
            || self.relative_path.len() > 512
            || self.relative_path.contains('\\')
            || self
                .relative_path
                .split('/')
                .any(|p| p.is_empty() || p == "." || p == "..")
            || self.relative_path.chars().any(char::is_control)
            || self
                .relative_path
                .split('/')
                .any(|p| p.starts_with(".env") || p == ".git")
        {
            return Err(AtlasError::Invalid("source provenance"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub stable_id: String,
    pub tenant: String,
    pub kind: NodeKind,
    pub name: String,
    pub version: String,
    pub claim: ClaimStatus,
    pub source: Provenance,
    #[serde(default)]
    pub aliases: BTreeSet<String>,
    #[serde(default)]
    pub capabilities: BTreeSet<String>,
    #[serde(default)]
    pub constraints: BTreeMap<String, String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub inputs: BTreeSet<String>,
    #[serde(default)]
    pub outputs: BTreeSet<String>,
    #[serde(default)]
    pub deployment_status: Option<String>,
}
impl Node {
    pub fn validate(&self, tenant: &str) -> Result<()> {
        for id in [&self.id, &self.stable_id, &self.tenant, &self.version] {
            require_id(id)?;
        }
        if self.tenant != tenant {
            return Err(AtlasError::Forbidden);
        }
        if !self.id.starts_with(&format!("{tenant}/"))
            || !self.stable_id.starts_with(&format!("{tenant}/"))
        {
            return Err(AtlasError::Invalid("tenant-qualified stable ID"));
        }
        if self.id != format!("{}@{}", self.stable_id, self.version) {
            return Err(AtlasError::Invalid("revision ID"));
        }
        require_text(&self.name, 256)?;
        if self.name.is_empty() {
            return Err(AtlasError::Invalid("name"));
        }
        self.source.validate()?;
        for s in self
            .aliases
            .iter()
            .chain(&self.capabilities)
            .chain(&self.inputs)
            .chain(&self.outputs)
        {
            require_text(s, 200)?;
        }
        for (k, v) in &self.constraints {
            require_id(k)?;
            require_text(v, 256)?;
        }
        for s in [&self.license, &self.owner, &self.deployment_status]
            .into_iter()
            .flatten()
        {
            require_text(s, 256)?;
        }
        if self.aliases.len()
            + self.capabilities.len()
            + self.inputs.len()
            + self.outputs.len()
            + self.constraints.len()
            > 128
        {
            return Err(AtlasError::Limit);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Provides,
    Requires,
    Implements,
    Consumes,
    CompatibleWith,
    ConflictsWith,
    Targets,
    RequiresSkill,
    QualifiedBy,
    Supersedes,
    DerivedFrom,
}
impl Relation {
    pub fn dependency(self) -> bool {
        matches!(self, Self::Requires | Self::Consumes | Self::RequiresSkill)
    }
    pub fn allowed(self, a: NodeKind, b: NodeKind) -> bool {
        use NodeKind as N;
        match self {
            Self::Provides => {
                matches!(a, N::Component | N::Release | N::Skill) && b == N::Capability
            }
            Self::Implements => {
                matches!(a, N::Component | N::Release | N::Skill) && b == N::Contract
            }
            Self::Targets => matches!(a, N::Component | N::Release) && b == N::Deployment,
            Self::RequiresSkill => b == N::Skill,
            Self::Supersedes => a == b,
            Self::QualifiedBy => false, // evidence is a separately authenticated immutable receipt, not an author edge
            Self::Requires
            | Self::Consumes
            | Self::CompatibleWith
            | Self::ConflictsWith
            | Self::DerivedFrom => true,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub id: String,
    pub tenant: String,
    pub from: String,
    pub to: String,
    pub relation: Relation,
    pub source: Provenance,
    #[serde(default)]
    pub version_req: Option<String>,
    #[serde(default)]
    pub evidence_ids: BTreeSet<String>,
    #[serde(default)]
    pub informational_requirements: BTreeSet<String>,
}
impl Edge {
    pub fn validate(&self, tenant: &str, nodes: &BTreeMap<String, Node>) -> Result<()> {
        for id in [&self.id, &self.from, &self.to] {
            require_id(id)?;
        }
        if self.tenant != tenant || !self.id.starts_with(&format!("{tenant}/")) {
            return Err(AtlasError::Forbidden);
        }
        self.source.validate()?;
        let a = nodes
            .get(&self.from)
            .ok_or(AtlasError::Invalid("dangling origin"))?;
        let b = nodes
            .get(&self.to)
            .ok_or(AtlasError::Invalid("dangling target"))?;
        if !self.relation.allowed(a.kind, b.kind) {
            return Err(AtlasError::Invalid("relation endpoint type"));
        }
        if let Some(req) = &self.version_req {
            if let Some(exact) = req.strip_prefix("exact:") {
                require_id(exact)?;
            } else {
                semver::VersionReq::parse(req).map_err(|_| AtlasError::Invalid("version range"))?;
            }
        }
        for id in self
            .evidence_ids
            .iter()
            .chain(&self.informational_requirements)
        {
            require_id(id)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceClass {
    Documented,
    IsolatedSynthetic,
    QualifiedFixture,
    ActualDeployment,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Pass,
    Fail,
    Revoked,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub id: String,
    pub tenant: String,
    pub subjects: BTreeSet<String>,
    pub environment: String,
    pub fixture: String,
    pub sha256: String,
    pub class: EvidenceClass,
    pub outcome: Outcome,
    pub source: Provenance,
    pub issued_at: u64,
    pub expires_at: Option<u64>,
    #[serde(default)]
    pub supersedes: Option<String>,
}
impl Evidence {
    pub fn validate(&self, tenant: &str, nodes: &BTreeMap<String, Node>) -> Result<()> {
        for s in [&self.id, &self.environment, &self.fixture] {
            require_id(s)?;
        }
        if self.tenant != tenant || !self.id.starts_with(&format!("{tenant}/")) {
            return Err(AtlasError::Forbidden);
        }
        if !valid_hash(&self.sha256)
            || self.subjects.is_empty()
            || self.subjects.len() > MAX_NODES
            || self.subjects.iter().any(|s| !nodes.contains_key(s))
            || self.expires_at.is_some_and(|t| t <= self.issued_at)
        {
            return Err(AtlasError::Invalid("evidence tuple"));
        }
        self.source.validate()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    pub nodes: BTreeMap<String, Node>,
    pub edges: BTreeMap<String, Edge>,
    pub evidence: BTreeMap<String, Evidence>,
    pub reports: BTreeMap<String, Report>,
    pub tombstones: BTreeSet<String>,
}
impl Graph {
    pub fn validate(&self, tenant: &str) -> Result<()> {
        if self.nodes.len() > MAX_NODES
            || self.edges.len() > MAX_EDGES
            || self.evidence.len() > MAX_EDGES
            || self.reports.len() > MAX_OPTIONS
            || self.tombstones.len() > MAX_EDGES
        {
            return Err(AtlasError::Limit);
        }
        let mut identities = BTreeSet::new();
        for (id, n) in &self.nodes {
            n.validate(tenant)?;
            if id != &n.id || self.tombstones.contains(id) || !identities.insert(&n.stable_id) {
                return Err(AtlasError::Invalid("duplicate or tombstoned identity"));
            }
        }
        for (id, e) in &self.edges {
            e.validate(tenant, &self.nodes)?;
            if id != &e.id
                || e.evidence_ids
                    .iter()
                    .any(|r| !self.evidence.contains_key(r))
            {
                return Err(AtlasError::Invalid("relation evidence binding"));
            }
        }
        // Historical immutable evidence may reference a superseded node absent from current nodes.
        // New evidence is validated at registration against current subjects.
        for (id, e) in &self.evidence {
            if id != &e.id || e.tenant != tenant {
                return Err(AtlasError::Integrity);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    pub tenant: String,
    pub revision: u64,
    pub digest: String,
    pub prior_digest: Option<String>,
    pub graph: Graph,
}
impl Snapshot {
    pub fn build(
        tenant: &str,
        revision: u64,
        prior_digest: Option<String>,
        graph: Graph,
    ) -> Result<Self> {
        graph.validate(tenant)?;
        let digest = digest(&(tenant, revision, &prior_digest, &graph))?;
        Ok(Self {
            tenant: tenant.into(),
            revision,
            digest,
            prior_digest,
            graph,
        })
    }
    pub fn verify(&self) -> Result<()> {
        let expected = Self::build(
            &self.tenant,
            self.revision,
            self.prior_digest.clone(),
            self.graph.clone(),
        )?;
        if expected.digest != self.digest {
            return Err(AtlasError::Integrity);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    PutNode { node: Node },
    PutEdge { edge: Edge },
    Tombstone { id: String },
    PutReport { report: Report },
    ImportManifest { nodes: Vec<Node>, edges: Vec<Edge> },
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ChangeRequest {
    pub request_id: String,
    pub expected_revision: u64,
    pub changes: Vec<Change>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRequest {
    pub request_id: String,
    pub expected_revision: u64,
    pub receipt: Evidence,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MutationReceipt {
    pub request_id: String,
    pub tenant: String,
    pub actor: String,
    pub revision: u64,
    pub snapshot_digest: String,
    pub payload_digest: String,
    pub issued_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub depth: usize,
    pub nodes: usize,
    pub edges: usize,
    pub options: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            depth: MAX_DEPTH,
            nodes: MAX_NODES,
            edges: MAX_EDGES,
            options: MAX_OPTIONS,
        }
    }
}
impl Limits {
    pub fn validate(&self) -> Result<()> {
        if self.depth == 0
            || self.depth > MAX_DEPTH
            || self.nodes == 0
            || self.nodes > MAX_NODES
            || self.edges == 0
            || self.edges > MAX_EDGES
            || self.options == 0
            || self.options > MAX_OPTIONS
        {
            Err(AtlasError::Limit)
        } else {
            Ok(())
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub snapshot: u64,
    #[serde(default)]
    pub required_capability_ids: BTreeSet<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub constraints: BTreeMap<String, String>,
    #[serde(default)]
    pub limits: Limits,
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub fixture: Option<String>,
}
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ComposeRequest {
    #[serde(flatten)]
    pub query: Query,
    pub intent_digest: String,
    pub approved_requirement_refs: Vec<String>,
}
impl<'de> Deserialize<'de> for ComposeRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            snapshot: u64,
            #[serde(default)]
            required_capability_ids: BTreeSet<String>,
            #[serde(default)]
            text: Option<String>,
            #[serde(default)]
            constraints: BTreeMap<String, String>,
            #[serde(default)]
            limits: Limits,
            #[serde(default)]
            environment: Option<String>,
            #[serde(default)]
            fixture: Option<String>,
            intent_digest: String,
            approved_requirement_refs: Vec<String>,
        }
        let w = Wire::deserialize(d)?;
        Ok(Self {
            query: Query {
                snapshot: w.snapshot,
                required_capability_ids: w.required_capability_ids,
                text: w.text,
                constraints: w.constraints,
                limits: w.limits,
                environment: w.environment,
                fixture: w.fixture,
            },
            intent_digest: w.intent_digest,
            approved_requirement_refs: w.approved_requirement_refs,
        })
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Disposition {
    QualifiedForScope,
    CandidateNeedsQualification,
    Blocked,
    Unknown,
    LimitExceeded,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Candidate {
    pub id: String,
    pub claim: ClaimStatus,
    pub version: String,
    pub reasons: Vec<String>,
    pub status: Disposition,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    pub snapshot: u64,
    pub snapshot_digest: String,
    pub request: ComposeRequest,
    pub disposition: Disposition,
    pub selected: Vec<String>,
    pub paths: Vec<Edge>,
    pub evidence_ids: Vec<String>,
    pub gaps: Vec<String>,
    pub rejected: Vec<String>,
    pub required: Vec<String>,
    pub informational_impacts: Vec<String>,
    pub algorithm: String,
}

pub mod import;
