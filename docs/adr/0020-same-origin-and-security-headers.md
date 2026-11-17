# ADR 0020: Same origin for web app and API, and the exact security headers

## Status

Accepted 2026-11-17 after owner answers on scoring, unknown sensitivity, undetermined findings and deletion. Proposed 2026-11-16 (Architect, WP 1.1). Resolves the carry-over note in `STATUS.md`: `web/README.md` mentions an API on another origin while [ADR 0001](0001-language-and-stack.md) says same origin, and the Content Security Policy in `web/index.html` is stricter than the one written in [ADR 0011](0011-untrusted-input.md). Amends the CSP string in ADR 0011 rule 4. Built in WP 1.5; the web README is corrected by the frontend builder in phase 2 (WP 2.4).

## Context

The browser app and the API can be served from one address (`https://aegis.example.com/` and `https://aegis.example.com/api/v1/`) or from two. Two addresses need cross-origin resource sharing (CORS) rules, cookies that cross sites, and a wider CSP. ADR 0001 chose one address. The phase 0 web scaffold kept a `VITE_API_BASE_URL` setting and a README line about "another origin", which invites the opposite.

The scaffold's CSP (`default-src 'none'` and an explicit allow per type) is stricter than ADR 0011's (`default-src 'self'`) and works with the libraries chosen. A stricter policy that already works is better.

## Decision

In plain words: one address only. `aegis-api` serves the built web app and the API from the same origin, in development (through the Vite proxy) and in production. The API sends the scaffold's stricter content security policy as a real HTTP header, plus a fixed set of other protective headers on every response.

Technical detail:

**Origin**
- Same origin is correct; ADR 0001 stands. `VITE_API_BASE_URL` must be empty or removed, so the generated client calls relative paths (`/api/v1/...`). The README line "If the API lives on another origin, add it to `connect-src`" is wrong and is removed in WP 2.4.
- The API sends no CORS headers at all and answers cross-origin preflight requests with no `Access-Control-Allow-*` headers, so browsers refuse cross-origin calls.
- `AEGIS_PUBLIC_URL` is the one origin. The CSRF `Origin` check (ADR 0005) compares against it exactly.

**Content Security Policy** (replaces the string in ADR 0011 rule 4)
- On HTML responses (the web app's `index.html`):
  `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'; object-src 'none'`
- On every other response (JSON, problem details, static assets): `default-src 'none'; frame-ancestors 'none'; base-uri 'none'`.
- The `<meta>` CSP in `web/index.html` stays as a second layer. It cannot express `frame-ancestors`, which is why the header is required.

**Other headers on every response**

| Header | Value |
|---|---|
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `no-referrer` |
| `X-Frame-Options` | `DENY` (older browsers; `frame-ancestors` covers new ones) |
| `Cross-Origin-Opener-Policy` | `same-origin` |
| `Cross-Origin-Resource-Policy` | `same-origin` |
| `Permissions-Policy` | `camera=(), microphone=(), geolocation=(), payment=()` |
| `Strict-Transport-Security` | `max-age=31536000; includeSubDomains`, only when `AEGIS_PUBLIC_URL` is `https` |
| `Cache-Control` | `no-store` on everything under `/api/v1`; static files with a content hash in their name may be cached `public, max-age=31536000, immutable`; `index.html` is `no-cache` |
| `X-Request-Id` | ADR 0010 |

Sign-out returns the identity provider's end-session URL as JSON and the web app navigates to it, rather than the API redirecting a form post, because `form-action 'self'` blocks a form post that redirects to another origin in some browsers.

## Consequences

Good:
- No CORS configuration to get wrong; cookies stay `SameSite=Lax` and `__Host-`.
- The strictest policy that already works with the scaffold becomes the product's policy.
- The phase 1 gate can check headers with one test over every route.

Bad:
- The web app and API must be deployed together behind one host name. A CDN in front (phase 8) must keep that.
- `style-src 'self'` with no `'unsafe-inline'` rules out UI libraries that inject inline styles. The phase 0 scaffold already works within this.

## Alternatives considered

- **Separate origins with CORS**: lets the front end be hosted on a CDN alone, but needs credentialed CORS, a wider `connect-src` and cross-site cookie handling. Not needed.
- **Keep ADR 0011's `default-src 'self'`**: works, but allows more than the app uses. The stricter scaffold policy is already proven.
