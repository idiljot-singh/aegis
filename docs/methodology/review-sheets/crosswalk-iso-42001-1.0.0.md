# Review sheet: crosswalk iso-42001 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `iso-42001` version `1.0.0` |
| Title | ATLAS mitigations to ISO/IEC 42001 Annex A controls |
| Fingerprint | `9592cde63afa651e716ff74f021ea0d2a47b09db4a350b5cdf0d6ac31009c39b` |
| Framework | ISO/IEC 42001, AI management system, 2023 (edition 1) |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** ISO/IEC 42001:2023, edition 1, published 2023-12, stage 60.60 (iso.org/standard/42001, checked 2026-11-19); no amendment listed. EN ISO/IEC 42001:2026 is the unchanged European adoption.

**Licence found.** Copyright ISO/IEC, sold by ISO. No text is reproduced; only Annex A identifiers with AEGIS's own short titles (owner decision 5).

**Summary.** The Curator could not read the standard itself (paid; ISO's online preview refused automated access). The 38 Annex A identifiers were taken from two secondary sources (isms.online lists 38; opensecurityarchitecture.org lists 37, missing A.7.6). The owner should check the identifiers and the rows against a licensed copy before sign-off. Because only control names were available, the four `medium` rows rest on control names that leave no doubt (data provenance, event logs, operation and monitoring, verification and validation); all others are `low`.

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 38 |
| Items with at least one row | 11 |
| Unmapped items | 27 |
| Rows | 12 |
| Rows, confidence `high` | 0 |
| Rows, confidence `medium` | 4 |
| Rows, confidence `low` | 8 |
| Rows, source `published` | 0 |
| Rows, source `curator` | 12 |
| Rows, relation `supports` | 12 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

### Resources for AI systems

#### `A.4.2` Document resources

- **`AML.M0023` Maintain an AI Bill of Materials**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.4.2). An AI bill of materials documents the models, data and software an AI system uses, one way to document its resources.

#### `A.4.4` Document tooling resources

- **`AML.M0023` Maintain an AI Bill of Materials**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.4.4). The AI bill of materials lists software packages and runtimes, part of documenting tooling resources.

#### `A.4.6` Document people and skills

- **`AML.M0018` User Training**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.4.6). ATLAS User Training builds staff awareness of AI risks; the control is about documenting people and skills, so the link is partial.

### AI system life cycle

#### `A.6.2.4` Verification and validation

- **`AML.M0008` Validate AI Model**: supports, medium, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.6.2.4). The control covers verifying and validating AI systems; ATLAS Validate AI Model evaluates models against requirements before and after deployment.
- **`AML.M0035` AI Red Team**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.6.2.4). AI red teaming adds adversarial testing to verification and validation; the control is broader and not security-specific.

#### `A.6.2.6` Operation and monitoring

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.6.2.6). The control covers operating and monitoring AI systems; ATLAS telemetry logging and monitoring is the security part of that monitoring.

#### `A.6.2.8` Event logs

- **`AML.M0024` AI Telemetry Logging and Monitoring**: supports, medium, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.6.2.8). The control is about recording event logs for AI systems; ATLAS AI Telemetry Logging and Monitoring captures and keeps security-relevant AI logs.

### Data for AI systems

#### `A.7.3` Getting data

- **`AML.M0014` Verify AI Artifacts**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.7.3). Verifying the integrity and source of acquired datasets before use supports a controlled data acquisition step.

#### `A.7.4` Data quality

- **`AML.M0007` Sanitize Training Data**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.7.4). Sanitising training data removes poisoned or bad samples, which supports data quality; the control is mainly about fitness for purpose.

#### `A.7.5` Where data came from

- **`AML.M0025` Maintain AI Dataset Provenance**: supports, medium, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.7.5). The control is about recording where data used by AI systems comes from; ATLAS Maintain AI Dataset Provenance keeps that source and change history.

#### `A.7.6` Preparing data

- **`AML.M0007` Sanitize Training Data**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.7.6). Detecting and removing poisoned data before training is one data preparation step; the control covers preparation in general.

### Third parties and customers

#### `A.10.3` Suppliers

- **`AML.M0014` Verify AI Artifacts**: supports, low, curator (ISO/IEC 42001:2023 Information technology, Artificial intelligence, Management system (edition 1, 2023-12); ISO/IEC 42001:2023, Annex A, Table A.1, control A.10.3). Verifying third-party models and data before loading is a technical check on supplier deliverables; the control is about supplier management as a whole.

## 4. Unmapped items

| Item | Title | Reason |
|---|---|---|
| `A.2.2` | Have an AI policy | A policy or governance control; ATLAS mitigations are security controls and none directly meets it. |
| `A.2.3` | Fit AI policy with other policies | A policy or governance control; ATLAS mitigations are security controls and none directly meets it. |
| `A.2.4` | Review the AI policy | A policy or governance control; ATLAS mitigations are security controls and none directly meets it. |
| `A.3.2` | Assign AI roles | An organisational roles or reporting control; no ATLAS mitigation directly meets it. |
| `A.3.3` | Way to raise concerns | An organisational roles or reporting control; no ATLAS mitigation directly meets it. |
| `A.4.3` | Document data resources | A resource documentation control with no matching ATLAS mitigation. |
| `A.4.5` | Document system and computing resources | A resource documentation control with no matching ATLAS mitigation. |
| `A.5.2` | Impact assessment process | An impact assessment control on effects on people and society; outside ATLAS security mitigations. |
| `A.5.3` | Record impact assessments | An impact assessment control on effects on people and society; outside ATLAS security mitigations. |
| `A.5.4` | Impact on individuals and groups | An impact assessment control on effects on people and society; outside ATLAS security mitigations. |
| `A.5.5` | Impact on society | An impact assessment control on effects on people and society; outside ATLAS security mitigations. |
| `A.6.1.2` | Goals for responsible development | A life-cycle design or documentation control that ATLAS mitigations do not directly meet. |
| `A.6.1.3` | Responsible design and development process | A life-cycle design or documentation control that ATLAS mitigations do not directly meet. |
| `A.6.2.2` | System requirements | A life-cycle design or documentation control that ATLAS mitigations do not directly meet. |
| `A.6.2.3` | Design and development records | A life-cycle design or documentation control that ATLAS mitigations do not directly meet. |
| `A.6.2.5` | Deployment | A life-cycle design or documentation control that ATLAS mitigations do not directly meet. |
| `A.6.2.7` | Technical documentation | A life-cycle design or documentation control that ATLAS mitigations do not directly meet. |
| `A.7.2` | Data for development | A data governance control that ATLAS mitigations do not directly meet. |
| `A.8.2` | Information for users | A transparency or communication control; ATLAS has no mitigation for informing interested parties. |
| `A.8.3` | Reporting to outside parties | A transparency or communication control; ATLAS has no mitigation for informing interested parties. |
| `A.8.4` | Telling others about incidents | A transparency or communication control; ATLAS has no mitigation for informing interested parties. |
| `A.8.5` | Information for interested parties | A transparency or communication control; ATLAS has no mitigation for informing interested parties. |
| `A.9.2` | Responsible use process | A responsible-use control set by the organisation; no ATLAS mitigation directly meets it. |
| `A.9.3` | Goals for responsible use | A responsible-use control set by the organisation; no ATLAS mitigation directly meets it. |
| `A.9.4` | Use as intended | A responsible-use control set by the organisation; no ATLAS mitigation directly meets it. |
| `A.10.2` | Share responsibilities | A responsibility-sharing control between parties; no ATLAS mitigation directly meets it. |
| `A.10.4` | Customers | A responsibility-sharing control between parties; no ATLAS mitigation directly meets it. |

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.M0014` Verify AI Artifacts | `A.10.3` | Supplier management is much wider than artifact checks. Low. |
| `AML.M0018` User Training | `A.4.6` | A.4.6 documents people and skills; training is only related. Low. |
| `AML.M0035` AI Red Team | `A.6.2.4` | Red teaming is one form of verification; low until checked against the control text. |

**Other notes.** Locator for every row is the control in Annex A, Table A.1; no page numbers because the Curator had no copy.

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `iso-42001` `1.0.0` with fingerprint `9592cde63afa651e716ff74f021ea0d2a47b09db4a350b5cdf0d6ac31009c39b`.
