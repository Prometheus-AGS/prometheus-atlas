# PA-PLAN-001 — proposed bounded foundation execution

One KBD phase `atlas-foundation`, one existing OpenSpec change `add-atlas-capability-graph`, ten production tasks. No code authored or compiled yet. This is an unadopted proposal pending review, canonical registration, exact contract digest binding and operator authority.

| Task | Dependency | Deliverable | Owner/route |
|---|---|---|---|
| 1.1 | Adopted Spec/Plan + contract | Rust workspace with exact 4.1.5 DB/SDK/types, lockfile, domain IDs, source evidence/constraints/status/report and auth types | Loci via existing Codex environment |
| 1.2 | 1.1 | Deterministic scoped manifest metadata ingestion and validated provenance/idempotency request model | same |
| 2.1 | 1.2 | Separate SurrealDB 4.1.5 remote adapter, typed relations, immutable snapshot and atomic CAS/audit | same |
| 2.2 | 2.1 | Scope enforcement, immutable proof registration/reference and exact selective invalidation | same |
| 3.1 | 2.1, 2.2 | Candidate discovery + deterministic bounded graph traversal and constraint solver | same |
| 3.2 | 3.1 | Snapshot/tuple validation, evidence trace, scope noninheritance and evidence-only Plan report export | same |
| 4.1 | 3.2 | Real Axum REST service and shared-domain authenticated management/read endpoints | same |
| 4.2 | 3.2, 4.1 | Actual rmcp private streamable HTTP service and resources; per-request auth, fixture-safe configuration, startup and health | same |
| 5.1 | 4.2 | Curated initial metadata, importer candidate manifest and local startup instructions | same |
| 5.2 | 5.1 | Source/rights/limits and graph/flat baseline documented, actual operator workflow and reporting | same |

## Source boundaries and concurrency
One owner on the new T7 repository. No changes to proven global Skills/KBD, Verify, Throughline, existing customer/product releases, live DBs, Ory, UAR, or KBD requirement ledger. Use authorized committed source metadata only, compare actual versions and keep unauthorized/inaccessible sources unknown. No credentials in fixtures/commits. Existing installed pack schema absence recorded; no workaround that silently rewrites package. Rust style/CLEAN architecture and selected VLBV method, not per-task generated code verification. If a task introduces incompatible assumptions, checkpoint and return to operator for a scoped decision; do not invent a new requirement. Each task records outcome and source changes; only canonical writer transitions tasks. No second writer or unbounded subagent fan-out.

## B4 boundary and proposed budget
After all production tasks complete (and independently reviewed per existing lifecycle), write executable BDD/oracle scripts aligned to frozen PA-V-01..07 expected facts, then perform one end-of-phase value verification packet using actual isolated local SurrealDB 4.1.5, real Rust binary, real HTTP/MCP clients, independently authenticated read-only database observer, unique local scratch/ports, immutable fixture digests. No production data, no cloud, no paid calls, no automatic promotion. Exact commands in `contract-UNSIGNED.json`; all seven positives and all real rejection/no-effect controls, then per-scenario deliberate false expected fact must trigger the comparator with exact exit 42. Generic Cargo checks cannot earn scenario acceptance. No repeated loops, no new B4 until approved. Proposed ceiling: 120 minutes, 120 tool calls, 1 first-run failure, 1 bounded repair attempt, 3 consecutive no-progress actions, local B4 ≤30 minutes, 4 CPUs, 8 GiB RAM and 12 GiB scratch. No token-spend authorization; explicit operator adoption and subsequent boundary approval required. `UNKNOWN` token budget, no paid inference fallback. If limit exceeded or fixture missing, record BLOCKED not PASS and stop. One machine-wide Cargo build at a time; do not interrupt E4 or other running jobs. Local review limitations: exact producer identity inaccessible; Qwen3 local critic provides review findings only, not frontier proof.

## Reflect and handoff
Read independent scenario ledger, actual expected vs observed values, negative sensitivity receipts, source/image hashes, B4/B5 failures and restoration. Report real capability, unsupported environment, current unknowns, whether benchmark was deterministic versus model-based, unexercised conditions. Produce Throughline Outcome Story reconciled against confirmed before.json and evidence; record KBD Reflect, keep contract identity, preserve immutable evidence and pending approvals, README runbook, local commit and no external push until explicitly permitted. Do not declare release-eligible or authorized from code/green tests without outcome evidence and actual gate authority.
