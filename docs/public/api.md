---
title: REST and MCP reference
---
# Interface reference

The foundation exposes a local HTTP service. All routes except the health check require a scoped bearer identity. A transport session identifier is not an identity. The API never exposes raw SQL.

| HTTP method and path | Purpose |
|---|---|
| GET `/healthz` | Anonymous health |
| GET `/v1/catalog/snapshots/current` | Read current snapshot |
| GET `/v1/catalog/snapshots/{revision}` | Inspect historic snapshot |
| GET `/v1/components?snapshot=N` | List component, release or skill revisions |
| GET `/v1/components/{id}?snapshot=N` | Read exact component |
| GET `/v1/capabilities?snapshot=N` | List capabilities |
| POST `/v1/discovery` | Discover candidates |
| POST `/v1/compositions/resolve` | Resolve dependencies |
| POST `/v1/compositions/validate` | Validate a supplied report |
| GET `/v1/reports/{id}` | Read stored report |
| POST `/v1/catalog/changes` | Author metadata with expected head |
| GET `/v1/catalog/changes/{id}` | Reconcile a mutation receipt |
| POST `/v1/evidence/receipts` | Admit independently trusted evidence as verifier |

Use a real snapshot number from the current-snapshot response, not the example number below. Optional `cursor` and `limit` support bounded listing; repeat with the returned cursor on the same snapshot.

Discovery request example (illustrative; required capability IDs come from your scoped catalog):

```json
{
  "snapshot": 1,
  "text": "inference",
  "required_capability_ids": [],
  "constraints": {},
  "limits": {"depth": 6, "nodes": 100, "edges": 200, "options": 10}
}
```

Composition adds the exact 64-hex intent digest and approved requirement references. Do not fabricate them: obtain them from the accepted plan. Its result includes a report and evidence-only planning candidate. Validation recomputes the report at its given snapshot and checks current state; a head change calls for intentional re-resolution.

## MCP

Use a compatible MCP client against the loopback `/mcp` streamable HTTP endpoint and supply the same authorized grant. Discover its live tool schemas before sending requests.

| MCP tool | Purpose |
|---|---|
| `find_capabilities` | Scoped discovery at an immutable snapshot |
| `get_component` | Read by exact scoped ID and snapshot |
| `resolve_dependencies` | Bounded resolution and planning sidecar |
| `validate_composition` | Validate an exact report |

MCP also provides scoped catalog resources. It does not offer mutation tools in this foundation. If authorization, database integrity or time limits prevent a read, the service reports failure; it does not pretend an empty result proves no matching capabilities exist.
