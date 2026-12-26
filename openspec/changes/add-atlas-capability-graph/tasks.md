## 1. Atlas production workspace and domain
- [ ] 1.1 Create Rust workspace, exact dependency pins and typed capability, release, graph provenance, scoped identity, error and report contracts.
- [ ] 1.2 Implement validated source-manifest candidate ingestion, stable identities, source hashes, tenant/visibility, and immutable metadata lifecycle.

## 2. Durable graph and evidence service
- [ ] 2.1 Implement SurrealDB 4.1.5 remote adapter, schemafull native typed relations, atomic snapshot CAS, idempotent receipts and scoped readback.
- [ ] 2.2 Implement scoped role policies, evidence registration, immutable status and exact dependent invalidation with historical snapshots.

## 3. Deterministic planning resolver
- [ ] 3.1 Implement bounded candidate discovery, multi-hop constraint resolution, cycle/unknown/conflict handling and canonical evidence paths.
- [ ] 3.2 Implement deterministic composition validation and scope-preserving evidence/report export for existing factory planner; preserve canonical requirement IDs and authority.

## 4. Actual REST/MCP surface
- [ ] 4.1 Implement shared-domain Rust REST CRUD/typed changes, query/read endpoints and authenticated role/error boundaries.
- [ ] 4.2 Implement real rmcp streamable HTTP tools/resources, per-request authorization and local service config/provisioning runbook.

## 5. Complete initial catalog handoff
- [ ] 5.1 Convert authorized assessed candidate metadata and minimized source/receipt evidence into initial seed manifest; provide local startup and supported playground/documentation.
- [ ] 5.2 Document interpretation and export to Plan, deterministic graph-vs-flat baseline design, limits and operator handoff; no release or speedup claims before verified evidence.
