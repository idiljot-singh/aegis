# Review sheet: crosswalk owasp-agentic 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `owasp-agentic` version `1.0.0` |
| Title | ATLAS to OWASP Top 10 for Agentic Applications |
| Fingerprint | `3837ed72b6c6d17eb748954a42c60d97f35bc3b2d6b0883c6857d0adc3f9de50` |
| Framework | OWASP Top 10 for Agentic Applications, 2026 (December 2025) |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (Agentic Security Initiative, PDF from genai.owasp.org, 57 pages). Chosen over the older Agentic AI Threats and Mitigations (T1 to T17) because it is OWASP's current list-style agentic publication and its own entries cross-refer to those T numbers. Locators use the PDF's printed page numbers.

**Licence found.** CC BY-SA 4.0 (stated on page 1 of the PDF). Owner decision 5: only IDs, own short titles, no copied text.

**Summary.** All rows are the Curator's; the publication gives no ATLAS references. ASI07 is left unmapped. ASI03 and ASI10 have one low row each because ATLAS has no technique for privilege abuse through delegation or for agents drifting with no attacker.

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 10 |
| Items with at least one row | 9 |
| Unmapped items | 1 |
| Rows | 19 |
| Rows, confidence `high` | 0 |
| Rows, confidence `medium` | 17 |
| Rows, confidence `low` | 2 |
| Rows, source `published` | 0 |
| Rows, source `curator` | 19 |
| Rows, relation `equivalent` | 2 |
| Rows, relation `related` | 17 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

#### `ASI01` Attacker redirects an agent's goals

- **`AML.T0051` LLM Prompt Injection**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI01, Description, p. 9). OWASP names prompt-based manipulation as the main way an agent's goals are hijacked; ATLAS LLM Prompt Injection is that technique. ASI01 is wider (multi-step goals).
- **`AML.T0051.001` Indirect**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI01, Example Attack Scenarios 1, 2 and 4, p. 10). Each OWASP scenario hides instructions in an email, web page or document the agent reads, which is ATLAS Indirect prompt injection.

#### `ASI02` Agent's legitimate tools turned against it

- **`AML.T0053` AI Agent Tool Invocation**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI02, Description, p. 12). OWASP's tool misuse is an agent steered into applying its own legitimate tools harmfully; ATLAS AI Agent Tool Invocation is the attacker step that does this.
- **`AML.T0086` Exfiltration via AI Agent Tool Invocation**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI02, Example Attack Scenarios 4, p. 13). OWASP's example chains an internal CRM tool with an email tool to send customer data out, the ATLAS exfiltration via agent tool invocation path.
- **`AML.T0110.000` Definition and Instructions**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI02, Example Attack Scenarios 1, p. 13). OWASP places runtime poisoning of tool descriptors and schemas under ASI02; ATLAS covers poisoning a tool's model-visible definition.

#### `ASI03` Agent identity and delegated access abused

- **`AML.T0083` Credentials from AI Agent Configuration**: related, low, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI03, Description and Common Examples 2, pp. 15-16). OWASP includes cached keys and tokens held by an agent being reused to escalate; ATLAS covers taking credentials from agent configuration. Only part of ASI03.

#### `ASI04` Tampered third-party agents, tools or registries

- **`AML.T0010.005` AI Agent Tool**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI04, Description, p. 18). OWASP's agentic supply chain covers third-party tools and plug-ins that are malicious or tampered; ATLAS Supply Chain Compromise, AI Agent Tool, is that case.
- **`AML.T0109` AI Supply Chain Rug Pull**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI04, Description, p. 18). OWASP stresses tools and update channels loaded at run time; ATLAS Rug Pull is a trusted component turned malicious through a later update.
- **`AML.T0110` AI Agent Tool Poisoning**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI04, Example Attack Scenarios 2, p. 19). OWASP's MCP tool descriptor poisoning scenario is ATLAS AI Agent Tool Poisoning where the tool is compromised at its source.
- **`AML.T0115.002` AI Agent Tools**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI04, Common Examples 5, p. 19). A malicious registry or MCP server serving tampered tools matches ATLAS publishing poisoned AI agent tools for victims to install.

#### `ASI05` Agent ends up running attacker code

- **`AML.T0050` Command and Scripting Interpreter**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI05, Example Attack Scenarios 2, p. 22). OWASP's direct shell injection makes the agent run attacker commands through a shell, which is ATLAS Command and Scripting Interpreter.
- **`AML.T0105` Escape to Host**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI05, Description, p. 21). OWASP lists sandbox escape and host compromise as outcomes of unexpected code execution; ATLAS Escape to Host is that step.

#### `ASI06` Corrupted agent memory or stored context

- **`AML.T0070` RAG Poisoning**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI06, Description, p. 24). OWASP counts RAG stores as agent context that can be poisoned; ATLAS RAG Poisoning covers that store.
- **`AML.T0080` AI Agent Context Poisoning**: equivalent, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI06, Description, p. 24). Both describe an attacker corrupting an agent's stored or reused context so later reasoning and tool use follow the attacker.
- **`AML.T0080.000` Memory**: equivalent, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI06, Description and Common Examples 4, pp. 24-25). OWASP's long-term memory poisoning is the ATLAS Memory sub-technique of AI Agent Context Poisoning.
- **`AML.T0080.001` Thread**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI06, Common Examples 3, p. 25). OWASP's context-window manipulation, injecting content into an ongoing conversation that persists, matches the ATLAS Thread sub-technique.

#### `ASI08` One fault spreading across agents

- **`AML.T0143` LLM Prompt Propagation**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI08, Description, p. 30). OWASP's cascading failure is a fault spreading across agents and workflows; ATLAS LLM Prompt Propagation moves malicious instructions on to more agents.

#### `ASI09` People misled by an agent they trust

- **`AML.T0067` LLM Trusted Output Components Manipulation**: related, medium, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI09, Description and Common Examples 4, pp. 33-34). OWASP's fake explainability and authority cues match ATLAS manipulating output components so the LLM's answer looks trustworthy.

#### `ASI10` Agent acting outside its intended role

- **`AML.T0103` Deploy AI Agent**: related, low, curator (OWASP Top 10 for Agentic Applications 2026, version 2026, December 2025 (PDF, printed page numbers); ASI10, Example Attack Scenarios 2 and 3, p. 37). OWASP's scenarios include a fake agent injected into a workflow and agents spawning replicas; ATLAS Deploy AI Agent covers attacker-launched agents. ASI10 also covers drift with no attacker.

## 4. Unmapped items

| Item | Title | Reason |
|---|---|---|
| `ASI07` | Unprotected messages between agents | ATLAS 2026.10 has no technique for intercepting, replaying or spoofing messages between a victim's agents; Autonomous AI Agent Communication describes attacker agents, so any row would be a guess. |

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.T0083` Credentials from AI Agent Configuration | `ASI03` | ASI03 is about delegated privilege; credentials taken from agent configuration is only one part. Low. |
| `AML.T0103` Deploy AI Agent | `ASI10` | Rogue agents include drift with no attacker; Deploy AI Agent only fits the injected-agent scenarios. Low. |
| `AML.T0143` LLM Prompt Propagation | `ASI08` | Cascading failures describe spread of any fault; prompt propagation is the adversarial case only. |

**Other notes.** The PDF refers to the 2025 LLM Top 10 numbering (for example LLM06:2025 Excessive Agency); this crosswalk does not depend on it.

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `owasp-agentic` `1.0.0` with fingerprint `3837ed72b6c6d17eb748954a42c60d97f35bc3b2d6b0883c6857d0adc3f9de50`.
