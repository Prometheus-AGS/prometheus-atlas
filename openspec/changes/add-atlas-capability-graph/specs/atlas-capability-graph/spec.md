## ADDED Requirements

### Requirement: PA-R-DISCOVERY
Atlas SHALL discover scoped reusable component and capability candidates at an immutable catalog snapshot, returning exact stable IDs, revision, lifecycle/evidence class and evidence references with explicit unknowns. It SHALL NOT infer deployability from a document match or expose restricted metadata.

#### Scenario: PA-V-01 scoped discovery
- **GIVEN** a frozen catalog of committed source metadata, planned and unknown candidates, and two independently scoped synthetic principals
- **WHEN** an authorized planner invokes actual MCP find_capabilities and the independent observer reads the applicable SurrealDB graph records
- **THEN** the exact candidate IDs, revisions and statuses match the independently frozen reference and no other-tenant or invented capability is returned
- **AND** an unauthorized or unknown lookup is explicitly denied or reports no candidate without upgrading proof or disclosing private IDs.

### Requirement: PA-R-COMPOSE
Atlas SHALL traverse native typed, version-specific directed dependency and compatibility relations with deterministic limits, cycle handling and explicit missing/conflicting/unsupported constraints. A candidate composition SHALL preserve hard placement/privacy/protocol/version constraints and return scoped evidence paths or gaps.

#### Scenario: PA-V-02 transitive constraints
- **GIVEN** the frozen clinical design and E4 observed receipt examples, including incompatible token/ack tuple, multi-hop required relations, conflicting versions and a reachable cycle
- **WHEN** a real MCP caller resolves required capabilities and REST reads the identical snapshot
- **THEN** the graph report matches the independently frozen path and status expectations, distinguishes same-host dedicated data service from disallowed shared cloud design, and does not qualify the observed FRF tuple merely because its constituents worked
- **AND** wrong version, missing evidence, cycle or depth/node/edge bound produces typed BLOCKED, UNKNOWN or LIMIT_EXCEEDED without silently reporting a complete plan.

### Requirement: PA-R-QUALIFICATION
Atlas SHALL distinguish candidate, released, deployed, independently observed and scope-qualified evidence. A claim SHALL bind its exact component/version, contract, environment and receipt identity; changed or stale evidence SHALL NOT automatically qualify another version.

#### Scenario: PA-V-03 distinguish two versions
- **GIVEN** independently frozen version A matching a narrow positive receipt, version B planned and a stale receipt variant
- **WHEN** a scoped caller queries current and historical qualified candidates through actual REST/MCP
- **THEN** only version A is labeled qualified for the precise observed scope and historical snapshot remains readable
- **AND** stale, failed or mismatched receipt or unknown status cannot approve version B.

### Requirement: PA-R-MANAGE
Atlas SHALL support scoped catalogue authoring through typed REST changes with exact source provenance, validated entity and relationship revisions, atomic expected snapshot head and replay-safe idempotency. It SHALL NOT execute repository content or expose generic SQL, unmanaged file access or unsafe delete.

#### Scenario: PA-V-04 manage revisions
- **GIVEN** authorized catalog author, unauthorized reader and a frozen initial snapshot with an independently known source-manifest digest
- **WHEN** the author submits one valid metadata/create relation batch and repeats it verbatim while an independent scoped observer queries actual persisted SurrealDB records
- **THEN** exactly one new snapshot is committed with expected IDs and typed endpoints and replay leaves the same head and receipt
- **AND** stale revision, different payload under the same request ID, dangling relation, invalid path/source digest, reader or different-tenant mutation is rejected without unintended database effects.

### Requirement: PA-R-PARITY
Atlas SHALL expose the same authorized factual graph through REST and standard private streamable HTTP MCP and persist actual revision/audit state across service and database restart. Authentication SHALL be checked per request and per traversal/resource, never derived solely from a client MCP session ID or request-provided tenant.

#### Scenario: PA-V-05 protocol parity and restart
- **GIVEN** a real Atlas and exact SurrealDB 4.1.5 process with frozen graph, known snapshot and two synthetic scoped identities
- **WHEN** a real HTTP and MCP client query identical snapshot and after stopping/restarting both owned processes repeat the query using the same data root
- **THEN** canonicalized factual response, proof references, independent scoped query of persisted snapshot and audit receipt match the independently frozen reference
- **AND** invalid credential, other-tenant resource, unavailable database or mismatched snapshot is rejected or explicitly blocked, not reported as an empty successful result.

### Requirement: PA-R-EVIDENCE
Atlas SHALL accept evidence registration only from a scoped authorized verifier with exact version/tuple/environment/fixture/receipt digest and distinguish documented, synthetic, observed and production-qualified evidence. Historical evidence SHALL remain intact and affected dependencies alone SHALL become stale after a relevant change. Atlas SHALL NOT own Verify or KBD final closure authority.

#### Scenario: PA-V-06 register and invalidate exact proof
- **GIVEN** an independent fixture ledger containing a valid scope-limited proof and changed version, failed outcome and mismatched digest controls
- **WHEN** the verifier registers a matching receipt then the catalog author supersedes the dependent version
- **THEN** persisted independent receipt readback and graph eligibility match reference: historical proof retained and affected version tuple needs fresh proof, unrelated evidence unchanged
- **AND** wrong role, forged or mismatched receipt, different tuple/environment and failed evidence cannot produce a new qualification or unauthorized revision.

### Requirement: PA-R-FAIL-CLOSED
Atlas SHALL treat an approved intent as the only source of work authority; graph discovery and reverse dependents MAY inform impact but SHALL NOT create additional KBD obligations, mutate its ledger, or execute/provision anything. Contradictory, unfamiliar and unsupported inputs SHALL produce actionable explicit gaps.

#### Scenario: PA-V-07 scope noninheritance and blocked request
- **GIVEN** one frozen graph with The Boss depending on UAR, a Boss-specific fallback requirement, and separate immutable approved intent fixtures for UAR lifecycle versus Boss release
- **WHEN** the actual resolver is invoked with each intent and a conflicting unsupported third request
- **THEN** UAR scope reports downstream impact without Boss tasks, Boss-scoped query includes fallback only where explicitly required, and contradiction results in typed blocked/unknown with verified traceable reason
- **AND** independent readback proves canonical KBD requirement IDs/order/closure and graph head remain unchanged, no external execution or provisioning occurs, and unqualified graph suggestions cannot masquerade as adopted obligations.
