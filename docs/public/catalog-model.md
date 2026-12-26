---
title: Catalog model
---
# Model capabilities and their dependencies

Each node has a stable identity and a distinct revision identity, scoped tenant, exact version, kind, claim status, source provenance and optional constraints. Provenance includes repository, commit, relative artifact path and SHA-256 digest, compared against a locally trusted manifest.

| Node kind | Meaning |
|---|---|
| Component | Reusable software or service |
| Release | A particular versioned artifact |
| Capability | A function a planner may need |
| Contract | An interface or protocol commitment |
| Deployment | A relevant execution environment |
| Skill | Reusable agent expertise |

Relations describe what is provided, required, consumed, implemented, targeted, compatible, conflicting or superseded. A relation may include a version requirement and evidence references. Dependencies are directed; reverse dependency results describe possible impact rather than permission to change a project.

```mermaid
flowchart LR
    Release -->|provides| Capability
    Release -->|requires| Runtime
    Release -->|implements| Contract
    Release -->|requires_skill| Skill
    Release -->|qualified_by| Receipt
    NewRelease -->|supersedes| Release
```

## Authoring and immutable history

The catalog accepts reviewed typed changes at an explicit expected head. An unchanged exact idempotent replay returns the original receipt. A changed payload under the same actor, tenant and request ID conflicts. A stale head conflicts rather than overwriting another update. Supersession creates new revision history; prior snapshots retain their meaning.

Qualification edges have separate admission rules: an ordinary metadata author cannot confer evidence status. The verifier can only admit a receipt matching the independently trusted tuple.

## Assessment metadata

During assessment and planning, capture actual repository revision, what the component supplies, supported interfaces, dependencies, supported environments, version restrictions, license, maintainer, source, and evidence status. Inspect the source and classify uncertainty; do not turn an aspirational README into a deployment claim. Only import approved metadata, not raw history or user records.
