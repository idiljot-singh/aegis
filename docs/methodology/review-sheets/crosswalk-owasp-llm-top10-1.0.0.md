# Review sheet: crosswalk owasp-llm-top10 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `owasp-llm-top10` version `1.0.0` |
| Title | ATLAS to OWASP Top 10 for LLM Applications |
| Fingerprint | `9aa976b7c3e5c928b4f167f21f96eeb19908a0b0577de2c340131d7d00e77caa` |
| Framework | OWASP Top 10 for LLM Applications, 2026 |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** OWASP Top 10 for LLM Applications 2026, published 3-4 August 2026 (genai.owasp.org resource page; GenAI-Security-Project/GenAI-LLM-Top10 repository, 2026/final). The handoff example names the 2025 edition; 2026 is current and its order differs (for example LLM03 is now Excessive Agency, LLM08 Hidden Context Exposure).

**Licence found.** CC BY-SA 4.0. Owner decision 5: only item IDs are used, titles are AEGIS's own wording, no OWASP text is copied, so no share-alike obligation is expected. Attribution to the OWASP GenAI Security Project is still advisable where the IDs are shown.

**Summary.** Most rows are the Curator's reading of each entry's description, examples and scenarios. Two rows are `published`: OWASP's own text names AML.T0010 in LLM04 and AML.T0070 in LLM09. OWASP's Appendix A maps each entry to ATLAS tactics only, which this format cannot hold (only techniques and mitigations), so it is not used.

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 10 |
| Items with at least one row | 10 |
| Unmapped items | 0 |
| Rows | 31 |
| Rows, confidence `high` | 2 |
| Rows, confidence `medium` | 28 |
| Rows, confidence `low` | 1 |
| Rows, source `published` | 2 |
| Rows, source `curator` | 29 |
| Rows, relation `equivalent` | 4 |
| Rows, relation `related` | 27 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

#### `LLM01` Instructions smuggled into model input

- **`AML.T0051` LLM Prompt Injection**: equivalent, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM01:2026, Description). Both entries describe crafted input that overrides the instructions an LLM was given; same attack, OWASP names the risk and ATLAS the technique.
- **`AML.T0051.000` Direct**: equivalent, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM01:2026, Types of Prompt Injection, Direct Prompt Injection). OWASP's direct injection, typed by the user into the prompt, is the ATLAS Direct sub-technique.
- **`AML.T0051.001` Indirect**: equivalent, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM01:2026, Types of Prompt Injection, Indirect Prompt Injection). OWASP's indirect injection, hidden in content the model later reads, is the ATLAS Indirect sub-technique.
- **`AML.T0054` LLM Jailbreak**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM01:2026, Types of Prompt Injection, Direct Prompt Injection). OWASP treats jailbreaking as a subset of prompt injection aimed at the model's safety limits; ATLAS keeps LLM Jailbreak as its own technique.
- **`AML.T0068` LLM Prompt Obfuscation**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM01:2026, Description and Common Examples of Risk). OWASP lists encodings, invisible Unicode and other obfuscation used to hide injected instructions, which is ATLAS LLM Prompt Obfuscation.

#### `LLM02` Model or app leaks confidential data

- **`AML.T0024` Exfiltration via AI Inference API**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM02:2026, Description). Sensitive data returned in model responses and taken out through the inference API is the ATLAS exfiltration path for this OWASP risk.
- **`AML.T0137` Training Data Information from AI Models**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM02:2026, Common Examples of Risk, item 1). OWASP describes training data memorised by a model and pulled back out; ATLAS covers recovering training data information from models.
- **`AML.T0137.000` Infer Membership**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM02:2026, Description and Common Examples of Risk, item 5). OWASP names membership inference as a disclosure route; ATLAS Infer Membership is that attack.
- **`AML.T0137.003` Extract Memorized Data**: equivalent, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM02:2026, Common Examples of Risk, item 1). OWASP's training-data memorisation and extraction example is the same attack as ATLAS Extract Memorized Data.

#### `LLM03` Model given too much power to act

- **`AML.T0053` AI Agent Tool Invocation**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM03:2026, Description and Common Examples of Risk). Excessive agency is the weakness; ATLAS AI Agent Tool Invocation is how an attacker uses the over-broad tools it leaves open.
- **`AML.T0086` Exfiltration via AI Agent Tool Invocation**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM03:2026, Example Attack Scenarios). OWASP's mail-extension example has an over-permissioned tool forward data to an attacker, the ATLAS exfiltration via agent tool invocation path.
- **`AML.T0101` Data Destruction via AI Agent Tool Invocation**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM03:2026, Example Attack Scenarios). OWASP's scenarios include agents deleting mail and production data through over-permissioned tools, which is ATLAS data destruction via agent tools.

#### `LLM04` Compromised third-party models, data or code

- **`AML.T0010` Supply Chain Compromise**: related, high, published (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM04:2026, Description, second paragraph). OWASP's own text says MITRE ATLAS catalogues the matching adversary techniques for this risk under AML.T0010.
- **`AML.T0010.001` Software**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM04:2026, Example Attack Scenarios, Scenario #1). Compromised packages and serving frameworks in OWASP's first scenario are the ATLAS software supply chain case.
- **`AML.T0010.003` Model Repository**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM04:2026, Example Attack Scenarios, Scenario #2). A tampered model published to a hub and pulled by the victim is the ATLAS Model Repository supply chain case.
- **`AML.T0011.000` Unsafe AI Artifacts**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM04:2026, Common Examples of Risk, item 3; Scenario #6). OWASP warns that unsafe model formats such as pickle run code on load, which is what ATLAS Unsafe AI Artifacts describes.
- **`AML.T0060` Publish Hallucinated Entities**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM04:2026, Common Examples of Risk, item 1). OWASP covers attackers registering package names that coding assistants hallucinate; ATLAS Publish Hallucinated Entities is that step.

#### `LLM05` Tampered training data or model weights

- **`AML.T0018.000` Poison AI Model**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM05:2026, Description and Common Examples of Risk). OWASP includes backdoors planted directly in model weights; ATLAS Poison AI Model covers that change to the model.
- **`AML.T0020` Training Data Poisoning**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM05:2026, Description). Poisoning of pre-training, fine-tuning or embedding data is the core of this OWASP entry and of ATLAS Training Data Poisoning.
- **`AML.T0115.000` Datasets**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM05:2026, Common Examples of Risk). OWASP describes poisoned datasets published for others to train on, which is ATLAS Publish Poisoned AI Artifacts for datasets.

#### `LLM06` Runaway resource use and cost

- **`AML.T0005.001` Replicate Behavior from Model Outputs**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM06:2026, Common Examples of Risk, item 7). OWASP's model extraction and distillation theft trains a copy from the target's outputs, as in ATLAS Replicate Behavior from Model Outputs.
- **`AML.T0029` Denial of AI Service**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM06:2026, Common Examples of Risk, item 1). Input floods and output explosions that deny the service to real users are ATLAS Denial of AI Service.
- **`AML.T0034` Cost Harvesting**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM06:2026, Common Examples of Risk, item 2 (Denial of Wallet)). OWASP's denial-of-wallet example drives up the victim's AI bill, which is ATLAS Cost Harvesting.

#### `LLM07` False model output trusted by people or systems

- **`AML.T0062` Discover LLM Hallucinations**: related, low, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM07:2026, Description). OWASP's misinformation risk starts with hallucination; ATLAS Discover LLM Hallucinations is an attacker hunting those hallucinations. Thematic link only.

#### `LLM08` Leak of hidden prompts, tool lists and rules

- **`AML.T0069.002` System Prompt**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM08:2026, Description; Scenario #1). Extracting the hidden system prompt is the core of this OWASP entry and of ATLAS Discover LLM System Information, System Prompt.
- **`AML.T0084.001` Tool Definitions**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM08:2026, Common Examples of Risk, item 1; Scenario #2). OWASP lists exposure of tool and function schemas; ATLAS Discover AI Agent Configuration, Tool Definitions is that discovery.
- **`AML.T0085.003` System Instructions**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM08:2026, Common Examples of Risk, item 2). OWASP's leak of behaviour-control logic matches ATLAS collecting system instructions from an AI service.

#### `LLM09` Weak spots in retrieval and vector stores

- **`AML.T0066` Retrieval Content Crafting**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM09:2026, Common Examples of Risk, item 3). Writing content whose embedding lands near a target query so it is retrieved is what ATLAS Retrieval Content Crafting describes.
- **`AML.T0070` RAG Poisoning**: related, high, published (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM09:2026, Common Examples of Risk, item 3). OWASP's own text says MITRE ATLAS catalogues retrieval-time poisoning as AML.T0070 RAG Poisoning.
- **`AML.T0085.000` RAG Databases**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM09:2026, Common Examples of Risk, item 1). Cross-tenant leakage through a shared vector index is data taken from RAG databases, as in the ATLAS sub-technique.

#### `LLM10` Model output passed on without checks

- **`AML.T0077` LLM Response Rendering**: related, medium, curator (OWASP Top 10 for LLM Applications 2026 (published 2026-08-04); LLM10:2026, Common Examples of Risk, item 7). A chat client auto-rendering Markdown images from model output to leak data is ATLAS LLM Response Rendering.

## 4. Unmapped items

None. Every listed item has at least one row.

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.T0062` Discover LLM Hallucinations | `LLM07` | Misinformation is mostly non-adversarial; the ATLAS technique is an attacker hunting hallucinations. Kept as low. |
| `AML.T0060` Publish Hallucinated Entities | `LLM04` | OWASP files hallucinated package names under supply chain (LLM04), not misinformation (LLM07); the row follows OWASP's choice. |
| `AML.T0005.001` Replicate Behavior from Model Outputs | `LLM06` | Model extraction sits under Unbounded Consumption in OWASP 2026; it could equally be read under LLM02. |

**Other notes.** LLM10 has a single row; output passed to a shell or SQL (AML.T0050) was left out as too generic.

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `owasp-llm-top10` `1.0.0` with fingerprint `9aa976b7c3e5c928b4f167f21f96eeb19908a0b0577de2c340131d7d00e77caa`.
