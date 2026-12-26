# Prometheus Atlas constraints
Read AGENTS.md and active phase methodology. VLBV is the only verification method; compiler, lint and integration commands are B4 boundary candidates, never run per task.
```yaml
constraints:
  - id: source-read-only
    severity: blocking
    description: Existing repositories and live services are reference-only; no writes from Atlas indexing.
  - id: exact-db-version
    severity: blocking
    description: SurrealDB server and Rust SDK must be pinned to 4.1.5; independently verify server version.
  - id: evidence-bound-capabilities
    severity: blocking
    description: Never infer qualification or deployment from docs, individual components, or stale evidence.
  - id: scope-and-provenance
    severity: blocking
    description: All traversals and writes enforce visibility and evidence scope, bounded graph limits and version snapshots.
  - id: build-passes
    severity: blocking
    command: 'cargo check --workspace --locked'
  - id: integration-passes
    severity: blocking
    command: 'cargo test --workspace --locked'
  - id: lint-clean
    severity: warning
    command: 'cargo clippy --workspace --all-targets --locked -- -D warnings'
```
