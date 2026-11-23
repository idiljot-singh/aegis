# Phase 2 gate (WP 2.5)

Status: **in progress**, 2026-11-23. Orchestrator, inline.

## Done

| Check | Result |
|---|---|
| Playwright exit test (PLAN phase 2 exit) on the dev stack | Pass, twice. Sign in through Keycloak, add agent with links, profile with rationale, evidence link on top fix control, mark implemented, heatmap, organisation PDF. |
| Vitest flake (profile test, WP 2.4) | Cause: 5 s test and 1 s `findBy` timeouts under CPU load. Fixed with 20 s / 5 s; 3 full runs green during a cargo build. |
| PDF writer (`report/pdf.rs`) | All text goes through `pdf_str` (escapes `( ) \`, octal for non-printables); no actions, links, forms, images or attachments; stream lengths are byte lengths of ASCII content. |
| Upload path (`evidence.rs`) | Body capped before parsing, 10 MiB file limit, extension plus magic bytes, part Content-Type ignored, file name cleaned (path, control, bidi), AES-256-GCM bound to tenant and row. Download: attachment, `nosniff`, `sandbox` CSP, `no-store`. |
| Cookies | `__Host-aegis_session`: Secure, HttpOnly, SameSite=Lax, Path=/. |
| XSS sinks in web | No `dangerouslySetInnerHTML` or `innerHTML`; rationale rendered as text (vitest). |
| Navigator layer | Stamped layer 4.5, Navigator 5.3.2, domain `atlas-atlas`, as the current `atlas-data` generator; fields used are the same in 4.3 and 4.5. |

## Fixed at the gate

| ID | Severity | Finding | Fix |
|---|---|---|---|
| G2-1 | High (availability) | A 304 for the app page carried the API CSP (`default-src 'none'`); browsers merge it into the cached page, so the app went blank after sign-in. | `middleware::headers`: 304 on a non-API path gets the page CSP. Regression check in `tests/security.rs`. |
| G2-2 | High (availability) | Asset editor crashed: web expected vocabulary `links[].to` as an array, the API sends one entry per triple. | Web type and editor follow the API; handoff line 1251 corrected. |
| G2-3 | Low | `.env.example` had `AEGIS_LOG_FORMAT=pretty`; the API accepts `text` or `json`, so the dev API refused to start. | Set to `text`. |
| G2-4 | Low | Exit spec was never run; several labels and selectors were guesses. | Aligned with the real screens. `e2e/mint-token.spec.ts` mints the setup token (`AEGIS_E2E_MINT=1`). |

## Open

- Accessibility check (no axe tooling installed yet; `@axe-core/playwright` in the exit test is the smallest option).
- XSS payloads on every user-supplied field in the browser (only the rationale has a test today).
- G2-5 Low: a PDF table row taller than one page runs off the page bottom (CSV has the full text).
- Exit test checks for "defended" text on the heatmap, not that the count changed.
- Crosswalk sign-off (WP 2.2b, owner): at least one needed for the gate.
