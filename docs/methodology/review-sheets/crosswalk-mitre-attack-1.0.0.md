# Review sheet: crosswalk mitre-attack 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Crosswalk | `mitre-attack` version `1.0.0` |
| Title | ATLAS to MITRE ATT&CK Enterprise |
| Fingerprint | `b21acf78186d69138917a173040dd13573acf94b3dacc71341485a1d3e67d290` |
| Framework | MITRE ATT&CK Enterprise, v20.1 |
| ATLAS release | 2026.10 (format 6.1.0) |
| Date | 2026-11-19 |
| Curator | Curator agent, WP 2.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Edition found.** MITRE ATT&CK Enterprise v20.1, current since 13 October 2026 (attack.mitre.org/resources/versions). Every ATT&CK ID used was checked against the v20.1 STIX bundle (enterprise-attack-20.1.json, mitre-attack/attack-stix-data); none is revoked or deprecated.

**Licence found.** MITRE ATT&CK terms of use: non-exclusive, royalty-free licence for research, development and commercial use, provided MITRE's copyright notice and licence are kept. Technique names are quoted as published.

**Summary.** 48 rows come straight from the `attack-reference` field ATLAS gives its techniques; they are `published`, `high`. Seven further rows are the Curator's, where an ATLAS technique is plainly the AI-side case of an ATT&CK technique but ATLAS gives no reference. No row links an ATLAS technique to an ATT&CK tactic. Only ATT&CK techniques that have a row are listed as items, so this crosswalk has no unmapped items.

**Fingerprint caveat.** Computed by the Curator's script as SHA-256 over the file bytes (CRLF normalised to LF) followed by the hex SHA-256 of the pinned ATLAS file, which is the literal reading of handoff X3. X3 also says "same construction as ADR 0008", which uses a header and per-file framing; the two give different values. The value `aegis-cli crosswalks fingerprint` prints is the one to sign.

**Confidence.** `high`: the framework owner or MITRE published the link. `medium`: the Curator's judgement, backed by cited text on both sides. `low`: thematic link; useful for orientation, weak as evidence.

## 2. Numbers

| Count | Value |
|---|---|
| Items | 54 |
| Items with at least one row | 54 |
| Unmapped items | 0 |
| Rows | 55 |
| Rows, confidence `high` | 48 |
| Rows, confidence `medium` | 6 |
| Rows, confidence `low` | 1 |
| Rows, source `published` | 48 |
| Rows, source `curator` | 7 |
| Rows, relation `equivalent` | 48 |
| Rows, relation `related` | 7 |

## 3. Rows by item

Each block lists the item and its rows: ATLAS ID and name, relation, confidence, source with locator, and the reason in plain words.

#### `T1003` OS Credential Dumping

- **`AML.T0090` OS Credential Dumping**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0090, attack-reference). ATLAS gives ATT&CK T1003 as the source of OS Credential Dumping; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1005` Data from Local System

- **`AML.T0037` Data from Local System**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0037, attack-reference). ATLAS gives ATT&CK T1005 as the source of Data from Local System; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1027` Obfuscated Files or Information

- **`AML.T0123` Obfuscated Files or Information**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0123, attack-reference). ATLAS gives ATT&CK T1027 as the source of Obfuscated Files or Information; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1036` Masquerading

- **`AML.T0074` Masquerading**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0074, attack-reference). ATLAS gives ATT&CK T1036 as the source of Masquerading; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1059` Command and Scripting Interpreter

- **`AML.T0050` Command and Scripting Interpreter**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0050, attack-reference). ATLAS gives ATT&CK T1059 as the source of Command and Scripting Interpreter; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1070` Indicator Removal

- **`AML.T0138` Indicator Removal**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0138, attack-reference). ATLAS gives ATT&CK T1070 as the source of Indicator Removal; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1074` Data Staged

- **`AML.T0127` Data Staged**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0127, attack-reference). ATLAS gives ATT&CK T1074 as the source of Data Staged; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1078` Valid Accounts

- **`AML.T0012` Valid Accounts**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0012, attack-reference). ATLAS gives ATT&CK T1078 as the source of Valid Accounts; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1119` Automated Collection

- **`AML.T0126` Automated Collection**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0126, attack-reference). ATLAS gives ATT&CK T1119 as the source of Automated Collection; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1136` Create Account

- **`AML.T0125` Create Account**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0125, attack-reference). ATLAS gives ATT&CK T1136 as the source of Create Account; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1189` Drive-by Compromise

- **`AML.T0078` Drive-by Compromise**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0078, attack-reference). ATLAS gives ATT&CK T1189 as the source of Drive-by Compromise; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1190` Exploit Public-Facing Application

- **`AML.T0049` Exploit Public-Facing Application**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0049, attack-reference). ATLAS gives ATT&CK T1190 as the source of Exploit Public-Facing Application; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1195` Supply Chain Compromise

- **`AML.T0010` Supply Chain Compromise**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0010, attack-reference). ATLAS gives ATT&CK T1195 as the source of Supply Chain Compromise; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1195.002` Compromise Software Supply Chain

- **`AML.T0010.001` Software**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0010.001, attack-reference). ATLAS gives ATT&CK T1195.002 as the source of Software; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1195.003` Compromise Hardware Supply Chain

- **`AML.T0010.000` Hardware**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0010.000, attack-reference). ATLAS gives ATT&CK T1195.003 as the source of Hardware; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1204` User Execution

- **`AML.T0011` User Execution**: related, medium, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1204 description; ATLAS 2026.10 AML.T0011 description). ATLAS User Execution is ATT&CK User Execution applied to AI artifacts such as models loaded by a user; same user-triggered execution step.
- **`AML.T0011.003` Malicious Link**: related, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0011.003, attack-reference). ATLAS gives the ATT&CK parent T1204 for this sub-technique; the ATLAS entry is a narrower case of the ATT&CK behaviour.

#### `T1204.001` Malicious Link

- **`AML.T0011.003` Malicious Link**: equivalent, medium, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1204.001 description; ATLAS 2026.10 AML.T0011.003 description). ATLAS Malicious Link uses the ATT&CK Malicious Link wording (user clicks a link to gain execution); ATLAS only points to the parent, so this sub-technique link is the Curator's.

#### `T1204.005` Malicious Library

- **`AML.T0011.001` Malicious Package**: related, medium, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1204.005 description; ATLAS 2026.10 AML.T0011.001 description). A malicious package imported by a user (ATLAS) is the AI-side case of ATT&CK Malicious Library, where a user installs a poisoned library.

#### `T1210` Exploitation of Remote Services

- **`AML.T0122` Exploitation of Remote Services**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0122, attack-reference). ATLAS gives ATT&CK T1210 as the source of Exploitation of Remote Services; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1211` Exploitation for Stealth

- **`AML.T0107` Exploitation for Defense Evasion**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0107, attack-reference). ATLAS gives ATT&CK T1211 as the source of Exploitation for Defense Evasion; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1212` Exploitation for Credential Access

- **`AML.T0106` Exploitation for Credential Access**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0106, attack-reference). ATLAS gives ATT&CK T1212 as the source of Exploitation for Credential Access; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1213` Data from Information Repositories

- **`AML.T0036` Data from Information Repositories**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0036, attack-reference). ATLAS gives ATT&CK T1213 as the source of Data from Information Repositories; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1485` Data Destruction

- **`AML.T0101` Data Destruction via AI Agent Tool Invocation**: related, medium, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1485 description; ATLAS 2026.10 AML.T0101 description). ATLAS describes this technique as performing Data Destruction through an agent tool; the effect is ATT&CK Data Destruction, reached through an AI agent.

#### `T1497` Virtualization/Sandbox Evasion

- **`AML.T0097` Virtualization/Sandbox Evasion**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0097, attack-reference). ATLAS gives ATT&CK T1497 as the source of Virtualization/Sandbox Evasion; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1499` Endpoint Denial of Service

- **`AML.T0029` Denial of AI Service**: related, medium, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1499 description; ATLAS 2026.10 AML.T0029 description). Denial of AI Service floods an AI service to degrade it, which is endpoint denial of service aimed at AI compute; ATT&CK Application Exhaustion Flood is the closest sub-case.

#### `T1539` Steal Web Session Cookie

- **`AML.T0113` Steal Web Session Cookie**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0113, attack-reference). ATLAS gives ATT&CK T1539 as the source of Steal Web Session Cookie; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1546` Event Triggered Execution

- **`AML.T0142` Event Triggered Execution**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0142, attack-reference). ATLAS gives ATT&CK T1546 as the source of Event Triggered Execution; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1550` Use Alternate Authentication Material

- **`AML.T0091` Use Alternate Authentication Material**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0091, attack-reference). ATLAS gives ATT&CK T1550 as the source of Use Alternate Authentication Material; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1550.001` Application Access Token

- **`AML.T0091.000` Application Access Token**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0091.000, attack-reference). ATLAS gives ATT&CK T1550.001 as the source of Application Access Token; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1550.004` Web Session Cookie

- **`AML.T0091.001` Web Session Cookie**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0091.001, attack-reference). ATLAS gives ATT&CK T1550.004 as the source of Web Session Cookie; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1552` Unsecured Credentials

- **`AML.T0055` Unsecured Credentials**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0055, attack-reference). ATLAS gives ATT&CK T1552 as the source of Unsecured Credentials; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1552.001` Credentials In Files

- **`AML.T0083` Credentials from AI Agent Configuration**: related, medium, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1552.001 description; ATLAS 2026.10 AML.T0083 description). Credentials taken from an AI agent's configuration files are a specific case of ATT&CK Credentials In Files.

#### `T1565.001` Stored Data Manipulation

- **`AML.T0059` Erode Dataset Integrity**: related, low, curator (MITRE ATT&CK Enterprise v20.1; ATT&CK v20.1 T1565.001 description; ATLAS 2026.10 AML.T0059 description). Eroding a dataset by manipulating stored records overlaps ATT&CK Stored Data Manipulation, but the ATLAS aim (wasting trust in data) is broader.

#### `T1566` Phishing

- **`AML.T0052` Phishing**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0052, attack-reference). ATLAS gives ATT&CK T1566 as the source of Phishing; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1583` Acquire Infrastructure

- **`AML.T0008` Acquire Infrastructure**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0008, attack-reference). ATLAS gives ATT&CK T1583 as the source of Acquire Infrastructure; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1583.001` Domains

- **`AML.T0008.002` Domains**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0008.002, attack-reference). ATLAS gives ATT&CK T1583.001 as the source of Domains; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1583.007` Serverless

- **`AML.T0008.004` Serverless**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0008.004, attack-reference). ATLAS gives ATT&CK T1583.007 as the source of Serverless; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1584` Compromise Infrastructure

- **`AML.T0128` Compromise Infrastructure**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0128, attack-reference). ATLAS gives ATT&CK T1584 as the source of Compromise Infrastructure; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1585` Establish Accounts

- **`AML.T0021` Establish Accounts**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0021, attack-reference). ATLAS gives ATT&CK T1585 as the source of Establish Accounts; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1586` Compromise Accounts

- **`AML.T0139` Compromise Accounts**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0139, attack-reference). ATLAS gives ATT&CK T1586 as the source of Compromise Accounts; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1587` Develop Capabilities

- **`AML.T0017` Develop Capabilities**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0017, attack-reference). ATLAS gives ATT&CK T1587 as the source of Develop Capabilities; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1587.001` Malware

- **`AML.T0017.003` Malware**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0017.003, attack-reference). ATLAS gives ATT&CK T1587.001 as the source of Malware; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1588` Obtain Capabilities

- **`AML.T0016` Obtain Capabilities**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0016, attack-reference). ATLAS gives ATT&CK T1588 as the source of Obtain Capabilities; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1588.002` Tool

- **`AML.T0016.001` Software Tools**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0016.001, attack-reference). ATLAS gives ATT&CK T1588.002 as the source of Software Tools; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1588.005` Exploits

- **`AML.T0016.003` Exploits**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0016.003, attack-reference). ATLAS gives ATT&CK T1588.005 as the source of Exploits; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1589` Gather Victim Identity Information

- **`AML.T0087` Gather Victim Identity Information**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0087, attack-reference). ATLAS gives ATT&CK T1589 as the source of Gather Victim Identity Information; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1593` Search Open Websites/Domains

- **`AML.T0095` Search Open Websites/Domains**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0095, attack-reference). ATLAS gives ATT&CK T1593 as the source of Search Open Websites/Domains; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1593.003` Code Repositories

- **`AML.T0095.000` Code Repositories**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0095.000, attack-reference). ATLAS gives ATT&CK T1593.003 as the source of Code Repositories; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1594` Search Victim-Owned Websites

- **`AML.T0003` Search Victim-Owned Websites**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0003, attack-reference). ATLAS gives ATT&CK T1594 as the source of Search Victim-Owned Websites; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1595` Active Scanning

- **`AML.T0006` Active Scanning**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0006, attack-reference). ATLAS gives ATT&CK T1595 as the source of Active Scanning; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1596` Search Open Technical Databases

- **`AML.T0000` Search Open Technical Databases**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0000, attack-reference). ATLAS gives ATT&CK T1596 as the source of Search Open Technical Databases; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1596.005` Scan Databases

- **`AML.T0000.003` Scan Databases**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0000.003, attack-reference). ATLAS gives ATT&CK T1596.005 as the source of Scan Databases; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1611` Escape to Host

- **`AML.T0105` Escape to Host**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0105, attack-reference). ATLAS gives ATT&CK T1611 as the source of Escape to Host; both describe the same adversary behaviour, ATLAS in an AI-system setting.

#### `T1684.001` Impersonation

- **`AML.T0073` Impersonation**: equivalent, high, published (MITRE ATLAS data release 2026.10 (attack-reference fields); ATLAS 2026.10 data, techniques AML.T0073, attack-reference). ATLAS gives ATT&CK T1684.001 as the source of Impersonation; both describe the same adversary behaviour, ATLAS in an AI-system setting.

## 4. Unmapped items

None. Every listed item has at least one row.

## 5. Rows the Curator is least sure of

| ATLAS | Item | Why |
|---|---|---|
| `AML.T0059` Erode Dataset Integrity | `T1565.001` | Erode Dataset Integrity is about wasting trust in data; Stored Data Manipulation is broader. Kept as low. |
| `AML.T0029` Denial of AI Service | `T1499` | Denial of AI Service could also be read as Network Denial of Service (T1498); the endpoint/application flood fits the ATLAS text better. |
| `AML.T0011.003` Malicious Link | `T1204` | ATLAS points this sub-technique at the ATT&CK parent; marked `related` rather than `equivalent`. The Curator adds T1204.001 as the true equivalent. |

**Other notes.** ATT&CK v20 renamed T1211 to Exploitation for Stealth; ATLAS still calls its technique Exploitation for Defense Evasion. ATLAS also gives ATT&CK references on five mitigations (M0011, M0012, M0013, M0018, M0042); they are not used because Part X asks for technique rows only in this file.

## 6. Sign-off

The owner may approve or reject this crosswalk on its own. To approve, copy the sentence below with the fingerprint `aegis-cli crosswalks fingerprint` prints:

> I approve crosswalk `mitre-attack` `1.0.0` with fingerprint `b21acf78186d69138917a173040dd13573acf94b3dacc71341485a1d3e67d290`.
