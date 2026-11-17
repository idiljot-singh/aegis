# ADR 0021: Calls to the identity provider go through `aegis-net`, with an operator-set destination

## Status

Accepted 2026-11-17 after owner answers on scoring, unknown sensitivity, undetermined findings and deletion. Proposed 2026-11-16 (Architect, WP 1.1). Amends [ADR 0011](0011-untrusted-input.md) rule 6 (which destinations are allowed) for one case. Moves the first build of `aegis-net` ([ADR 0002](0002-workspace-and-crate-boundaries.md)) into phase 1, WP 1.5.

## Context

Sign-in (ADR 0005) needs the API to call the identity provider: fetch its discovery document and signing keys, and exchange the sign-in code for tokens. ADR 0002 says only `aegis-net` may make outbound HTTP calls, and `cargo-deny` bans `reqwest` everywhere else. No phase 1 work package builds `aegis-net`, yet phase 1 cannot sign anyone in without it.

ADR 0011 rule 6 refuses private and loopback addresses in the hosted edition, and allows `http` only for self-hosted admins. But the identity provider is set by the operator, not by a tenant: in development it is Keycloak on `http://localhost:8081`, and a self-hosted customer's IdP is usually on a private network.

## Decision

In plain words: `aegis-net` is built in phase 1 by the API builder, with the full SSRF protection from ADR 0011. The identity provider's address is the one exception to the private-address rule, because it is set by whoever runs AEGIS, not by a customer, and it is fixed at start-up.

Technical detail:
- WP 1.5 creates `crates/aegis-net` implementing ADR 0011 rule 6 in full (resolve then check every address, connect to the checked address, no automatic redirects, connect and total timeouts, response size cap). Later phases reuse it unchanged.
- `aegis-net` offers a destination policy `OperatorOrigin { scheme, host, port }`, built once at start-up from `AEGIS_OIDC_ISSUER`. Requests to exactly that origin skip the private-range check. Metadata addresses (`169.254.169.254`, `fd00:ec2::254`) are still always refused. Any other origin goes through the normal policy.
- `http` is accepted for the issuer only when `AEGIS_OIDC_ALLOW_HTTP=true`, which is for development; the program logs a warning at start-up when it is set. Production issuers are `https`.
- Every IdP endpoint (token, keys) must have the same origin as the issuer, or start-up fails. This stops a tampered discovery document from sending the code exchange elsewhere.
- Limits for IdP calls: connect timeout 5 s, total timeout 10 s, response cap 256 KiB.
- The OIDC library is used with an HTTP client function that calls `aegis-net`; it must not pull in its own client. The WP 1.5 builder confirms the `openidconnect` crate allows this.

## Consequences

Good:
- One outbound path from the first day, as ADR 0002 intended; later phases do not retrofit it.
- Development and self-hosted sign-in work without weakening the rule for tenant-supplied URLs.

Bad:
- WP 1.5 is larger by one crate.
- An operator who misconfigures the issuer can point AEGIS at an internal service. That is an operator mistake, not a tenant attack, and the response is only ever parsed as OIDC JSON.

## Alternatives considered

- **Let `aegis-api` depend on `reqwest` for OIDC only**: quickest, but breaks the single-gateway rule and the `cargo-deny` ban.
- **Treat the issuer as a tenant URL with the normal policy**: development and most self-hosted installs could not sign in.
