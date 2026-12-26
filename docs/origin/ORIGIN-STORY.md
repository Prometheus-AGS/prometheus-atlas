# Origin Story — Prometheus Atlas
**ID:** PA-OS-001 · Revision 0.1 · 2026-12-26 · Draft for intent review

## Why this exists
A person should be able to describe a substantial application they want, and have an AI agent determine a sound implementation from the technology we already have. Today an agent often begins with general knowledge or a pile of documentation, rediscovers our stack, makes incompatible choices or invents capabilities, and creates code that duplicates an existing project. Documentation search can find relevant sentences but cannot reliably answer which version of a library depends on which protocol, whether two individually successful components have ever been qualified together, or whether a proposed deployment respects the user's privacy, runtime and costs.

Atlas connects that knowledge. Assess and Plan create structured evidence-linked catalog metadata in a graph, capture dependency and compatibility edges, and make the graph available to planning agents using Rust REST and MCP. The planner can propose an architecture, inspect alternatives, explain constraints, and return a reproducible composition with qualification work instead of guessing. Throughline provides intent and outcome; Atlas provides grounded candidate components and relationships; the Prometheus Skill System executes; KnowCraft assembles work; Prometheus Verify produces evidence.

## Intended outcome
For a single prompt describing an application, an authorized planner can query a scoped catalog, traverse transitive dependencies and interoperability relationships, and produce a version-pinned composition with explicit reasons, unsupported or unknown gaps, evidence references, and required qualification scenarios. No inferred relationship becomes a proven relationship without evidence. The operator can manage catalog metadata with a Rust REST interface; the same graph is available to MCP clients. SurrealDB 4.1.5 is the exact storage and traversal implementation. A durable manifest may be generated from source inspection in KBD Assess and enriched or selected during Plan. Outcome/verification evidence can advance claims in a later authorized registration with immutable provenance.

## Audiences
KnowCraft's planning agents first; Prometheus KBD planners in Codex, Claude Code and other harnesses; human CTO and forward-deployed operators; product and platform maintainers managing reusable assets.

## Scenes and value rules
| ID | Representative scene | Observable promise | Independent disproof |
|---|---|---|---|
| PA-S01 | Planner sees an unfamiliar goal and searches reusable capabilities | Returns scoped candidates with exact ID, revision, status, evidence, reason | Invented component, unscoped disclosure, unsupported status |
| PA-S02 | A medical appliance needs records, identity, inference and desktop delivery | Graph follows multi-hop dependencies, platform constraints and compatible contracts; reports unknown or missing edges | Flat document relevance alone, hidden incompatible protocol or wrong target, stale evidence |
| PA-S03 | Two versions, one released and one planned | Candidate plan chooses eligible version, labels planned gap and explains alternative; does not fake qualification | Planned/unverified version treated as deployable |
| PA-S04 | Catalog author adds or revises a component/relationship through REST | Validates metadata, scope/provenance and optimistic concurrency; independently read back graph revision | Unauthorized write, dangling edge, lost update, false receipt |
| PA-S05 | Different MCP and REST consumers query same snapshot | Identical facts and evidence references; scoped bounded graph traversal, stable structured output | REST/MCP divergence, cycle explosion, hidden cross-tenant data |
| PA-S06 | A composition passes VLBV verification, then a component changes | Evidence remains tied to exact versions; changed composition needs fresh proof and recommendations reflect status | Stale proof upgrades a new version, unverifiable success |
| PA-S07 | A request has contradictory goals or a missing capability | Returns actionable blocked/gap state and alternatives without executing or provisioning anything | Confident incomplete plan, unapproved side effect, forced use of ineligible internal component |

## Initial constraints
Reuse existing Prometheus infrastructure, not duplicate Prometheus Context, Throughline, UAR, knowledge or verification services. Graph nodes represent components, capabilities, versions, APIs/contracts, deployment environments, skills, requirements, evidence, qualified composition; typed relationship edges include provides, requires, interoperates-with, replaces, conflicts-with, qualified-by, requires-skill, targets, and derives-from. Edge claims have provenance and lifecycle state. Distinguish verified source data from candidate metadata and synthetic fixtures. Exact graph schema, auth boundary, ingest/update behavior, REST and MCP contracts, initial metadata seed, benchmark design and release boundaries are assessment/specification decisions, not accepted implementation yet. No paid model usage, production writes, secret collection or broad source ingestion in initial qualification. No automatic activation/deployment from planner output.

## Success measurement
Compare comparable planning cases with and without Atlas on the same authorized model/harness and scope: valid reusable component precision/recall, dependency/interoperability violations, false claims, completeness of plan and evidence, correction iterations, time to accepted plan and total cost. Include negative cases and independent human or deterministic reference adjudication; no performance improvement claimed before the experiment. KnowMeet and the clinical appliance are candidate illustrative compositions, not automatic certification.
