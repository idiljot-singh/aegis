# How AEGIS uses MITRE ATLAS

MITRE ATLAS (Adversarial Threat Landscape for Artificial-Intelligence Systems) is MITRE's public knowledge base of attacks on AI systems. AEGIS is built on it. This page records what AEGIS takes from ATLAS, which release, and the obligations that come with using it.

## What AEGIS uses

| ATLAS content | How AEGIS uses it | Phase |
|---|---|---|
| Tactics and techniques | The targets of the mapping rules: each rule says which techniques apply to an asset | 1 |
| Mitigations and their links to techniques | Become controls. For each technique found, AEGIS lists ATLAS's own `mitigates` links and the text explaining how each mitigation applies | 1, 2 |
| Case studies | Rule references, training lessons and quizzes, and a threat intelligence source | 1, 4, 6 |
| Entities and software | Loaded and validated; uses beyond that are decided in later phases | 0 |
| References to MITRE ATT&CK | Input to the ATT&CK crosswalk | 2 |
| Descriptions (text) | Shown on technique, mitigation and case-study pages, kept exactly as published | 2 |

Rules: AEGIS does not change ATLAS content. It does not add or remove ATLAS's mitigation links; its own judgements (rules, crosswalks, severities) are kept separate and labelled as AEGIS's.

## The pinned release

| Item | Value |
|---|---|
| Release | 2026.10 |
| Data format | 6.1.0 |
| File | `data/atlas/ATLAS-2026.10.yaml` |
| Source | `https://raw.githubusercontent.com/mitre-atlas/atlas-data/main/dist/v6/ATLAS-2026.10.yaml` |
| SHA-256 | `ac41ee9f99a47084ba5fdfc77ae83a28687e12390240fffeb37df7914ffe142d` |
| Downloaded | 16 November 2026 |
| Upstream modified date | 28 October 2026 |

How it is used safely ([ADR 0007](../adr/0007-atlas-releases-and-id-changes.md), [ADR 0011](../adr/0011-untrusted-input.md)):
- The file is compiled into AEGIS. Its fingerprint is checked before it is read; any mismatch stops the program.
- AEGIS never downloads ATLAS while running. New releases are reviewed, the rules are updated, the product owner signs off, and the update ships as a new AEGIS version.
- MITRE renamed and removed some IDs in 2026 without a machine-readable record. AEGIS keeps its own map of changed IDs, `data/atlas/id-changes.yaml`, with a citation to MITRE's changelog for each entry.
- ATLAS text quotes real attack payloads (for example an exfiltration image tag in `AML.T0077` and prompt-injection strings in case studies). AEGIS treats it as untrusted: rendered as plain text, images not loaded, and labelled as data if it is ever passed to a language model.

Status: the file is pinned. The loader that reads it (WP 0.4) has not been built yet.

## Attribution and endorsement

- **Attribution.** Wherever AEGIS shows ATLAS content (screens, reports, exports, MCP tool output, training material), it must credit MITRE ATLAS as the source and state the release used. The exact wording and placement are set before release, once the terms below have been checked.
- **No implied endorsement.** AEGIS must not suggest that MITRE endorses, certifies, partners with or reviewed AEGIS. This affects product naming, marketing, the website and sales material as well as the product itself. `data/atlas/README.md` already states: "AEGIS is not endorsed by MITRE."
- **Separating MITRE content from AEGIS content.** Screens and reports should make clear which parts are ATLAS (techniques, mitigations, case studies) and which are AEGIS's own judgement (rules, severities, crosswalks, risk scores). A wrong rule is AEGIS's error, not MITRE's.

## To check before release

> The exact terms of use have **not** been read for this document, and no wording from them is quoted here.

Before the first public release, someone must:
1. Read MITRE's published terms of use for ATLAS and the licence file in the `mitre-atlas/atlas-data` repository, as they stand on that date.
2. Confirm that AEGIS's planned uses are permitted: redistribution of the data file inside the product, display, modification for display (rendering, linking), use in a commercial product, and use in derived training content.
3. Write the required attribution text and notices exactly as the terms require, and record where they appear.
4. Check the same for MITRE ATT&CK, which has its own terms, before the ATT&CK crosswalk ships.
5. Record the result, the date checked and the version of the terms in this document.

This check is a planned task (plan section 9; WP 8.5 legal drafts) and should be done by someone able to interpret licence terms.
