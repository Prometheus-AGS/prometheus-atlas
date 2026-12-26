---
title: Why a knowledge graph?
---
# From finding information to choosing a system

A conventional retrieval system is good at answering "Which documents mention payments?" Building an application requires harder questions: which payment interface version fits this runtime, what additional capabilities it needs, whether its deployment boundary permits the intended operation, and whether the right revision was actually qualified.

A document retrieval result can be relevant without being sufficient. Increasing the number of search results does not identify a complete path or resolve incompatible constraints. A graph makes those relationships explicit and a bounded resolver can traverse them deterministically. Retrieval can still help propose new candidates; Atlas then records reviewed metadata and evaluates the relationships.

```mermaid
flowchart TD
    G["Human-approved requirement"] --> C["Candidate component"]
    C -->|requires| R["Prerequisite release"]
    R -->|implements| P["Protocol contract"]
    C -->|targets| D["Deployment profile"]
    R -->|qualified by| E["Exact evidence"]
    C --> A["Selection or explicit gap"]
    E --> A
    D --> A
    P --> A
```

## Why versioned evidence matters

A test that passed for version A does not prove that version B works, and a local fixture does not prove customer production readiness. Atlas keeps the metadata claim separate from independently trusted evidence, scoped to the subject revision, environment, fixture and outcome. A graph snapshot is immutable, so a recommendation can be inspected later against the facts it used.

## What the graph does not know

A graph can still be incomplete or wrong. A missing edge is not evidence of independence. A license not recorded is unknown, not automatically permitted. Bounded traversal may stop before reaching a solution. Atlas reports these limits rather than guessing an answer.

## Evaluate the theory

A fair test compares a flat candidate lookup and the graph resolver against the same frozen content, required capabilities, limits and reference outcomes. Measure exact selections, dependency completeness, constraint conflicts, missing evidence, and incorrect expansion of scope. Measure planning time only in a controlled comparison. The foundation has behavior evidence; generalized time savings have not yet been measured.

Further reading: [SurrealDB graph relations](https://surrealdb.com/docs/surrealql/statements/relate), [Semantic Versioning](https://semver.org/), and [Model Context Protocol](https://modelcontextprotocol.io/).
