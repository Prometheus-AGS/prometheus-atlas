Feature: Scoped planning with immutable Atlas evidence
  Scenario: PA-V-01 Discovery with tenant isolation
    Given committed synthetic reference and two scoped principals
    When real REST and MCP discover capability demo-records
    Then the exact allowed revision is reported without false qualification
    And foreign IDs and unauthorized or expired requests are refused with no changes
  Scenario: PA-V-02 Multi-hop composition with hard constraints
    Given the clinical appliance and E4 exact-tuple fixtures
    When the planner resolves graph dependencies
    Then the exact primitive paths, evidence classes and blockers are returned
    And conflicting versions, cyclic dependencies and traversal limits cannot silently pass
  Scenario: PA-V-03 Revision and evidence distinction
    Given an exact independently authorized receipt for a prior revision
    When the author supersedes it with a planned revision
    Then prior evidence remains visible but the new revision is not qualified
  Scenario: PA-V-04 Atomic catalog authoring
    Given a known head and independent readback principal
    When the author creates the instructed component, capability and native relationship
    Then the transaction advances once and exact replay yields the same receipt
    And unauthorized, stale, modified, dangling and untrusted source inputs cause no effects
  Scenario: PA-V-05 REST/MCP parity and actual restart
    Given a persisted scoped catalog and an actual authorized MCP client
    When both surfaces read the same revision and owned services restart
    Then the normalized scoped facts and independent database receipts match
    And unavailable DB or invalid identity never produces a successful empty answer
  Scenario: PA-V-06 Independent qualification tuple
    Given exact matching trusted receipt for an exact component and contract
    When a verifier registers it and the author replaces the component revision
    Then the old evidence remains and the new tuple is not qualified
    And a wrong-role or forged receipt cannot mutate the graph
  Scenario: PA-V-07 Scope noninheritance
    Given a frozen graph with Boss downstream of UAR
    When separate UAR-only and Boss-only intents are resolved
    Then original approved requirement IDs and order stay unchanged
    And reverse impact is informational, contradictory input blocks, and the head does not change
