# Atlas foundation — Assess
**Phase:** atlas-foundation · **Intent:** PA-OS-001 revision 0.1 draft · **Date:** 2026-12-26
**Outcome:** an authorized planner produces a version-pinned, evidence-linked architecture using compatible reusable components, with gaps surfaced rather than invented. REST manages catalog metadata and MCP reads the same scoped immutable graph.

## Existing assets and material findings
- The new local project is on T7; no runtime yet. Managed OpenSpec completed initialization with pack pin 2.3.0; registry latest 2.4.2 was detected, so do not claim latest or swap the pack-managed version.
- Local Surreal CLI reports **4.1.5** for macOS arm64. Rust compiler and Cargo 1.100.1 available. T7 had about 92 GiB free before assessment; no builds or new services started.
- `surreal-memory-server` is the strongest reference implementation: its checked-out Cargo workspace pins SurrealDB SDK and types =4.1.5, Axum 0.8, Tokio 1.50.0 and rmcp =3.17.0; source folders provide REST, MCP and typed graph storage. Inspect exact implementation and license before adopting patterns. Keep Atlas domain catalog independent from personal memory.
- `prometheus-knowledge` owns scoped immutable knowledge snapshots and learning receipts; use references, not a duplicate learning system.
- Existing KnowCraft project map is directly relevant architecture intent, not release evidence. It identifies Throughline, KnowDesign, Prometheus Skill System, UAR, Locus, BossFang, Flint Dispatch, Flint Forge, Flint Realtime Fabric, Ory/Flint Gate, Agentic IPFS and other services. Atlas should expose versioned component knowledge to KnowCraft.
- Existing Prometheus Skill Pack source has `shared/scripts/factory-capability-plan.mjs`, `schemas/factory-capability-planning-index.schema.json` and evidence-bound deterministic `ready/blocked/why/coverage` projection. It orders requirements, not component graphs. Atlas should emit source component/contract references and composition evidence compatible with its adopted requirement index; do not change existing planner or KBD authority. Installed skill references the mechanism but current on-disk flat skill tree did not expose that exact shared script; analyze packaging separately.
- Throughline README describes story and lifecycle tooling, not blanket release validation. UAR readme in local checkout advertises rc.6, while user has identified a later rc.7; catalog must retain this exact ref as documented candidate and reconcile actual releases before declaring eligibility.
- Forge README describes Gate and FRF dependency edges; this is documentation evidence only.
- [Backstage system model](https://backstage.io/docs/features/software-catalog/system-model/) is useful prior art for systems/components/APIs/resources; [MCP resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources) and [tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) are access surfaces. Context7 current Surreal docs explain typed relation tables and bound queries but did not establish exact 4.1.5 compatibility; qualify against the exact installed database and pinned SDK.
- Initial candidate metadata: `catalog/candidates/assessment-seed.json` carries committed document hashes and revisions for available references and explicitly separates unresolved and documented claims from actual qualification and deployment. No source bodies, keys, data records or full repository histories are ingested. These are curated starters, not the global catalog.

## Required analysis
Analyze cannot be skipped. Determine if reusable Surreal Memory Server graph/connect/auth pieces should be adopted, adapted or referenced, versus building Atlas-specific graph schema and planning engine. Examine exact source code, license and dependency pins, MCP transport/auth compatibility and current project catalog inventory. Inspect receipt contracts from Prometheus Verify and Throughline before defining evidence semantics. Assess whether KBD capability-planning index can consume Atlas composition reports without modifying the established planner.

## Requirements for spec and plan
1. Metadata is produced by assessment from authorized source inspection, manifests and versioned facts; plan writes selection, blocked reasons, dependency graph and source-specific gaps, never an unsupported qualification status. Immutable claims with checked provenance, origin, confidence class and visibility. Version and evidence update invalidates only affected plan relationships.
2. Catalog management REST CRUD must be authenticated, scoped, auditable, validated and idempotent or concurrency-controlled; no arbitrary SQL, tool execution or external effects. Reads and writes through same Rust domain layer; use restricted tenant DB authority, explicit graph snapshot; no browser credentials.
3. MCP tools return machine-readable bounded graph queries and composition recommendations with reasons, version pins, relationship paths, evidence refs and gaps. MCP resources expose scoped manifests/contracts, not raw secrets. Planning tool does not launch a model or choose cost-based dispatch.
4. Graph closure must validate transitive dependencies, cycles, alternative providers, conflicts, versions, features, platforms, privacy/cost, evidence freshness, and composition-level qualification. Unsupported edge = unknown or blocked, not magically inferred compatibility. Deterministic baseline independent of semantic similarity; optional RAG may suggest candidates but cannot authorize composition.
5. Test both actual REST and MCP against a fresh local SurrealDB 4.1.5 instance at VLBV phase boundary (B4), not helper-only. Scenarios include persistence, revision concurrency, same-snapshot parity, deep graph traversal, conflicting dependencies, unknown/stale evidence, cycle limits, authorization, and independent graph readback after restart. No production writes, paid inference or cloud deployment.
6. Demonstrate comparison to a flat document retrieval baseline using equivalent prompts and fixture policies. No speed/quality improvement claim until measured.

## Gaps and risks
- Global project inventory location and freshness need reconciliation; not all local dirs correspond to maintained products.
- Exact authoritative releases, license status, contract versions, compatibility and deployment receipts require per-component inspection; no production qualification or real component availability asserted.
- Need approved full origin and spec, stage handoff, contract adoption/authority, plan, execution and reflect. Build/test not run yet. No real catalog database or public service provisioned.
- Multi-tenant visibility boundary, published/owner-only manifests, same-brand service reuse and starter domains require review. Default safest option private internal catalog, separate staged candidate from verified release. External sharing later.

## Additional observed context
The existing Surreal Memory Server entity/relationship code uses name/string relations and a complete graph read; do not use its generic graph storage as the Atlas domain model. Its REST/MCP, auth and exact SDK pins are reuse candidates. `prometheus kbd projects --json` returned 228 replicas and 107 distinct project IDs; deduplicate before classifying. See `docs/assessment/reuse-analysis-draft.md`. Initial nine source documents were resolved to committed hashes; FRF's working document differed from committed bytes, making immutable versioning essential. Model configuration metadata preflight returned OK; no adversarial model call or paid inference executed. Derived method context correctly reports adopted contract missing; assessment and design remain candidate-only with no execution authority.

A real composition negative is now available from the E4 synthetic local qualification: exact Gate ES256 to FRF tuple fails and its no-op Ack does not demonstrate durable delivery despite 66 separately passing local candidate operations. Positive local identity-route evidence has narrower scope. The clinical appliance example requires co-located Go FHIR and dedicated PostgreSQL, not a shared Forge service. Sanitized version-bound cases are in `catalog/candidates/cases/real-composition-evidence.json`, with private receipt hashes and no clinical/prayer records. Both benchmark arms must receive identical frozen facts. Origin Story bytes awaiting approval remain unchanged.

## Operator-approved intent and scope control
2026-12-26: operator explicitly approved PA-OS-001 v0.1 (reviewed SHA 1cca59bca2bfe78eb39492edaf4a3b8732802bc4dedb5351766b58f57aa62eb0); official Throughline confirm succeeded. No adopted contract or code authority yet. Scope noninheritance candidate fixture derived from UAR #421 is recorded in catalog/candidates/cases/scope-noninheritance.md. Late assess:before recall was invoked at actual recovery time, not claimed to have run at initial phase entry.

## Recalled lessons applicable to Atlas
- “Preserve exact source and failure evidence before validation repairs” (2026-10-05): store immutable source and receipt digests, report candidate/accepted/deployed statuses independently, and retain negative review or test artifacts.
- “Default verification demos to agent-run with a recorded operator authorization” (2026-10-11): qualify the actual local service without consuming CTO attention until independent readback; reserve adoption/production approval for the operator.
- “A feature operation that prints its full file list doubles as the authoritative published-set manifest” (2026-10-11): catalogue a stable source-controlled manifest and exact release receipts rather than an after-the-fact filesystem reconstruction.
No recalled knowledge gaps were recorded. No private recall payload is copied into the catalog.

## Independent source readback responding to local critique round 1
The review packet treated paths relative to the new Atlas checkout; neither belongs there. Both were independently read at source repository `Prometheus-AGS/prometheus-skill-system` checkout `prometheus-skill-pack`, exact committed revision 649abc2e42b5. `schemas/factory-capability-planning-index.schema.json` SHA-256 4b71ca0daf18c1b0090f3f4f40db2d72039e1f123addcf14273446c5f87e795f; `shared/scripts/factory-capability-plan.mjs` SHA-256 4e237843edfb8294f5154d9713e4787c8e05730e71d10c817f8581d60a800119. Rechecked installed pack: script present, schema missing at expected flat package path. Integration export must target exact source schema; an installed distribution missing that schema cannot claim end-to-end planner integration; do not change global pack or existing planner within this phase. Atlas must not depend on a source tree path in production. This is a packaging risk, not reason to build a second planner.

Exact Surreal SDK and surrealdb-types 4.1.5 cached Cargo manifests inspected; both are available locally. No Atlas code or Cargo manifest exists yet; pins are an approved requirement, not an implemented or qualified dependency. Surreal CLI 4.1.5 previously observed. Cached SDK license is BSL 1.1; internal fixed catalog functionality only, no customer database-as-a-service. License review required prior to commercial/public database functionality.

Local review Qwen3 8B, on-device only, completed as a fresh-context critique; producer exact model identity unavailable and role independence checker explicitly degraded; not frontier certification. Round 1 found two relative-path evidence gaps and one exact-version warning, addressed above. Original negative report retained. No private memory body or unrelated source code included.

## Unresolved review findings
Two-round artifact review cap reached (BLOCK). Preserve the critical findings verbatim and carry forward to Analyze. Exact frontier independence remains unverified; the local model is a limited critique, not independent closure certification.

```json
{
  "severity": "CRITICAL",
  "file": "assessment.md",
  "line": 22,
  "claim": "Assessment claims Prometheus Skill Pack contains missing files without verifying their existence",
  "evidence": "Cited paths show schemas/factory-capability-planning-index.schema.json and shared/scripts/factory-capability-plan.mjs are missing, but assessment.md states 'existing Prometheus Skill Pack source has' these files without checking their actual presence",
  "suggested_fix": "Verify file existence in the current checkout before asserting their presence; update cited_paths to reflect accurate file status"
}
```

```json
{
  "severity": "CRITICAL",
  "file": "assessment.md",
  "line": 58,
  "claim": "Assessment misses required metadata verification for versioned evidence",
  "evidence": "Goals demand versioned evidence-linked metadata, but assessment.md only mentions 'committed document hashes' without showing how metadata versioning is implemented or verified",
  "suggested_fix": "Add specific analysis of metadata versioning mechanisms and evidence linking protocols"
}
```

Disposition: previous readback independently confirmed the two committed files exist in the other repository; the review packet still sees them missing relative to Atlas. Do not falsely assert installed schema availability. Metadata versioning implementation does not exist in this greenfield project; this remains a build requirement, and Analyze/Spec must define snapshot identity, edge provenance and receipt binding with real B4 readback. WARNING: planner compatibility is analyzed next, not presumed.
