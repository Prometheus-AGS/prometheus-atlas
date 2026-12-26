# Reuse and architecture analysis input (draft)
2026-12-26 — reconnaissance during Assess. Not an adopted Spec or Plan.

## Important distinction
The existing KBD factory-capability planner is a deterministic requirement/slice projection on a versioned adopted contract and evidence index. Atlas must discover reusable software components and determine candidate composition **before** that task ordering, then provide versioned requirements/dependencies/evidence references to the existing planner. It does not own task dispatch, execution approval, certification or closure.

## Candidate decisions pending Analyze/Spec
| Candidate | Evidence | Proposed disposition |
|---|---|---|
| Surreal Memory Server transport and SDK patterns | Local rev fcaa8970571d Cargo.toml pins SurrealDB and types 4.1.5, Axum 0.8, rmcp 3.17.0; src/api/mod.rs and src/mcp/http.rs implement dual entry surfaces; src/auth/mod.rs has Principal/TenantId; MIT license. | Adapt narrow patterns after reviewing the exact current pin and authority. Do not import the whole memory runtime or couple release cycles. |
| Existing memory graph schema | crates/surreal-memory/src/entity.rs uses named Entity and from/to string Relation; storage/surreal.rs create_relation, get_relations, get_graph use ordinary relation records and name-based lookups. get_graph loads entire entity/relation collections. | Build dedicated schema and bounded native typed graph edges with provenance, version and scope in Atlas. General-purpose memory API does not by itself satisfy typed version-aware relation traversal or composition certification. |
| Prometheus Knowledge | README at 2a2ac382750d describes immutable scoped snapshots and learning receipts. | Reference/adapt receipt provenance and source snapshot semantics; no duplicate memory or learning service. |
| Factory capability planning | Skill Pack source rev 649abc2e42b5 documented the immutable requirement index and ready/blocked/why/coverage projection; schema and helper exist in that checkout. | Integrate through schema-compatible export after validating exact installed contract; preserve existing planner. |
| KnowCraft | docs/architecture/project-map.md at 12c1200da179 is explicit about responsibilities and intended boundaries. | First planner client and representative composition domain; not a deployed factory claim. |
| Backstage software catalog | Official system model separates components, APIs and resources and their relationships. | Borrow vocabulary and descriptor interoperability where useful, not the backstage runtime. Atlas needs versioned graph constraints and proof, not a developer portal. |
| RAG / keyword search | Useful for finding possible relevant source documentation; no deterministic guarantee of compatibility or completeness. | Optional candidate retrieval. Native relationships, constraints and verification receipts form the source of truth. |

## Inventory scopes
`prometheus kbd projects --json` returned 228 registered replicas, 107 distinct logical project IDs, 139 standalone, 80 worktree, 8 recovered and 1 submodule; 10 read-only replicas. This is a useful discovery source, **not 228 distinct products** or a complete organizational catalog. Deduplicate logical project identity, repository identity and version; do not index worktree variants as independently shipped products. Other inventory sources: authorized GitHub organizations, known project roots, declared package manifests and published release artifacts. A project index may list planned and retired work without falsely labeling it available. Preserve collection receipts, inaccessible repositories as unknown, and explicit owner scopes. Start with the nine curated source records and expand with a repeatable read-only inventory classifier.

## Proposed graph
Versioned immutable nodes for product, project/component, component release, capability, interface/contract, deployment target, skill, composition, and evidence receipt. Relationship records belong to an authoritative scoped catalog and include source/target immutable IDs, type, version/contract range, provenance id, evidence class, validity interval, status and supersession. Separate documented depends/provides/consumes from verified interoperates-with and qualified-by. Match exact deployment/architecture, protocol, runtime, licensing, hard constraints and proof scope. Track a stable catalog snapshot revision; compare API surfaces on same revision.

Native graph relations should have typed IN/OUT targets when supported, with constrained unique indexes and immutable revision links. Validate exact language features against 4.1.5 at B4, not the current online docs alone. Use explicit bounded traversal, cycle handling, limits and deterministic constraint checking: candidate generation may use text retrieval, but traversal must return proof path and hard blockers. Do not rely on embeddings for edge integrity.

## Implementation risks to resolve
- Avoid turning private documentation or PII into catalog content; record minimized metadata and source pointers only; enforce access on every node and edge and every expansion.
- Local source docs can be dirty or stale: one FRF working tree README differed from its committed document. Seed records carry committed SHA256, never silently blend them.
- MCP/REST schemas need exact compatible transport/version authentication in local test. The upstream/current Context7 docs do not prove 4.1.5 behavior. Fix versions and executable test boundary in contract first.
- Need full metadata model; stable identity, published vs candidate vs deprecated/revoked, independent evidence, role-based lifecycle, conflict/rollback, transaction and optimistic concurrency. No generic raw query endpoint.
- Need measured benchmark: baseline equal model/harness/input, deterministic reference answers across a known graph, negative/cycle/stale/cross-tenant cases, total correct/rejected plans and time/cost, no fabricated production metric.

## Concrete evidence cases (Dec 26, second assessment pass)
See `catalog/candidates/cases/real-composition-evidence.json`. The actual isolated E4 work offers a stronger test than illustrative documentation. Sixty-six candidate operations passed in local SQL/Rust/TypeScript, and Kratos/Gate local token issuance and denial after revocation were witnessed, yet the exact Gate/FRF image tuple was blocked: ES256 rejected, and Ack returned OK without durable authenticated delivery. Keep the positive and negative separate and scope each to the observed version, environment, fixture and private receipt digest. This demonstrates why individual component certification is insufficient. Do not infer that every FRF version is broken.

Clinical reference correction: the accepted direction in TH-CA-001 is Go FHIR R4 plus dedicated local PostgreSQL on the same practice-owned Mac Studio as BossFang, UAR and local inference. Flint Forge compatibility may be qualified for that local database, but a shared Forge service is not part of that requirement. The source specification is design evidence, not real deployed clinical qualification.

Benchmark both docs-only and graph-assisted planning over identical frozen facts and source/evidence timestamps, same model/harness, policy, budget, prompt and independent reference answer. The differing variable is graph structure/traversal support, not knowledge freshness or access. Measure correctly rejected incompatible tuples, correct selections and traceability, then time-to-accepted plan and cost. Preserve unsuccessful examples.

## Scope noninheritance
See `catalog/candidates/cases/scope-noninheritance.md` for a paired candidate assessment fixture derived from the user-reported October UAR/Boss lifecycle scope issue and independently read closed UAR #421. A dependency edge can inform impact without conferring authority to add requirements, reopen a phase, or change closure. Assess the existing KBD projection against the same immutable graph and two different authorized intents; do not change the historical UAR or Boss work.
