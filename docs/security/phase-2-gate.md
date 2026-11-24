# Phase 2 gate (WP 2.5)

Status: **passed** 2026-11-24. All checks done 2026-11-23; owner signed crosswalk `owasp-llm-top10` 1.0.0 on 2026-11-24 (WP 2.2b). Orchestrator, inline.

## Done

| Check | Result |
|---|---|
| Playwright exit test (PLAN phase 2 exit) on the dev stack | Pass. Sign in through Keycloak, add agent with links, profile with rationale, evidence link on top fix control, mark implemented, heatmap for the agent goes from 0 to more than 0 defended cells, organisation PDF. |
| Vitest flake (profile test, WP 2.4) | Cause: 5 s test and 1 s `findBy` timeouts under CPU load. Fixed with 20 s / 5 s; 3 full runs green during a cargo build. |
| PDF writer (`report/pdf.rs`) | All text goes through `pdf_str` (escapes `( ) \`, octal for non-printables); no actions, links, forms, images or attachments; stream lengths are byte lengths of ASCII content. |
| Upload path (`evidence.rs`) | Body capped before parsing, 10 MiB file limit, extension plus magic bytes, part Content-Type ignored, file name cleaned (path, control, bidi), AES-256-GCM bound to tenant and row. Download: attachment, `nosniff`, `sandbox` CSP, `no-store`. |
| Cookies | `__Host-aegis_session`: Secure, HttpOnly, SameSite=Lax, Path=/. |
| XSS sinks in web | No `dangerouslySetInnerHTML` or `innerHTML`; rationale rendered as text (vitest). |
| XSS in the browser (`e2e/xss.spec.ts`, `AEGIS_E2E_XSS=1`) | Script and image payload stored in asset name, description and tag, evidence link title and URL, evidence file title and file name, withdraw reason, not-applicable note, risk acceptance reason and tenant name; 14 screens visited. Payload shown as text, no element created, no script run, no dialog. Invitation email skipped (format check). |
| Accessibility (`e2e/a11y.spec.ts`, axe 4.14.0) | WCAG 2.1 A and AA on 16 screens, light and dark theme: 0 violations after G2-6. |
| Full checks | fmt, clippy (workspace, all targets, `-D warnings`), cargo deny, web lint, typecheck, vitest 25/25, build. |
| Navigator layer | Stamped layer 4.5, Navigator 5.3.2, domain `atlas-atlas`, as the current `atlas-data` generator; fields used are the same in 4.3 and 4.5. |

## Fixed at the gate

| ID | Severity | Finding | Fix |
|---|---|---|---|
| G2-1 | High (availability) | A 304 for the app page carried the API CSP (`default-src 'none'`); browsers merge it into the cached page, so the app went blank after sign-in. | `middleware::headers`: 304 on a non-API path gets the page CSP. Regression check in `tests/security.rs`. |
| G2-2 | High (availability) | Asset editor crashed: web expected vocabulary `links[].to` as an array, the API sends one entry per triple. | Web type and editor follow the API; handoff line 1251 corrected. |
| G2-3 | Low | `.env.example` had `AEGIS_LOG_FORMAT=pretty`; the API accepts `text` or `json`, so the dev API refused to start. | Set to `text`. |
| G2-4 | Low | Exit spec was never run; several labels and selectors were guesses; heatmap step did not prove a change. | Aligned with the real screens; heatmap step counts defended cells before and after. `e2e/mint-token.spec.ts` mints the setup token (`AEGIS_E2E_MINT=1`). |
| G2-5 | Low | A PDF table row taller than one page ran off the page bottom. | `row()` checks room per line; unit test fails without the fix. |
| G2-6 | Medium (WCAG 2.5.3) | Heatmap cells: accessible name did not contain the visible text (axe `label-content-name-mismatch`, every cell). | Name starts with the visible text. |
| G2-7 | Medium (dependency) | RUSTSEC-2026-0592, stack overflow in `url` `Url::origin()` (2.5.8). AEGIS never calls `origin()`. | `url` 2.5.9. |

## Open

- Crosswalk sign-off (WP 2.2b, owner): done, `owasp-llm-top10` 1.0.0 signed 2026-11-24; the other six stay unsigned.
- Carried, not blocking: L3 picomatch (phase 1), contract gaps listed in STATUS.
