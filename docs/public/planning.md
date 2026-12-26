---
title: Planning with Atlas
---
# From a prompt to a defensible proposal

Consider a request for a practice-local application with retrieval, inference, role-scoped access and a clinician interface. The planner first clarifies the intended outcome and the deployment boundary. Atlas helps identify reusable components and their required runtimes rather than selecting by name alone.

1. Preserve the approved requirement references and intent digest.
2. Read the current catalog head and explicitly pin the snapshot.
3. Discover candidates for the required capability IDs.
4. Resolve the directed dependency paths under exact constraints.
5. Inspect the returned gaps, conflicts, evidence and rejected alternatives.
6. Attach only relevant selected revisions and evidence to existing scope.
7. Review the plan, then validate the composition against the current head before use.

```mermaid
sequenceDiagram
    participant O as Operator
    participant P as Planner
    participant A as Atlas
    O->>P: Goal and constraints
    P->>A: Read and pin snapshot
    P->>A: Discover and resolve
    A-->>P: Selections, prerequisites, evidence, gaps
    P-->>O: Proposed plan for review
    P->>A: Validate exact report
    A-->>P: Current or stale
```

If a prerequisite is unknown, assess it. If evidence is missing, qualify it in the appropriate environment. If constraints conflict, propose an alternative or seek the operator's decision. An attractive graph path cannot authorize expanding scope.

Atlas caps traversal at 8 hops, 500 nodes, 2,000 edges and 50 alternatives; the request size is limited to 256 KiB. Request smaller limits as needed. A report includes its pinned snapshot identity and explicit selected revisions. The planning sidecar is informational rather than a signed work ledger.

For a practical API walkthrough, see [REST and MCP](api.md).
