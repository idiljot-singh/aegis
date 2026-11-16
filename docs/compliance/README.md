# Compliance index

This page explains how AEGIS relates to each framework in scope, in two parts:

- **Part A: what AEGIS helps its customers do.** AEGIS maps ATLAS techniques to other frameworks (*crosswalks*) so a customer can see their AI threat picture in the terms their auditors or regulators use.
- **Part B: what AEGIS as a product must itself satisfy.** AEGIS is software that processes customer and personal data, and it has an optional AI assistant, so some frameworks apply to AEGIS directly.

> **Status: structure only.** No crosswalk or compliance mapping has been written. The crosswalks are produced by the Curator in WP 2.2, every row with a source and a confidence, and they ship only after the product owner signs them off (WP 2.2b). Statements about AEGIS's own position are written and checked in WP 8.5 and need legal review before real customer data is processed. Nothing on this page is a claim that AEGIS complies with, or helps a customer comply with, any framework.

A crosswalk shows that an ATLAS technique and a framework entry concern the same risk. It does not certify compliance. AEGIS will say so in the product.

## Frameworks in scope

| Framework | Kind | Part A: crosswalk planned | Part B: applies to AEGIS itself |
|---|---|---|---|
| MITRE ATLAS | Knowledge base of attacks on AI systems | Core data, not a crosswalk | Terms of use and attribution, see [mitre-atlas-usage.md](mitre-atlas-usage.md) |
| OWASP Top 10 for LLM Applications | Community list of the most important risks in LLM applications | Yes (WP 2.2) | Yes, for the assistant and tag suggestions |
| OWASP Agentic AI threats | Community guidance on threats to AI agents | Yes (WP 2.2) | Partly: AEGIS's MCP server is used by agents |
| NIST AI RMF | US voluntary framework for managing AI risk | Yes (WP 2.2) | Optional reference for AEGIS's own AI feature |
| NIST AI 600-1 | NIST's generative AI profile of the AI RMF | Yes (WP 2.2) | Optional reference, as above |
| ISO/IEC 42001 | International standard for an AI management system | Yes (WP 2.2) | Only if the AEGIS business seeks certification. Not decided |
| EU AI Act | EU regulation on AI systems | Yes (WP 2.2) | Needs legal assessment |
| GDPR | EU data protection regulation | No crosswalk planned | Yes |
| MITRE ATT&CK | MITRE's knowledge base of attacks on conventional IT | Yes (WP 2.2) | No |

The exact version or edition of each framework to map against is chosen and recorded by the Curator in WP 2.2. Several of these documents have been revised more than once, so the version matters.

## Part A: what AEGIS helps customers do

For each framework, the intent is the same: for every technique in a customer's threat profile, show which entries in that framework concern the same risk, with the source and a confidence level for each link. This lets a customer use AEGIS findings and controls as input to their own work under that framework.

| Framework | What AEGIS intends to provide | Status |
|---|---|---|
| OWASP Top 10 for LLM Applications | Each ATLAS technique linked to the related risk categories, shown on the threat profile and the framework view | Not written |
| OWASP Agentic AI threats | Same, for agent-specific threats. Most relevant to assets of type `agent` and `mcp_server` | Not written |
| NIST AI RMF | Links from techniques and mitigations to the framework's functions and categories, so controls can be shown against it | Not written |
| NIST AI 600-1 | Links from techniques to the generative AI risks the profile describes | Not written |
| ISO/IEC 42001 | Links from mitigations (controls) to the standard's controls, as input to an AI management system | Not written. Access to the standard's text may need a purchased copy; to be checked |
| EU AI Act | Links from techniques and controls to relevant obligations | Not written. Must be reviewed by someone qualified in EU law before shipping |
| MITRE ATT&CK | Links from ATLAS techniques to ATT&CK techniques. ATLAS data already carries some ATT&CK references, which the loader reads | Not written |

Planned screens: framework views (WP 2.4). Planned table: `crosswalk_entries`, global product content ([data model](../architecture/data-model.md)).

## Part B: what AEGIS must itself satisfy

| Framework | Why it applies | What AEGIS intends | Status |
|---|---|---|---|
| GDPR | AEGIS stores personal data: users' names and emails from sign-in, and IP addresses and browser details in the audit log ([ADR 0013](../adr/0013-errors-logging-audit.md)). In the hosted edition it also holds customer data | Data processing agreement, privacy policy, retention periods, data export and deletion on offboarding, list of sub-processors. Drafts in WP 8.5; retention set in WP 8.1; export and deletion in WP 8.3. Whether AEGIS acts as processor or controller for each kind of data is a legal question to settle then | Not written. Needs legal review |
| OWASP Top 10 for LLM Applications | The assistant and tag suggestions send text to an LLM and show its output | Self-assessment of the assistant against the list. Design already addresses prompt injection, output handling and data leakage ([ADR 0011](../adr/0011-untrusted-input.md), [0012](../adr/0012-llm-provider-abstraction.md), [threat model](../security/threat-model.md)) | Not written. Phase 6 |
| OWASP Agentic AI threats | AI agents call AEGIS through its MCP server | Self-assessment of the MCP server (tokens, scopes, static tool descriptions, output limits) | Not written. Phase 3 |
| EU AI Act | AEGIS has an optional AI assistant that runs on the customer's own model, and is sold to organisations that may be in the EU | Legal assessment of whether and how the Act applies to AEGIS. No conclusion is drawn here | Not started. Needs legal review |
| NIST AI RMF, NIST AI 600-1 | Voluntary | May be used as a structure for describing AEGIS's own AI risk management | Not decided |
| ISO/IEC 42001 | Voluntary certification | Depends on business decisions not yet made | Not decided |
| MITRE ATLAS terms of use | AEGIS redistributes and displays ATLAS content | Attribution, no implied endorsement, terms checked before release | See [mitre-atlas-usage.md](mitre-atlas-usage.md) |
| SOC 2-style control map | Customers may ask for evidence of AEGIS's own security controls | Control map listed in the plan for `docs/compliance/` | Not written. Phase 8 |

## Documents in this folder

| Document | Content | Status |
|---|---|---|
| [README.md](README.md) | This index | Written (phase 0) |
| [mitre-atlas-usage.md](mitre-atlas-usage.md) | How AEGIS uses ATLAS, pinned release, attribution | Written (phase 0) |
| Per-framework crosswalk method and sign-off records | How each crosswalk was built and approved | Phase 2 |
| GDPR, privacy and sub-processors | AEGIS's own data protection position | Phase 8 |
| SOC 2-style control map | AEGIS's own controls | Phase 8 |
