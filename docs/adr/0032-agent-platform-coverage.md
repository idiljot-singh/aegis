# ADR 0032: Agent platform coverage, file import for many platforms, live connectors for few

## Status

Accepted 2026-11-24 by the owner (proposed by the orchestrator, inline). Owner asked to add Microsoft Copilot Studio and more platforms "for maximum integration and compatibility". Builds on [ADR 0030](0030-config-import-before-live-discovery.md) and [ADR 0031](0031-import-review-queue.md).

## Context

WP 5.4b names four live connectors: GitHub, AWS Bedrock, Azure AI and Google Vertex. Copilot Studio is missing, though the demo shows it, and so are other platforms customers build agents on. Each live connector costs a lot: stored cloud credentials, a vendor SDK or API client, a permission-scope review and upkeep whenever the vendor changes its API. A file importer costs one pure parser, catalogue rows and a fuzz target, and it reuses the phase 2b review queue as it is.

## Decision

Two tiers, one review queue.

**Tier 1, file import (broad).** One parser per platform in `aegis-scan` for whatever file the platform already lets the customer export or list: an agent or solution export, or a CLI's JSON listing. No network, no credentials, same `source: import` provenance. Every platform below starts here.

**Tier 2, live read-only connector (narrow).** In `aegis-discover`, only for platforms that pilots ask for, and only after their tier 1 parser exists, so the mapping is already tested.

Each platform is one adapter module (a parser, plus a connector if it reaches tier 2) with its own catalogue rows for that platform's connectors, actions, tools and permission names. It adds no new fact types: everything maps to the existing vocabulary (`capabilities`, `authentication`, `credentials_in_configuration`, `internet_exposed`, `input_channels`, `autonomy`, `has_persistent_memory`, links `uses` and `provides`).

| Platform | Tier 1 | Tier 2 candidate | Notes |
|---|---|---|---|
| Microsoft Copilot Studio | yes | yes | Phase 5 Architect confirms the export format and the read-only API from Microsoft docs |
| Azure AI Foundry (agent service) | yes | yes (was "Azure AI") | |
| AWS Bedrock Agents | yes | yes | |
| Google Vertex AI agents | yes | yes | |
| GitHub repositories | n/a | yes | Finds MCP configs and framework manifests, then hands them to tier 1 parsers |
| OpenAI agents and assistants | yes | after pilots | |
| Salesforce Agentforce | yes | after pilots | |
| ServiceNow AI agents | yes | after pilots | |
| Code frameworks (LangGraph, CrewAI, AutoGen / Semantic Kernel, OpenAI Agents SDK) | yes, as manifests in WP 5.3 | via GitHub | |
| A2A agent cards | yes | n/a | Standard published agent description file |

Platform feature names, export formats and permission names are **not** taken from memory. The phase 5 Architect and Curator confirm each one from current vendor docs, with a source per catalogue row, as for the phase 2b catalogue. A platform whose export cannot be confirmed drops to "manual entry" and the plan says so.

## Consequences

Good:
- Many platforms covered at parser cost, with no credentials held.
- Live connectors only where a pilot will use them, which keeps the credential and SSRF surface small.
- Adding a platform later is one module plus catalogue rows, with no change to the engine, schema or review queue.

Bad:
- Vendor export formats change without notice, so each parser needs a sample-file regression test (WP 5.6 already requires this).
- A file import is a snapshot; fact age (ADR 0027) applies.
- More catalogue rows to source and sign.

## Alternatives considered

- **Live connectors for every platform**: widest automatic coverage, but it means credentials and an SDK per vendor before any pilot asks for them.
- **Keep the four connectors**: leaves Copilot Studio, which the demo shows, unsupported.
