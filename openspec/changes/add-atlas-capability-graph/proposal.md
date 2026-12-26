# Change: Add Prometheus Atlas capability graph

## Why
An AI planning a complete application should be able to reuse the right versions of our existing projects, rather than rediscovering the stack, duplicating code, or treating plausible documentation matches as proven compatibility. Confirmed Throughline PA-OS-001 defines seven observable scenes.

## What Changes
- Versioned tenant-scoped native SurrealDB 4.1.5 entity/edge catalog and immutable provenance/snapshots.
- Rust REST management and read APIs; private MCP structured discovery/composition/resources sharing the same application layer.
- Deterministic bounded dependency traversal, constraint validation, unknown/conflict explanations and exact evidence tuple eligibility.
- Read-only source-manifest onboarding metadata, versioned report export and unchanged KBD requirement ownership; candidate metadata supplied from Assess and Plan.
- Independent end-of-phase actual local service/DB/REST/MCP qualification; outcome/reflection only from observed evidence.

## Impact
- Affected specs: atlas-capability-graph (new).
- Scope: new Atlas repository only; existing source projects and KBD planner remain read-only references. No production deployment, customer records, paid inference, DB-as-a-service, or changes to proven builds or global skills. No automatically promoted candidate or tool execution. KnowCraft is the intended first consumer; live integration is outside this foundation unless independently authorized.
