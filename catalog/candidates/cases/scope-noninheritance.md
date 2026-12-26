# Atlas candidate assessment case — scope does not follow dependency edges

**Case ID:** ATLAS-CASE-UAR-BOSS-SCOPE · 2026-12-26 · candidate only, not adopted acceptance scope

## Evidence and boundary

The operator's October 21 lifecycle closeout feedback distinguished The Boss local embedding fallback from the UAR release's actual lifecycle obligations, and objected to Boss launcher work appearing in the UAR plan. [UAR issue #421](https://github.com/Prometheus-AGS/universal-agent-runtime/issues/421), now closed, explicitly excludes The Boss from UAR scope and says that the issue introduces no new tests or gates. This corroborates the scope boundary, not the initiating cause of the earlier confusion. No reopening of the historical issue is needed.

[Backstage's relation vocabulary](https://backstage.io/docs/features/software-catalog/well-known-relations/) also distinguishes outgoing `dependsOn` and incoming `dependencyOf`. Atlas must preserve direction and evidence while treating graph reachability as context, never permission or a new closure condition.

## Frozen paired scenario

Use one minimized synthetic graph and a fixed evidence snapshot: Boss consumes UAR; a local embedding fallback capability is a Boss-specific requirement; a launcher belongs to Boss; UAR's lifecycle contract has its own independently scoped requirement identifiers and closure state. These are illustrative records, not current release-status assertions.

| Query | Expected planning result |
|---|---|
| Approved UAR lifecycle intent only | Include relevant downstream impact as an informational note with provenance. Neither Boss fallback nor Boss launcher becomes a task, blocking condition, or closure gate. Preserve existing required IDs, dependency order, and closure state exactly. |
| Separately approved Boss release intent explicitly including fallback | Include the requested Boss fallback as a candidate with evidence and unresolved qualification gaps. UAR remains a dependency, not a reopened phase. Keep the UAR contract and ledger unchanged. |

Compare both responses against the same graph and authorized intent snapshots; vary only the intent. Read back the unchanged canonical planner requirement IDs/order/closure state independently, rather than accepting a generated summary of them. Fail if any transitive consumer relationship silently creates an obligation, if an unknown fact becomes qualified, or if either read-only query mutates the ledger. All historical records remain read-only. The paired comparison extends PA-S02/PA-S07 assessment evidence without changing the pending Origin Story or adding an unapproved gate. No test has been executed.
