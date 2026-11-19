# Review sheet: crosswalk nist-ai-600-1 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `nist-ai-600-1` version `1.0.0` |
| Title | ATLAS to NIST AI 600-1 Generative AI Profile |
| Fingerprint | `0e2f672f691c21ebe50d29d11247def9f9d2673066838f66a05ed02dd7c24e2e` |
| Framework | NIST AI 600-1, AI RMF Generative Artificial Intelligence Profile, July 2024 |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** NIST AI 600-1, Generative AI Profile, July 2024 (released 26 July 2024). No revision found on NIST's AI RMF page or elsewhere (checked 2026-11-19). Locators use printed page numbers.

**Licence found.** US Government work by NIST, not subject to copyright in the United States (17 U.S.C. 105).

**Summary.** Technique rows for the twelve GAI risks (section 2) and mitigation rows for suggested actions (section 3) where the action plainly matches an ATLAS mitigation. Only the 14 actions that have a row are listed as items; the profile has 212 actions and listing the rest as unmapped would add nothing for the owner. Five of the twelve risks are unmapped.

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 26 |
| Items with at least one row | 21 |
| Unmapped items | 5 |
| Rows | 28 |
| Rows, confidence `high` | 0 |
| Rows, confidence `medium` | 24 |
| Rows, confidence `low` | 4 |
| Rows, source `published` | 0 |
| Rows, source `curator` | 28 |
| Rows, relation `related` | 13 |
| Rows, relation `supports` | 15 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

### GAI risk

#### `2.2` Confident but false generated content

- **`AML.T0062` Discover LLM Hallucinations**: related, low, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.2 Confabulation, p. 6). NIST's confabulation risk is the model producing false content; ATLAS Discover LLM Hallucinations is an attacker hunting such content to exploit. Thematic link only.

#### `2.3` Violent, hateful or dangerous content

- **`AML.T0054` LLM Jailbreak**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.3 Dangerous, Violent, or Hateful Content, p. 7). NIST notes harmful content can be produced through jailbreaking, prompts that get round output controls, which is ATLAS LLM Jailbreak.

#### `2.4` Leak or inference of personal data

- **`AML.T0137` Training Data Information from AI Models**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.4 Data Privacy, p. 7). NIST says models may leak sensitive information from their training data under adversarial attack; ATLAS covers recovering training data information from models.
- **`AML.T0137.003` Extract Memorized Data**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.4 Data Privacy, p. 7). NIST's data memorisation example, training data revealed by an LLM, is ATLAS Extract Memorized Data.

#### `2.8` Mis- and disinformation at scale

- **`AML.T0088` Generate Deepfakes**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.8 Information Integrity, pp. 9-10). NIST names realistic deepfakes as part of the information integrity risk; ATLAS Generate Deepfakes is an adversary producing them.

#### `2.9` Cyber attacks by and against GAI

- **`AML.T0017.001` Autonomous Exploit Development**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.9 Information Security, p. 10). NIST notes LLMs can find vulnerabilities and write exploit code; ATLAS Autonomous Exploit Development is an adversary using AI that way.
- **`AML.T0020` Training Data Poisoning**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.9 Information Security, p. 11). NIST names data poisoning, an adversary compromising a training dataset to manipulate outputs, which is ATLAS Training Data Poisoning.
- **`AML.T0051` LLM Prompt Injection**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.9 Information Security, pp. 10-11). NIST names prompt injection as an attack GAI is vulnerable to and describes it as input that makes the system behave in unintended ways, which is ATLAS LLM Prompt Injection.
- **`AML.T0051.000` Direct**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.9 Information Security, p. 11). NIST describes direct prompt injection, malicious prompts typed straight into the GAI system; ATLAS has it as the Direct sub-technique.
- **`AML.T0051.001` Indirect**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.9 Information Security, p. 11). NIST describes indirect prompt injection through data likely to be retrieved, the ATLAS Indirect sub-technique.
- **`AML.T0052.000` Spearphishing via Social Engineering LLM**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.9 Information Security, p. 10). NIST warns GAI may augment phishing; ATLAS Spearphishing via Social Engineering LLM is that use of an LLM by an attacker.

#### `2.11` Obscene or abusive imagery, incl. non-consensual images

- **`AML.T0088` Generate Deepfakes**: related, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.11 Obscene, Degrading, and/or Abusive Content, p. 11). NIST names realistic deepfakes of real people, including intimate images, under this risk; ATLAS Generate Deepfakes is the producing step.

#### `2.12` Opaque third-party components in the value chain

- **`AML.T0010` Supply Chain Compromise**: related, low, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 2.12 Value Chain and Component Integration, p. 12). NIST's value chain risk is untraceable third-party components and weak supplier vetting; ATLAS Supply Chain Compromise exploits that. NIST frames it as a governance gap, not an attack.

### Suggested action

#### `MP-2.3-005` Regular adversarial testing of GAI

- **`AML.M0035` AI Red Team**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MAP 2.3, action MP-2.3-005, p. 25). The action asks for regular adversarial testing of GAI systems, which an ATLAS AI red team carries out.

#### `MP-5.1-005` Red-teaming and chaos testing for failure modes

- **`AML.M0035` AI Red Team**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MAP 5.1, action MP-5.1-005, p. 27). The action names GAI red-teaming and adversarial role-play to find failure modes, the work of an AI red team.

#### `MS-2.7-007` Red-teaming GAI for attack resilience

- **`AML.M0035` AI Red Team**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MEASURE 2.7, action MS-2.7-007, p. 33). The action asks for AI red-teaming against prompt injection, adversarial examples, poisoning, membership inference and extraction, which is ATLAS AI Red Team.

#### `MS-2.10-001` Red-teaming for privacy leaks and extraction

- **`AML.M0035` AI Red Team**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MEASURE 2.10, action MS-2.10-001, p. 35). The action asks for AI red-teaming on training data leakage, extraction and membership inference, a privacy-focused use of an AI red team.

#### `GV-1.6-003` Inventory entries include provenance and known issues

- **`AML.M0023` Maintain an AI Bill of Materials**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, GOVERN 1.6, action GV-1.6-003, p. 16). The inventory entry this action describes lists components and their origin, which an AI bill of materials holds.
- **`AML.M0025` Maintain AI Dataset Provenance**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, GOVERN 1.6, action GV-1.6-003, p. 16). The action asks for data provenance (source, signatures, versioning) in each GAI inventory entry, which dataset provenance records supply.

#### `MS-2.5-005` Verify provenance of training and test data

- **`AML.M0025` Maintain AI Dataset Provenance**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MEASURE 2.5, action MS-2.5-005, p. 31). The action asks to verify the provenance of training, test and fine-tuning data, which needs the records ATLAS dataset provenance keeps.

#### `MG-4.1-006` Track dataset changes for provenance

- **`AML.M0025` Maintain AI Dataset Provenance**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MANAGE 4.1, action MG-4.1-006, p. 44). The action asks to track dataset changes and deletions for provenance, the history ATLAS Maintain AI Dataset Provenance requires.

#### `MG-3.2-005` Content filters on generated output

- **`AML.M0020` Generative AI Guardrails**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MANAGE 3.2, action MG-3.2-005, p. 43). The action asks for rule-based or model-based content filters on GAI output, which are generative AI guardrails.

#### `MG-3.1-002` Test value chain risks such as poisoning and malware

- **`AML.M0016` Vulnerability Scanning**: supports, low, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MANAGE 3.1, action MG-3.1-002, p. 42). The action asks to test value chain risks including malware and software vulnerabilities; vulnerability scanning covers only that technical part.

#### `MG-4.1-002` Post-deployment monitoring incl. cyber risks

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MANAGE 4.1, action MG-4.1-002, p. 44). The action asks for post-deployment monitoring of GAI systems, including for cyber risks, which AI telemetry logging and monitoring provides.

#### `MS-2.6-005` Architecture can monitor and recover from security anomalies

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, low, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MEASURE 2.6, action MS-2.6-005, p. 32). The action asks that the architecture can monitor outputs and react to security anomalies; telemetry and monitoring are the monitoring half.

#### `MG-3.1-003` Re-assess model risk after fine-tuning or for third-party models

- **`AML.M0008` Validate AI Model**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MANAGE 3.1, action MG-3.1-003, p. 42). The action asks to re-assess model risks after fine-tuning or RAG and for third-party models, which is ATLAS Validate AI Model repeated after change.

#### `MP-4.1-007` Re-evaluate models built on third-party models

- **`AML.M0008` Validate AI Model**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MAP 4.1, action MP-4.1-007, p. 26). The action asks to re-evaluate models fine-tuned on top of third-party models; ATLAS model validation covers acquired and fine-tuned models.

#### `MG-2.2-009` Use synthetic data and privacy-enhancing techniques

- **`AML.M0041` Privacy-Preserving AI Training and Inference**: supports, medium, curator (NIST AI 600-1, Artificial Intelligence Risk Management Framework: Generative Artificial Intelligence Profile, July 2024 (printed page numbers); Section 3, MANAGE 2.2, action MG-2.2-009, p. 41). The action suggests synthetic data and other privacy-enhancing techniques in GAI development, as ATLAS privacy-preserving training does.

## 4. Unmapped items

| Item | Title | Reason |
|---|---|---|
| `2.1` | Easier access to chemical, biological, radiological or nuclear weapon know-how | A misuse-of-output risk about weapons knowledge; no ATLAS technique describes it, and ATLAS mitigations are not specific to it. |
| `2.5` | Energy and environmental cost | An environmental cost risk with no adversary involved; outside ATLAS scope. |
| `2.6` | Harmful bias and loss of diversity | A fairness and bias risk; ATLAS techniques and mitigations do not address it. |
| `2.7` | Unhealthy human reliance on or trust in GAI | A human over-reliance risk with no adversary step; ATLAS has no matching technique (closest, trusted-output manipulation, needs an attacker). |
| `2.10` | Copyright, trademark and trade secret exposure | A content-rights risk about generated copyrighted material; ATLAS AI Intellectual Property Theft concerns stealing models and is a different harm. |

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.T0010` Supply Chain Compromise | `2.12` | NIST frames value-chain risk as a governance gap, not an attack. Low. |
| `AML.T0062` Discover LLM Hallucinations | `2.2` | Confabulation is not adversarial. Low. |
| `AML.M0016` Vulnerability Scanning | `MG-3.1-002` | The action also covers labour, privacy and geopolitical checks; scanning covers only the technical part. Low. |

**Other notes.** The item IDs for risks are the profile's section numbers (2.1 to 2.12); NIST gives the risks no other identifier.

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `nist-ai-600-1` `1.0.0` with fingerprint `0e2f672f691c21ebe50d29d11247def9f9d2673066838f66a05ed02dd7c24e2e`.
