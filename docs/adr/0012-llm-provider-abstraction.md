# ADR 0012: LLM provider abstraction, and working with no LLM

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). Built in WP 6.4; the WP 6.1 Architect refines prompts, retrieval and guardrails within these limits.

## Context

Customers use different models: some a cloud API (OpenAI, Anthropic, Google, AWS Bedrock, Azure), some a local server (Ollama, vLLM, LM Studio, llama.cpp), some none at all, for cost, privacy or policy reasons. The plan decided that AEGIS is tied to no vendor, each tenant connects its own model, and every feature except the assistant and tag suggestions works with no model.

## Decision

In plain words: AEGIS talks to language models through one internal plug, with an adapter for each style of API. Each customer's admin enters their own model's address and key and chooses which AEGIS features may use it. With no model connected, AI features are simply hidden; nothing else changes. Model answers are always treated as suggestions, never as facts.

Technical detail:

**Interface** (`aegis-llm`)
- One trait, `LlmProvider`, with: `chat` (messages in, one reply out), `chat_stream` (reply as a stream of text pieces), `embed` (optional; returns `Unsupported` when the connection has no embedding model), and `capabilities` (streaming, embeddings, maximum context, as reported by configuration or probing).
- The trait must be usable as a trait object (`Box<dyn LlmProvider>`) because the adapter is chosen at run time per tenant. Whether that needs the `async-trait` crate or returns boxed futures depends on the Rust version at the time; the WP 6.4 builder confirms.
- Messages use a neutral shape: role (`system`, `user`, `assistant`) and text. No vendor-specific features (tool calling, JSON modes, caching hints) are required by any AEGIS prompt. An adapter may use them internally if it falls back cleanly.

**Adapters**
1. OpenAI-compatible chat completions API. Covers Ollama, vLLM, LM Studio, llama.cpp server, LocalAI, OpenAI, Azure OpenAI, Mistral, Groq, OpenRouter and most gateways.
2. Native adapters where the API differs: Anthropic Messages, Google Gemini, AWS Bedrock. One file each. Bedrock needs AWS request signing (see the vendor SDK exception in ADR 0002).
3. All HTTP goes through `aegis-net` (ADR 0011). The base URL is tenant input and is checked like any other outbound address.

**Connection settings** (`llm_connections`, tenant-scoped, `tenant:configure` permission)
- Adapter kind, base URL, model name, optional embedding model name, API key (optional for local models), enabled features (`assistant`, `intel_tag_suggestions`), and limits: request timeout (default 60 seconds), maximum output tokens, daily token budget.
- The key is encrypted at rest by `aegis-db` (AES-256-GCM with a key ID so keys can be rotated; the master key comes from the environment or a secret manager, WP 6.1 decides which) and is never returned by the API; the API returns only "set" or "not set".
- "Test connection" sends one short fixed prompt and reports success, latency and the model name returned. It reveals no response body beyond that.

**With no LLM connected**
- `GET /api/v1/session` reports `llm_available: false`; the web app hides the assistant and suggestion buttons.
- Endpoints that need a model return 409 with code `llm_not_configured`.
- No other code path checks for an LLM. A CI test runs the full API suite with no connection configured.

**What models may and may not do**
- May: answer assistant questions with citations to ATLAS IDs; suggest technique tags for feed items for analyst review.
- May not: create or change findings, rules, attributes, controls or any record without a person accepting it; call write operations; see another tenant's data; see this tenant's asset data unless the tenant admin enabled "share tenant data with the assistant" (off by default).
- Retrieval for the assistant uses PostgreSQL full-text search; embeddings are used only if the connection offers them.
- Prompts are versioned files in `crates/aegis-llm/prompts/`, reviewed like code. Each stored suggestion records the prompt version, adapter, model name and time.

## Consequences

Good:
- No vendor lock-in and no LLM bill for AEGIS. Privacy-sensitive customers can stay fully local or switch the assistant off.
- The core product's value never depends on model quality.

Bad:
- Answer quality varies with the customer's model; a small local model will give weaker assistant answers. The interface must say which model answered.
- Prompts limited to features every provider supports cannot use some providers' best features.
- Each native adapter is code to maintain as vendor APIs change.
- In the hosted edition, a tenant whose model runs on a private network cannot connect it directly (private addresses are refused). They need the self-hosted edition or must expose the model through a reachable gateway.

## Alternatives considered

- **A third-party multi-provider library**: less code, but adds a large dependency with its own release cadence, and it would still need our SSRF guard around it.
- **Ship a built-in model**: works out of the box, but large downloads, hardware requirements and licensing questions, and against the plan's "no provider built in".
- **OpenAI-compatible only**: covers most providers through gateways, but forces Anthropic, Gemini and Bedrock users to run a translating proxy.
