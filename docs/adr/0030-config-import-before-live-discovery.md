# ADR 0030: Bring read-only config import forward to directly after phase 2; keep live cloud discovery after the pilots

## Status

Accepted 2026-11-19 by the owner (proposed by the Architect, WP 2.1). Answers owner decision 20 (2026-11-18). Recommends a change to the plan's phase order; only the orchestrator edits `docs/PLAN.md` and `STATUS.md`, so this record is the recommendation, not the change. Related: [ADR 0002](0002-workspace-and-crate-boundaries.md) (`aegis-scan` is pure, `aegis-discover` is an outbound adapter), [ADR 0011](0011-untrusted-input.md), [ADR 0027](0027-fact-age-and-clearing-facts.md).

## Context

Owner decision 18 found the weak spot: facts are typed by hand, go stale and can be answered conveniently. The best cure is facts AEGIS reads itself. The plan puts all of that in phase 5: config scanners (WP 5.3: MCP client configs, Claude Code settings, agent framework manifests, secrets and permission checks), red-team importers (WP 5.4) and live discovery connectors (WP 5.4b: GitHub, AWS Bedrock, Azure AI, Google Vertex). Phases 3 (MCP server) and 4 (threat feed) come first.

The brief asks whether to move "read-only discovery and config import (MCP manifests, tool schemas, OAuth scopes, cloud AI platforms)" ahead of phases 6 and 7. In the current plan phase 5 already comes before 6 and 7, so the real question is whether it should also come before 3 and 4, and whether all of it should move together.

It should not all move together, because the two halves carry very different cost and risk:

| | Offline config import | Live discovery connectors |
|---|---|---|
| Input | A file the customer uploads or passes to the CLI: MCP client config (`.mcp.json`, Claude Desktop and Claude Code settings), an MCP server's `tools/list` output, an OAuth app's scope list, a cloud CLI's JSON listing | AEGIS calls GitHub, Bedrock, Azure AI or Vertex with the customer's credentials |
| Network | None | Outbound through `aegis-net`; vendor SDK exceptions to confirm (ADR 0002) |
| Secrets held by AEGIS | None (secrets found in a file are reported and never stored) | Encrypted long-lived cloud credentials per tenant |
| New code | Parsers in `aegis-scan` (pure), a mapping table, an upload route, a review queue | Everything on the left, plus four connectors, credential storage, scheduling (the phase 4 worker), permission-scope review |
| Fits the pilots (decision 21) | Yes: pilots already use the CLI, and "turn your MCP config into a threat profile" is the market research's channel 2 | No: pilots will not hand cloud credentials to a pre-release tool |

The vocabulary already has the facts these files can settle: `transport`, `authentication`, `credentials_in_configuration`, `tool_definitions_pinned` and `capabilities` on MCP servers, `capabilities` on tools, and the `uses` and `provides` links.

## Decision

In plain words: do the safe half first. Straight after phase 2, build import of configuration files the customer already has (MCP configs, tool lists, OAuth scope lists, cloud CLI listings), with no network calls and no stored credentials. Imported facts go to a review queue and are marked "import", so the profile shows which answers came from a real file. Leave live connectors that log into GitHub and cloud AI platforms where they are, after the MCP server and feed, and only once the pilots say which platforms matter.

Recommendation for the orchestrator (plan edits are the orchestrator's):
1. New **phase 2b "Config import"**, between phase 2 and phase 3, made of the offline parts of WP 5.2 and 5.3:
   - Architect: import model (what each file can set, review queue states `new`, `confirmed`, `ignored` as the plan's `discovered_assets`), limits.
   - Curator: mapping catalogue from MCP tool names and input schemas, and from OAuth scopes, to `capabilities` values, every row sourced and signed off like rules.
   - Backend: `aegis-scan` parsers (pure, fuzzed), `aegis-cli import <file>` (offline profile, the free CLI for pilots), `POST /imports` with the review queue; confirmed values are written with `source: import` and `source_ref` naming the file and its SHA-256.
   - Frontend: upload, review queue, provenance badges.
   - Gate: fuzz every parser, hostile files, no secret values stored or logged.
2. Phase 5 keeps red-team importers (garak, PyRIT, promptfoo) and the live connectors (WP 5.4b), and its Architect revisits the connector list with pilot feedback (decision 21).
3. Phases 6 and 7 stay after phase 5, as now.

Reasons, in order: it attacks the weakness the owner named (decision 18) with the least new risk; it needs no credentials, no outbound calls and no worker; it strengthens the free CLI that the pilots and the open-source channel depend on; and the review queue it builds is the same one live discovery will use later, so nothing is thrown away.

## Consequences

Good:
- Imported facts carry real provenance, which the clearing-facts list (ADR 0027) shows next to each answer.
- The MCP server (phase 3) can expose an import tool on top of a tested importer instead of a new one.
- No credentials or SSRF surface added before the hosted launch.

Bad:
- Phases 3 and 4 move back by the length of phase 2b.
- Files go stale too: an import is a snapshot. Re-import is cheap, and the fact age rule (ADR 0027) applies to imported facts like any other.
- Customers who live in one cloud still enter those assets by hand until phase 5.

## Alternatives considered

- **Move all of phase 5 (including live connectors) before phase 3**: biggest effect on stale facts, but brings credential storage, vendor SDKs and the worker forward before any pilot asked for a specific cloud.
- **Keep the plan as is**: phase 5 already precedes 6 and 7, so decision 20 would change nothing, and hand-entered facts remain the only input through two more phases.
- **Import inside phase 2**: smallest delay, but phase 2 is already the largest phase and its gate would grow by a set of parsers to fuzz.
