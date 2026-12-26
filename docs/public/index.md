---
title: Welcome to Atlas
slug: /
description: What Atlas does, why it exists, and where to start.
---

# Find the right building blocks before building

When you ask an agent to create an application, the difficult question is often not whether the agent can generate code. It is whether it knows which working services, libraries, skills and standards already exist, how they fit together, and which combinations have actually been proven to work.

Prometheus Atlas addresses that missing context. It is a capability registry backed by a versioned knowledge graph. A planner can discover a component, follow its prerequisites, check exact version requirements, identify missing evidence and return a traceable recommendation. The human-approved goal remains authoritative.

Atlas is useful for an engineering organization that has accumulated reusable technologies across many projects. It can help reduce redundant invention and make dependencies visible, without promising that every discovered component is interchangeable or qualified.

## What you can do

- Ask which components provide a required capability.
- Resolve directed dependency paths at a fixed catalog snapshot.
- Distinguish a documented candidate from a planned, built or released revision with relevant evidence.
- Find incompatible version or deployment constraints before implementation.
- Preserve provenance and reviewable planning recommendations.

## Start here

- [Theory: from retrieval to composition](theory.md)
- [Architecture and boundaries](architecture.md)
- [Model and metadata](catalog-model.md)
- [How planning consumes Atlas](planning.md)
- [Local foundation walkthrough](quickstart.md)
- [REST and MCP reference](api.md)
- [Evidence and limitations](verification.md)

:::info Foundation candidate
The service was built and independently behavior-checked locally using synthetic records. It is not yet production-deployed, fully populated, or formally KBD-closed.
:::
