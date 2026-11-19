# Review sheet: crosswalk eu-ai-act 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `eu-ai-act` version `1.0.0` |
| Title | ATLAS mitigations to the EU AI Act |
| Fingerprint | `b047f2b0a68ae35fd09aa0deea88a9ce080235e7c8a88206453a8b7b4c98c106` |
| Framework | Regulation (EU) 2024/1689 (Artificial Intelligence Act), 2024/1689 as amended by 2026/1744 |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** Regulation (EU) 2024/1689, OJ L, 12.7.2024, as amended by Regulation (EU) 2026/1744 (Digital Omnibus on AI, OJ 24.7.2026, in force 27.7.2026). The OJ text of 2024/1689 was read from the Publications Office (cellar); the amending regulation could not be downloaded (EUR-Lex blocks automated access), so the list of amended provisions comes from artificialintelligenceact.eu. None of the paragraphs used here is amended; Article 10(5) was deleted and 10(1) replaced, so neither is used. Locators use OJ page numbers of 2024/1689.

**Licence found.** EU legal text; reuse authorised under Commission Decision 2011/833/EU with the source acknowledged. Only the Official Journal text is authentic.

**Summary.** Mitigation rows against the paragraphs that ask for security-relevant measures: data governance (Art. 10), logging (Arts. 12, 19, 26(6)), human oversight (Art. 14), cybersecurity (Art. 15(5)), deployer monitoring (Art. 26(5)), GPAI systemic-risk duties (Art. 55) and post-market monitoring (Art. 72). Only these paragraphs are listed as items; the rest of the Act is out of scope for an ATLAS crosswalk.

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 12 |
| Items with at least one row | 12 |
| Unmapped items | 0 |
| Rows | 17 |
| Rows, confidence `high` | 0 |
| Rows, confidence `medium` | 12 |
| Rows, confidence `low` | 5 |
| Rows, source `published` | 0 |
| Rows, source `curator` | 17 |
| Rows, relation `supports` | 17 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

### Article 10 Data governance

#### `Art10(2)(b)` Govern how data is collected and where it comes from

- **`AML.M0025` Maintain AI Dataset Provenance**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 10(2)(b), OJ L 12.7.2024 p. 57). Article 10(2)(b) requires governance of data collection and the origin of data; ATLAS dataset provenance records source and changes.

#### `Art10(2)(c)` Govern data preparation such as cleaning and labelling

- **`AML.M0007` Sanitize Training Data**: supports, low, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 10(2)(c), OJ L 12.7.2024 p. 57). Article 10(2)(c) covers data preparation such as cleaning; sanitising poisoned data is one security-related cleaning step.

### Article 12 Record-keeping

#### `Art12(1)` System can log events automatically over its life

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 12(1), OJ L 12.7.2024 p. 59). Article 12(1) requires automatic recording of events over the system's lifetime; ATLAS AI Telemetry Logging and Monitoring captures those logs.

### Article 14 Human oversight

#### `Art14(4)(d)` Overseer can ignore, override or reverse output

- **`AML.M0029` Human In-the-Loop for AI Agent Actions**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 14(4)(d), OJ L 12.7.2024 p. 61). Article 14(4)(d) lets the overseeing person disregard, override or reverse the system's output; requiring human approval of agent actions builds that in.

#### `Art14(4)(e)` Overseer can intervene or stop the system safely

- **`AML.M0029` Human In-the-Loop for AI Agent Actions**: supports, low, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 14(4)(e), OJ L 12.7.2024 p. 61). Article 14(4)(e) asks for a way to intervene or stop the system; human approval of agent actions is a partial form of intervention.

### Article 15 Cybersecurity

#### `Art15(5)` Resilience against attacks on AI-specific weaknesses

- **`AML.M0003` Predictive AI Model Hardening**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 15(5), third subparagraph, OJ L 12.7.2024 p. 61). Article 15(5) names adversarial examples and model evasion; ATLAS Predictive AI Model Hardening trains models to withstand them.
- **`AML.M0007` Sanitize Training Data**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 15(5), third subparagraph, OJ L 12.7.2024 p. 61). Article 15(5) requires measures against attacks that manipulate the training data set (data poisoning); ATLAS Sanitize Training Data detects and removes poisoned data.
- **`AML.M0014` Verify AI Artifacts**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 15(5), third subparagraph, OJ L 12.7.2024 p. 61). Article 15(5) names model poisoning through pre-trained components; verifying the integrity and source of AI artifacts before loading counters that.
- **`AML.M0015` Predictive AI Adversarial Input Detection**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 15(5), third subparagraph, OJ L 12.7.2024 p. 61). Article 15(5) asks to detect and respond to adversarial examples; ATLAS Predictive AI Adversarial Input Detection detects and blocks them.
- **`AML.M0040` Adaptive AI Response Degradation**: supports, low, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 15(5), third subparagraph, OJ L 12.7.2024 p. 61). Article 15(5) names confidentiality attacks; degrading responses when extraction or privacy attacks are detected is one response, not a full measure.

### Article 19 Logs

#### `Art19(1)` Provider keeps the automatic logs

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 19(1), OJ L 12.7.2024 p. 64). Article 19(1) requires providers to keep the automatically generated logs; ATLAS telemetry logging includes preserving AI logs.

### Article 26 Deployer duties

#### `Art26(5)` Deployer monitors operation and reports risks

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 26(5), OJ L 12.7.2024 p. 68). Article 26(5) requires deployers to monitor the operation of the system; AI telemetry logging and monitoring is the technical means.

#### `Art26(6)` Deployer keeps the automatic logs

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 26(6), OJ L 12.7.2024 p. 68). Article 26(6) requires deployers to keep the system's logs for at least six months; ATLAS telemetry logging preserves those logs.

### Article 55 GPAI systemic risk

#### `Art55(1)(a)` Evaluate and adversarially test systemic-risk GPAI models

- **`AML.M0035` AI Red Team**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 55(1)(a), OJ L 12.7.2024 p. 86). Article 55(1)(a) requires adversarial testing of general-purpose AI models with systemic risk; an AI red team performs that testing.

#### `Art55(1)(d)` Protect systemic-risk GPAI models and their infrastructure

- **`AML.M0005` Control Access to AI Models and Data at Rest**: supports, medium, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 55(1)(d), OJ L 12.7.2024 p. 86). Article 55(1)(d) requires cybersecurity protection of the model and its infrastructure; controlling access to models and data at rest is a core part.
- **`AML.M0012` Encrypt Sensitive Information**: supports, low, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 55(1)(d), OJ L 12.7.2024 p. 86). Encrypting model weights and sensitive data contributes to the model protection Article 55(1)(d) asks for.

### Article 72 Post-market monitoring

#### `Art72(1)` Provider runs post-market monitoring

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, low, curator (Regulation (EU) 2024/1689, OJ L, 12.7.2024 (printed OJ page numbers); Article 72(1), OJ L 12.7.2024 p. 101). Article 72(1) requires a post-market monitoring system; AI telemetry gives part of the data it analyses, but the article is wider than security.

## 4. Unmapped items

None. Every listed item has at least one row.

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.M0040` Adaptive AI Response Degradation | `Art15(5)` | Confidentiality attacks are named, but response degradation is only one partial answer. Low. |
| `AML.M0024` AI Telemetry Logging and Monitoring | `Art72(1)` | Post-market monitoring is far wider than security telemetry. Low. |
| `AML.M0029` Human In-the-Loop for AI Agent Actions | `Art14(4)(e)` | Approving agent actions is not a stop button. Low. |

**Other notes.** Article 4 (AI literacy) was replaced by the Omnibus and is not mapped, because the Curator could not read the new text.

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `eu-ai-act` `1.0.0` with fingerprint `b047f2b0a68ae35fd09aa0deea88a9ce080235e7c8a88206453a8b7b4c98c106`.
