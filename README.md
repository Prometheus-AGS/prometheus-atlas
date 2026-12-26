# Prometheus Atlas

An evidence-backed capability and composition registry for agentic application planning. Rust REST and MCP surfaces over a SurrealDB **4.1.5** knowledge graph, built using Prometheus KBD, Throughline and VLBV/BDD.

**Status:** new project; assessment and specifications in progress. No runtime, release or verified capability is claimed yet.

The goal is to turn an intended outcome into a version-pinned, evidence-linked architecture of reusable libraries, tools, services, skills and deployment components. Atlas distinguishes known, proposed and qualified capabilities; it does not infer availability or compatibility from documentation alone.

- [Origin Story](docs/origin/ORIGIN-STORY.md)
- [Project rules](AGENTS.md)

The first intended consumer is KnowCraft; future consumers include Codex, Claude Code, UAR and other MCP clients. Atlas remains independently callable.
