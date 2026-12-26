---
title: Architecture
---
# A planning service, not an execution authority

Atlas uses clean architecture: domain rules are independent of storage and transports. The Rust service exposes REST and private stateless MCP streamable HTTP. Both use the same application layer and exact SurrealDB 4.1.5 data model.

```mermaid
flowchart TD
    P["Planner or catalog maintainer"] --> REST["Axum REST"]
    P --> MCP["rmcp streamable HTTP"]
    REST --> G["Scoped identity and request checks"]
    MCP --> G
    G --> APP["Application: discovery, resolve, catalog changes"]
    APP --> DOM["Domain: revisions, constraints, evidence"]
    APP --> AD["SurrealDB adapter"]
    AD --> DB["Versioned graph and receipts"]
    APP --> REPORT["Evidence-only planning candidate"]
    REPORT -. reviewed by .-> K["Operator and canonical planning system"]
```

| Crate | Responsibility |
|---|---|
| atlas-domain | Typed entities, versions, relations, request and evidence integrity |
| atlas-application | Scope-aware operations, bounded composition, report generation |
| atlas-surreal | Native relations, atomic compare-and-swap snapshots, durable receipts |
| atlas-service | Axum HTTP, rmcp, local grants, transport error handling |

A planning request pins a snapshot and produces selected identities, directed prerequisites, evidence, gaps and rejected alternatives. Queries are read-only; metadata changes require an explicit author operation. Evidence requires a separate verifier role and pre-established trusted receipt tuple.

## Integration boundary

Throughline describes why a job exists and what success means. Prometheus and KnowCraft manage approved work, execution and acceptance. Atlas supplies evidence for their planning decisions. It does not create requirements, approve a release, provision infrastructure, or make changes to other projects. A downstream reverse impact remains informational.

The initial profile is loopback only; it is not a general production identity or multi-site tenancy implementation.
