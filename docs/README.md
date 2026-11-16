# AEGIS documentation

AEGIS (AI Exploit, Governance & Intelligence Shield) maps an organisation's AI systems to MITRE ATLAS attack techniques, tracks defences as controls, and delivers tailored AI threat intelligence. These documents are written for a reader who knows security but is not a software developer.

> **Status, November 2026: phase 0 of 9.** Most of what is described here is designed, not built. Each document says which parts exist.

## Suggested reading order for a new reader

1. [handbook.md](handbook.md): what AEGIS is, who uses it, the modules and their status, glossary.
2. [architecture/overview.md](architecture/overview.md): the running parts and the security borders.
3. [methodology/rules-and-signoff.md](methodology/rules-and-signoff.md): how the core mapping works and how you approve it.
4. [architecture/data-flows.md](architecture/data-flows.md): step-by-step diagrams of the main flows.
5. [security/threat-model.md](security/threat-model.md): how AEGIS itself could be attacked and what the design does about it.
6. [phases/phase-0.md](phases/phase-0.md): where the build stands.
7. [compliance/README.md](compliance/README.md) and [compliance/mitre-atlas-usage.md](compliance/mitre-atlas-usage.md): frameworks and ATLAS terms.
8. The [decision records](adr/README.md) when you want the reasoning behind a choice.

## All documents

| Document | One line |
|---|---|
| [PLAN.md](PLAN.md) | The approved build plan: scope, modules, phases, agent team, security requirements |
| [handbook.md](handbook.md) | What AEGIS is, the modules with phase and status, the two editions, the four roles, glossary |
| **Architecture** | |
| [architecture/overview.md](architecture/overview.md) | System context, running parts, trust boundaries B1 to B8 |
| [architecture/workspace.md](architecture/workspace.md) | How the code is split into crates and which part may use which |
| [architecture/data-flows.md](architecture/data-flows.md) | Sequence diagrams: sign-in, asset and threat profile, rule sign-off, ATLAS upgrade, MCP assessment |
| [architecture/data-model.md](architecture/data-model.md) | Planned tables by module, per tenant or global |
| [architecture/phase-0-handoff.md](architecture/phase-0-handoff.md) | Detailed instructions to the phase 0 builders (technical) |
| **Decisions** | |
| [adr/README.md](adr/README.md) | Index of the 15 architecture decision records, with a short glossary |
| **Methodology** | |
| [methodology/rules-and-signoff.md](methodology/rules-and-signoff.md) | How mapping rules are written, checked, versioned and signed off; what "undetermined" means |
| **Security** | |
| [security/threat-model.md](security/threat-model.md) | First threat model of AEGIS itself: STRIDE per boundary and AI-specific threats |
| **Compliance** | |
| [compliance/README.md](compliance/README.md) | How AEGIS relates to each framework in scope, for customers and for itself |
| [compliance/mitre-atlas-usage.md](compliance/mitre-atlas-usage.md) | How AEGIS uses ATLAS, pinned release and fingerprint, attribution, terms to check |
| **Phases** | |
| [phases/phase-0.md](phases/phase-0.md) | Phase 0 goal, work packages, deviations, open items, gate result (pending) |

Outside `docs/`: [STATUS.md](../STATUS.md) (live progress tracker), [data/atlas/README.md](../data/atlas/README.md) (pinned ATLAS file), [web/README.md](../web/README.md) (web app commands).

## Planned, not yet written

From the plan, section 6: user and admin guides per role, API reference (generated from the code), MCP tool reference, operations (deployment, backup, upgrade, ATLAS update procedure), security gate reports per phase, OWASP ASVS checklist, incident response runbook, crosswalk methods and review sheets, and AEGIS's own GDPR and control-map documents.
