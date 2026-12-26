# Prometheus Atlas

<p><img src="website/static/img/knowme-light.svg" alt="KnowMe" width="46" align="middle" /> <strong>Capability intelligence for agentic software planning</strong></p>

[Documentation portal](https://prometheus-ags.github.io/prometheus-atlas/) · [Documentation source](docs/README.md) · [API reference](docs/public/api.md) · [Theory](docs/public/theory.md)

Atlas helps an agent assembling an application discover the capabilities we already have, along with their exact versions, constraints and evidence. It is a **planning aid, not an execution authority**.

> Foundation candidate: locked Rust check/build/Clippy passed; all seven actual isolated behavior scenarios and seven explicit sensitivity checks passed. Formal KBD closure remains blocked by missing native per-item signed receipt admission. No production release or customer-data access. See [Outcome Story](docs/origin/OUTCOME-STORY.md).

## Why Atlas

A library search can return an appealing package without seeing the prerequisite runtime, protocol, version conflict, deployment boundary or missing qualification. Atlas preserves those relationships in a versioned SurrealDB graph. The same scoped graph supports deterministic composition through a Rust REST API and a private MCP interface. Throughline defines the desired outcome; Prometheus/KBD and KnowCraft decide work and acceptance. Atlas suggests candidate selections and evidence; it cannot expand scope or close work.

See [Origin Story](docs/origin/ORIGIN-STORY.md), [specification](docs/specification/ATLAS-SPEC-CANDIDATE.md), [approved plan](.kbd-orchestrator/phases/atlas-foundation/plan.md), and [local operator runbook](docs/operation.md).

## Architecture
- `atlas-domain`: typed revision identities, source provenance, constraints, evidence and immutable reports.
- `atlas-application`: role-scoped operations, bounded directed graph resolver, evidence trust and scope-preserving planner sidecar.
- `atlas-surreal`: exact SurrealDB 4.1.5 remote SDK, native relations, atomic CAS snapshots, immutable request receipts and graph readback.
- `atlas-service`: Axum REST and actual rmcp streamable HTTP. The initial loopback profile uses an explicit local identity registry, not a production authorization scheme.

## Status and constraints

See [source assessment](.kbd-orchestrator/phases/atlas-foundation/assessment.md) and [candidate seed](catalog/candidates/assessment-seed.json). Curated committed source documents are candidate metadata, not verified runtime functionality. Unknown licensing, missing evidence, conflicting constraints and capacity limits are explicit. Plans never mutate other repositories or existing KBD authority. See [catalog operation and qualification](docs/operation.md).

## Documentation development

The KnowMe-branded Docusaurus portal builds from the reviewed `docs/public/` directory. Run `cd website && npm ci && npm run build && npm run verify`. GitHub Actions publishes only the static site on main; private engineering evidence remains outside the public artifact. See [site maintenance](website/README.md).
