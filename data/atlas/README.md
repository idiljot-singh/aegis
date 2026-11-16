# Pinned MITRE ATLAS data

| File | Source | SHA-256 |
|---|---|---|
| `ATLAS-2026.10.yaml` | https://raw.githubusercontent.com/mitre-atlas/atlas-data/main/dist/v6/ATLAS-2026.10.yaml | `ac41ee9f99a47084ba5fdfc77ae83a28687e12390240fffeb37df7914ffe142d` |
| `manifest.yaml` | https://raw.githubusercontent.com/mitre-atlas/atlas-data/main/dist/manifest.yaml | not pinned, informational |

Release 2026.10, data format 6.1.0, downloaded 2026-11-16.

Top-level keys: `format-version`, `collection`, `matrix`, `tactics`, `techniques`, `mitigations`, `case-studies`, `entities`, `software`, `relationships`. Objects are maps keyed by ID (for example `AML.T0000`). Links between objects (mitigates, employs, achieves, specializes) live in `relationships`.

`dist/ATLAS-latest.yaml` upstream is a pointer file, not data. Always pin a dated release.

MITRE ATLAS content is used under MITRE's terms of use. AEGIS is not endorsed by MITRE.

`id-changes.yaml` is AEGIS's own curated map of ATLAS IDs that were removed, merged or split, because ATLAS publishes no machine-readable record of them (ADR 0007). It needs Curator and owner sign-off in WP 1.2.
