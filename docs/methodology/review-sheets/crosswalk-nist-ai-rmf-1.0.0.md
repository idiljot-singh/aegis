# Review sheet: crosswalk nist-ai-rmf 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `nist-ai-rmf` version `1.0.0` |
| Title | ATLAS mitigations to NIST AI RMF 1.0 subcategories |
| Fingerprint | `5ade962a33e8a4a2235e80182dfd81d9b048f47eb3542681a9528336d2220b50` |
| Framework | NIST AI Risk Management Framework (NIST AI 100-1), 1.0 (January 2023) |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** NIST AI 100-1, AI RMF 1.0, January 2023. NIST's AI RMF page (checked 2026-11-19) says AI RMF 1.0 is being revised under the White House AI Action Plan, but no revised version or draft is published. Locators use printed page numbers of the PDF.

**Licence found.** US Government work by NIST, not subject to copyright in the United States (17 U.S.C. 105). Item titles are AEGIS's own short wording anyway.

**Summary.** Mitigation rows only, as Part X asks. All 72 subcategories are listed; 16 have at least one row and 56 are unmapped because they are governance, context or measurement outcomes no ATLAS security mitigation meets. Item IDs use NIST's own short form from AI 600-1 (GV-1.6, MP-4.1, MS-2.7, MG-3.2), because the item ID pattern has no space and cannot hold "GOVERN 1.6".

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 72 |
| Items with at least one row | 16 |
| Unmapped items | 56 |
| Rows | 21 |
| Rows, confidence `high` | 0 |
| Rows, confidence `medium` | 17 |
| Rows, confidence `low` | 4 |
| Rows, source `published` | 0 |
| Rows, source `curator` | 21 |
| Rows, relation `supports` | 21 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

### GOVERN

#### `GV-1.6` Inventory of AI systems kept

- **`AML.M0023` Maintain an AI Bill of Materials**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 1, GOVERN 1.6, p. 23). An AI bill of materials lists the models, data and components in each AI system, which gives the inventory GOVERN 1.6 asks for.

#### `GV-2.2` Staff and partners trained in AI risk management

- **`AML.M0018` User Training**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 1, GOVERN 2.2, p. 23). ATLAS User Training educates developers and users on AI supply chain risks and deepfakes, part of the AI risk training GOVERN 2.2 calls for.

#### `GV-3.2` Roles defined for human-AI configurations and oversight

- **`AML.M0029` Human In-the-Loop for AI Agent Actions**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 1, GOVERN 3.2, p. 23). Requiring a person to approve agent actions defines a human-AI configuration and oversight role, as GOVERN 3.2 asks.

#### `GV-4.3` Practices for AI testing, incident finding and information sharing

- **`AML.M0035` AI Red Team**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 1, GOVERN 4.3, p. 24). A standing AI red team is an organisational practice for testing AI systems, the testing part of GOVERN 4.3.
- **`AML.M0042` Threat Intelligence Program**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 1, GOVERN 4.3, p. 24). A threat intelligence program collects and shares information on AI threats, the information-sharing part of GOVERN 4.3.

### MAP

#### `MP-3.5` Human oversight processes defined

- **`AML.M0029` Human In-the-Loop for AI Agent Actions**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 2, MAP 3.5, p. 27). Human approval of agent actions is a concrete human oversight process of the kind MAP 3.5 asks to be defined and documented.

#### `MP-4.1` Legal and technical risks of components, incl. third-party, mapped

- **`AML.M0023` Maintain an AI Bill of Materials**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 2, MAP 4.1, p. 27). The AI bill of materials records third-party models, data and software, the starting point for mapping component risks in MAP 4.1.
- **`AML.M0025` Maintain AI Dataset Provenance**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 2, MAP 4.1, p. 27). Dataset provenance records the source and changes of training data, supporting the mapping of third-party data risks in MAP 4.1.

#### `MP-4.2` Internal risk controls for components identified

- **`AML.M0014` Verify AI Artifacts**: supports, low, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 2, MAP 4.2, p. 27). Verifying AI artifacts before loading is one internal control for third-party components; MAP 4.2 asks that such controls be identified, not built.

### MEASURE

#### `MS-2.4` System behaviour monitored in production

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 2.4, p. 29). AI telemetry logging and monitoring watches the AI system and its components in production, which MEASURE 2.4 requires.
- **`AML.M0038` AI Agent Scope Drift Detection**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 2.4, p. 29). Scope drift detection continuously checks that an agent's actions stay within its objective, a form of production behaviour monitoring under MEASURE 2.4.

#### `MS-2.7` Security and resilience evaluated

- **`AML.M0008` Validate AI Model**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 2.7, p. 30). Validating models against requirements, including for backdoors and adversarial robustness, contributes to the security evaluation in MEASURE 2.7.
- **`AML.M0016` Vulnerability Scanning**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 2.7, p. 30). Vulnerability scanning of AI software and model files is part of evaluating system security under MEASURE 2.7.
- **`AML.M0035` AI Red Team**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 2.7, p. 30). AI red teaming evaluates the security and resilience of AI systems against realistic attacks, as MEASURE 2.7 requires.

#### `MS-2.10` Privacy risk examined

- **`AML.M0041` Privacy-Preserving AI Training and Inference**: supports, low, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 2.10, p. 30). Privacy-preserving training and inference reduce privacy risk; MEASURE 2.10 asks for privacy risk to be examined, so the link is partial.

#### `MS-3.1` Emerging AI risks identified and tracked

- **`AML.M0042` Threat Intelligence Program**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 3, MEASURE 3.1, p. 30). A threat intelligence program tracks new and emerging threats to AI systems, supporting the identification of emergent risks in MEASURE 3.1.

### MANAGE

#### `MG-2.4` Ability to disengage or deactivate a system

- **`AML.M0040` Adaptive AI Response Degradation**: supports, low, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 4, MANAGE 2.4, p. 32). Adaptive response degradation lowers output utility when misuse is detected; MANAGE 2.4 is about disengaging systems, so this is a partial, thematic link.

#### `MG-3.1` Third-party AI risks monitored and controlled

- **`AML.M0014` Verify AI Artifacts**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 4, MANAGE 3.1, p. 32). Verifying the integrity and source of third-party models and data before use applies a risk control to third-party resources, as MANAGE 3.1 asks.

#### `MG-3.2` Pre-trained models monitored

- **`AML.M0008` Validate AI Model**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 4, MANAGE 3.2, p. 32). Validating acquired models before deployment and after updates is monitoring of pre-trained models, which MANAGE 3.2 requires.

#### `MG-4.1` Post-deployment monitoring plans in place

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 4, MANAGE 4.1, p. 33). Telemetry logging and monitoring across the AI lifecycle is the technical basis of the post-deployment monitoring plan in MANAGE 4.1.

#### `MG-4.3` Incidents and errors communicated and handled

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, low, curator (NIST AI 100-1, Artificial Intelligence Risk Management Framework (AI RMF 1.0), January 2023 (printed page numbers); AI RMF 1.0, Section 5, Table 4, MANAGE 4.3, p. 33). Preserved AI logs support tracking and investigating incidents; MANAGE 4.3 is mainly about communicating and handling them.

## 4. Unmapped items

| Item | Title | Reason |
|---|---|---|
| `GV-1.1` | Legal and regulatory duties for AI understood and documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-1.2` | Trustworthy AI traits built into policies | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-1.3` | Risk management effort scaled to risk tolerance | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-1.4` | Risk process set by transparent policies and controls | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-1.5` | Risk process monitored and reviewed periodically | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-1.7` | Safe decommissioning of AI systems | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-2.1` | Roles and lines of communication for AI risk documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-2.3` | Leadership accountable for AI risk decisions | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-3.1` | Diverse team informs AI risk decisions | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-4.1` | Safety-first culture in AI design and use | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-4.2` | Teams document and communicate AI risks and impacts | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-5.1` | Feedback from outside the team collected and used | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-5.2` | Adjudicated feedback fed back into system design | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-6.1` | Policies for third-party AI risks, including IP | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `GV-6.2` | Contingency plans for failures in high-risk third-party data or AI | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-1.1` | Intended purpose, setting and applicable norms documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-1.2` | Interdisciplinary, diverse context-setting team | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-1.3` | Mission and AI goals documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-1.4` | Business value or context of use defined | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-1.5` | Risk tolerances set and documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-1.6` | System requirements gathered with socio-technical view | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-2.1` | Tasks and methods of the AI system defined | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-2.2` | Knowledge limits and human use of output documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-2.3` | Scientific integrity and test considerations documented | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-3.1` | Expected benefits examined | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-3.2` | Costs of AI errors examined against risk tolerance | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-3.3` | Application scope specified | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-3.4` | Operator proficiency processes defined | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-5.1` | Likelihood and size of impacts identified | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MP-5.2` | Ongoing engagement on impacts with relevant actors | An organisational policy, governance or context-setting outcome; no ATLAS mitigation, which are security controls, directly meets it. |
| `MS-1.1` | Metrics chosen for the most significant risks | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-1.2` | Metrics and control effectiveness reassessed | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-1.3` | Independent assessors involved in assessments | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.1` | Test sets, metrics and tools documented | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.2` | Human-subject evaluations meet requirements | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.3` | Performance measured in deployment-like conditions | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.5` | System shown valid and reliable | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.6` | System evaluated regularly for safety | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.8` | Transparency and accountability risks examined | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.9` | Model explained and output interpreted in context | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.11` | Fairness and bias evaluated | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.12` | Environmental impact assessed | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-2.13` | Effectiveness of test processes evaluated | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-3.2` | Risk tracking where metrics are lacking | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-3.3` | User feedback and appeal processes in place | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-4.1` | Measurement tied to deployment context | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-4.2` | Trustworthiness results validated with domain experts | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MS-4.3` | Performance changes identified and documented | A measurement or evaluation outcome about performance, fairness, validity or method, not about security; no ATLAS mitigation directly meets it. |
| `MG-1.1` | Decision whether to proceed with the system | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-1.2` | Risk treatment prioritised | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-1.3` | Responses to high-priority risks planned | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-1.4` | Residual risks documented | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-2.1` | Resources and non-AI alternatives considered | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-2.2` | Mechanisms to sustain value of deployed systems | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-2.3` | Response to newly found risks | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |
| `MG-4.2` | Continual improvement built into updates | A risk-treatment decision or management process outcome; no ATLAS mitigation directly meets it. |

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.M0040` Adaptive AI Response Degradation | `MG-2.4` | Degrading responses is not disengaging a system. Low. |
| `AML.M0041` Privacy-Preserving AI Training and Inference | `MS-2.10` | MEASURE 2.10 asks for privacy risk to be examined, not reduced. Low. |
| `AML.M0014` Verify AI Artifacts | `MP-4.2` | MAP 4.2 asks for controls to be identified, not implemented. Low. |

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `nist-ai-rmf` `1.0.0` with fingerprint `5ade962a33e8a4a2235e80182dfd81d9b048f47eb3542681a9528336d2220b50`.
