//! Deterministic bounded resolver over an explicitly authorized immutable graph.
//! All traversals use typed directed native relation records read by the adapter.
use atlas_domain::*;
use semver::{Version, VersionReq};
use std::collections::BTreeSet;

fn query_valid(q: &Query) -> Result<()> {
    q.limits.validate()?;
    if q.required_capability_ids.len() > MAX_OPTIONS || q.constraints.len() > 32 {
        return Err(AtlasError::Limit);
    }
    for s in &q.required_capability_ids {
        require_id(s)?;
    }
    for (k, v) in &q.constraints {
        require_id(k)?;
        require_text(v, 256)?;
    }
    if let Some(s) = &q.text {
        require_text(s, 256)?;
    }
    for s in [&q.environment, &q.fixture].into_iter().flatten() {
        require_id(s)?;
    }
    Ok(())
}
fn candidate_matches(g: &Graph, n: &Node, cap: &str) -> bool {
    n.capabilities.contains(cap)
        || g.edges.values().any(|e| {
            e.from == n.id
                && e.relation == Relation::Provides
                && g.nodes.get(&e.to).is_some_and(|c| {
                    c.kind == NodeKind::Capability
                        && (c.id == cap || c.stable_id == cap || c.name == cap)
                })
        })
}
fn eligible(n: &Node, q: &Query) -> bool {
    // Explicit constraints may not silently match missing metadata.
    q.constraints
        .iter()
        .all(|(k, v)| n.constraints.get(k) == Some(v))
}
fn text_matches(n: &Node, text: &str) -> bool {
    let text = text.to_lowercase();
    n.id.to_lowercase().contains(&text)
        || n.name.to_lowercase().contains(&text)
        || n.aliases
            .iter()
            .chain(&n.capabilities)
            .any(|s| s.to_lowercase().contains(&text))
}

fn evidence_for(
    s: &Snapshot,
    ids: &BTreeSet<String>,
    q: &Query,
    now: u64,
) -> (Disposition, Vec<String>, Vec<String>) {
    let mut refs = Vec::new();
    let mut gaps = Vec::new();
    let mut qualified = false;
    let mut blocked = false;
    let mut superseded = BTreeSet::new();
    for e in s.graph.evidence.values() {
        if let Some(id) = &e.supersedes {
            superseded.insert(id);
        }
    }
    for e in s.graph.evidence.values() {
        if &e.subjects != ids
            || e.tenant != s.tenant
            || superseded.contains(&e.id)
            || q.environment.as_ref() != Some(&e.environment)
            || q.fixture.as_ref() != Some(&e.fixture)
            || e.issued_at > now
        {
            continue;
        }
        refs.push(e.id.clone());
        if e.expires_at.is_some_and(|t| now >= t) {
            gaps.push(format!("expired receipt: {}", e.id));
            continue;
        }
        match e.outcome {
            Outcome::Fail | Outcome::Revoked => {
                blocked = true;
                gaps.push(format!("negative/revoked exact receipt: {}", e.id));
            }
            Outcome::Pass if e.class == EvidenceClass::QualifiedFixture => qualified = true,
            Outcome::Pass => gaps.push(format!("observed/documented only: {}", e.id)),
            Outcome::Unknown => gaps.push(format!("unknown evidence: {}", e.id)),
        }
    }
    let status = if blocked {
        Disposition::Blocked
    } else if qualified {
        Disposition::QualifiedForScope
    } else {
        Disposition::CandidateNeedsQualification
    };
    if !qualified && !blocked {
        gaps.push("Independent qualification of this exact tuple, environment and fixture is not established".into());
    }
    (status, refs, gaps)
}

fn candidates<'a>(s: &'a Snapshot, q: &Query, cap: Option<&str>) -> Vec<&'a Node> {
    s.graph
        .nodes
        .values()
        .filter(|n| {
            matches!(
                n.kind,
                NodeKind::Component | NodeKind::Release | NodeKind::Skill
            ) && cap.is_none_or(|c| candidate_matches(&s.graph, n, c))
                && q.text.as_ref().is_none_or(|t| text_matches(n, t))
                && eligible(n, q)
        })
        .collect()
}
pub fn discover(s: &Snapshot, q: &Query, now: u64) -> Result<Vec<Candidate>> {
    query_valid(q)?;
    if s.revision != q.snapshot {
        return Err(AtlasError::Conflict);
    }
    let result: Vec<_> = candidates(s, q, None)
        .into_iter()
        .filter(|n| {
            q.required_capability_ids
                .iter()
                .all(|cap| candidate_matches(&s.graph, n, cap))
        })
        .map(|n| {
            let ids = BTreeSet::from([n.id.clone()]);
            let (status, _, mut reasons) = evidence_for(s, &ids, q, now);
            reasons.insert(0, format!("documented capability match at {}", s.digest));
            if n.license.is_none() {
                reasons.push("license unknown".into());
            }
            Candidate {
                id: n.id.clone(),
                version: n.version.clone(),
                claim: n.claim,
                reasons,
                status,
            }
        })
        .collect();
    if result.len() > q.limits.options {
        return Err(AtlasError::Limit);
    }
    Ok(result)
}

struct Walk<'a> {
    s: &'a Snapshot,
    q: &'a Query,
    selected: BTreeSet<String>,
    active: BTreeSet<String>,
    paths: BTreeSet<String>,
    impacts: BTreeSet<String>,
    gaps: BTreeSet<String>,
    blocked: bool,
    limited: bool,
}
impl<'a> Walk<'a> {
    fn new(s: &'a Snapshot, q: &'a Query) -> Self {
        Self {
            s,
            q,
            selected: BTreeSet::new(),
            active: BTreeSet::new(),
            paths: BTreeSet::new(),
            impacts: BTreeSet::new(),
            gaps: BTreeSet::new(),
            blocked: false,
            limited: false,
        }
    }
    fn walk(&mut self, id: &str, depth: usize) {
        if depth > self.q.limits.depth
            || self.selected.len() >= self.q.limits.nodes
            || self.paths.len() >= self.q.limits.edges
        {
            self.limited = true;
            return;
        }
        if self.active.contains(id) {
            self.blocked = true;
            self.gaps
                .insert(format!("required dependency cycle at {id}"));
            return;
        }
        if self.selected.contains(id) {
            return;
        }
        let Some(node) = self.s.graph.nodes.get(id) else {
            self.blocked = true;
            self.gaps.insert("required dependency missing".into());
            return;
        };
        if node.tenant != self.s.tenant {
            self.blocked = true;
            self.gaps.insert("scope boundary".into());
            return;
        }
        self.selected.insert(id.into());
        self.active.insert(id.into());
        if !eligible(node, self.q) {
            self.blocked = true;
            self.gaps
                .insert(format!("constraint missing or incompatible: {id}"));
        }
        if node.license.is_none() {
            self.gaps.insert(format!("license unknown: {id}"));
        }
        let edges: Vec<Edge> = self
            .s
            .graph
            .edges
            .values()
            .filter(|e| {
                (e.from == id && e.relation.dependency()) || (e.to == id && e.relation.dependency())
            })
            .cloned()
            .collect();
        for e in edges {
            if e.from != id {
                // Reverse traversals are impacts only; never create approved work or a dependency.
                self.impacts
                    .extend(e.informational_requirements.iter().cloned());
                continue;
            }
            if self.paths.len() >= self.q.limits.edges {
                self.limited = true;
                break;
            }
            self.paths.insert(e.id.clone());
            if let Some(req) = &e.version_req {
                let matches = self.s.graph.nodes.get(&e.to).is_some_and(|n| {
                    if let Some(exact) = req.strip_prefix("exact:") {
                        n.version == exact
                    } else {
                        VersionReq::parse(req)
                            .ok()
                            .zip(Version::parse(&n.version).ok())
                            .is_some_and(|(r, v)| r.matches(&v))
                    }
                });
                if !matches {
                    self.blocked = true;
                    self.gaps
                        .insert(format!("version/contract mismatch on {}", e.id));
                }
            }
            self.walk(&e.to, depth + 1);
        }
        self.active.remove(id);
    }
    fn finish(&mut self) {
        for e in self.s.graph.edges.values() {
            if self.selected.contains(&e.from)
                && self.selected.contains(&e.to)
                && e.relation == Relation::ConflictsWith
            {
                self.blocked = true;
                self.gaps.insert(format!("conflicting tuple: {}", e.id));
            }
        }
    }
}
fn report(
    s: &Snapshot,
    r: &ComposeRequest,
    mut w: Walk<'_>,
    rejected: Vec<String>,
    now: u64,
) -> Result<Report> {
    w.finish();
    let (mut disposition, evidence_ids, gaps) = evidence_for(s, &w.selected, &r.query, now);
    w.gaps.extend(gaps);
    if w.limited {
        disposition = Disposition::LimitExceeded;
        w.gaps
            .insert("traversal or candidate budget exceeded".into());
    } else if w.blocked {
        disposition = Disposition::Blocked;
    } else if w.selected.is_empty() {
        disposition = Disposition::Unknown;
    } else if w
        .selected
        .iter()
        .any(|id| s.graph.nodes[id].license.is_none())
        && disposition == Disposition::QualifiedForScope
    {
        disposition = Disposition::CandidateNeedsQualification;
    }
    let selected: Vec<_> = w.selected.into_iter().collect();
    let paths: Vec<_> = w
        .paths
        .into_iter()
        .filter_map(|id| s.graph.edges.get(&id).cloned())
        .collect();
    let required = r.approved_requirement_refs.clone();
    let informational_impacts: Vec<_> = w
        .impacts
        .into_iter()
        .filter(|id| !required.contains(id))
        .collect();
    let mut result = Report {
        id: String::new(),
        snapshot: s.revision,
        snapshot_digest: s.digest.clone(),
        request: r.clone(),
        disposition,
        selected,
        paths,
        evidence_ids,
        gaps: w.gaps.into_iter().collect(),
        rejected,
        required,
        informational_impacts,
        algorithm: ALGORITHM.into(),
    };
    result.id = digest(&result)?;
    Ok(result)
}
pub fn compose(s: &Snapshot, r: &ComposeRequest, now: u64) -> Result<Report> {
    query_valid(&r.query)?;
    if s.revision != r.query.snapshot || !valid_hash(&r.intent_digest) {
        return Err(AtlasError::Invalid("snapshot or intent digest"));
    }
    if r.approved_requirement_refs.len() > MAX_OPTIONS
        || r.approved_requirement_refs
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != r.approved_requirement_refs.len()
    {
        return Err(AtlasError::Invalid("approved requirement references"));
    }
    for id in &r.approved_requirement_refs {
        require_id(id)?;
    }
    let q = &r.query;
    let mut groups = Vec::new();
    let mut rejected = Vec::new();
    for cap in &q.required_capability_ids {
        let roots = candidates(s, q, Some(cap));
        if roots.is_empty() {
            let mut w = Walk::new(s, q);
            w.blocked = true;
            w.gaps
                .insert(format!("no compatible documented candidate for {cap}"));
            return report(s, r, w, rejected, now);
        }
        groups.push(roots);
    }
    if groups.is_empty() {
        return report(s, r, Walk::new(s, q), rejected, now);
    }
    // Explore the Cartesian product only under a hard total candidate limit.
    let product = groups
        .iter()
        .try_fold(1usize, |n, g| n.checked_mul(g.len()))
        .unwrap_or(usize::MAX);
    if product > q.limits.options {
        let mut w = Walk::new(s, q);
        w.limited = true;
        return report(s, r, w, rejected, now);
    }
    let mut first_blocked = None;
    let mut best = None;
    for ordinal in 0..product {
        let mut w = Walk::new(s, q);
        let mut at = ordinal;
        for g in &groups {
            w.walk(&g[at % g.len()].id, 0);
            at /= g.len();
        }
        w.finish();
        let item = report(s, r, w, Vec::new(), now)?;
        match item.disposition {
            Disposition::QualifiedForScope => {
                if let Some(prev) = best.take() {
                    let prev: Report = prev;
                    rejected.push(format!("alternative {}: {:?}", prev.id, prev.disposition));
                }
                best = Some(item);
                break;
            }
            Disposition::CandidateNeedsQualification => {
                if best.is_none() {
                    best = Some(item);
                } else {
                    rejected.push(format!("alternative {}: {:?}", item.id, item.disposition));
                }
            }
            _ => {
                rejected.push(format!("alternative {}: {:?}", item.id, item.disposition));
                if first_blocked.is_none() {
                    first_blocked = Some(item);
                }
            }
        }
    }
    let mut result = best.or(first_blocked).ok_or(AtlasError::Integrity)?;
    result.rejected = rejected;
    result.id.clear();
    result.id = digest(&result)?;
    Ok(result)
}
