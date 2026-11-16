# ADR 0009: Asset model and attribute vocabulary

## Status

Accepted 2026-11-16 after the phase 0 gate. Amended by [ADR 0016](0016-pipeline-and-platform-asset-types.md), which adds two asset types and four links. Proposed 2026-11-16 (Architect, WP 0.2). The asset types, link types and value encoding are decided here. The attribute list below is the starting draft (vocabulary version 1); the Curator completes it in WP 1.2 together with the first rule set, and it is signed off with the rules.

## Context

Rules (ADR 0008) test facts about assets. The inventory screens, the API, the scanners and the discovery connectors all write those facts. If these parts used different names ("has_shell" in one place, "shell_access" in another), rules would silently never match. So there must be exactly one list of asset types, link types and attributes, with exact names, types and allowed values, shared by everything.

## Decision

In plain words: AEGIS knows seven kinds of AI asset and four kinds of connection between them. Each asset has a few free-text fields for people (name, description, owner, tags) and a set of structured facts from a fixed vocabulary that rules can test. The vocabulary lives in one file, `rules/vocabulary.yaml`, which the engine, the API, the inventory forms and the scanners all read. Each fact remembers who or what set it.

Technical detail:

### Asset types

| Type | Meaning |
|---|---|
| `agent` | Software that uses a model to decide and take actions through tools, alone or with a person approving |
| `application` | A product or service that puts a model in front of users or other systems (chatbot, copilot, scoring API) without autonomous tool use |
| `model` | An AI model, whether called through a provider's API or run from its own weights |
| `dataset` | Data used to train, fine-tune, evaluate or fill a retrieval store |
| `tool` | One capability an agent can invoke (a function, plugin or API action) |
| `mcp_server` | A Model Context Protocol server that offers tools or resources to agents |
| `knowledge_base` | A retrieval store (vector database, search index, document store) whose content is placed into a model's context |

Not included, and why: training pipelines and ML platforms (their risks show up as attributes of the model and dataset for now), prompts and prompt templates (an attribute of the agent or application if needed), and generic infrastructure (out of scope; ATT&CK tools cover it).

### Links

| Link type | From | To |
|---|---|---|
| `uses` | `agent` | `model`, `tool`, `mcp_server`, `knowledge_base`, `agent` |
| `uses` | `application` | `model`, `agent`, `tool`, `mcp_server`, `knowledge_base` |
| `provides` | `mcp_server` | `tool` |
| `trained_on` | `model` | `dataset` |
| `built_from` | `knowledge_base` | `dataset` |

Any other combination is rejected by the API. Links belong to one tenant and both ends must be in that tenant.

### Asset record

Core fields (not testable by rules): `id` (UUID v7), `tenant_id`, `type`, `name` (1 to 200 characters), `description` (up to 5,000), `owner` (a user in the tenant, optional), `tags` (up to 20, each up to 50 characters), `origin` (`manual`, `api`, `mcp`, `scan`, `discovery`), created and updated times.

Attributes: zero or more `(name, value)` pairs from the vocabulary. Each stored value also records provenance: source (`manual`, `scan`, `discovery`, `import`, `mcp`, `api`), a reference (scan run, connector or token ID), who set it and when. A missing attribute means "not answered yet" and is treated as unknown by the engine. There is no explicit "unknown" value.

Value encoding in JSON and in the database (`jsonb`):

| Vocabulary type | JSON value | Notes |
|---|---|---|
| `bool` | `true` / `false` | |
| `enum` | string from the allowed values | |
| `set` | array of strings from the allowed values | stored sorted and without duplicates; `[]` is a real answer ("none"), different from missing |
| `integer` | integer within the declared `min` and `max` | |

### Vocabulary file

```yaml
version: 1
asset_types:
  agent:
    label: AI agent
    description: Software that uses a model to decide and act through tools.
  # ... one entry per type above
links:
  - { from: agent, rel: uses, to: [model, tool, mcp_server, knowledge_base, agent] }
  # ... one entry per row of the links table
value_sets:
  capability:
    shell_exec: { label: Run shell commands, description: ... }
    # ...
attributes:
  reads_untrusted_input:
    type: bool
    applies_to: [agent, application]
    label: Reads untrusted content
    question: Does it read content from outside your organisation's control, such as web pages, emails, uploaded files or third-party documents?
    help: Optional longer explanation shown in the inventory form.
  capabilities:
    type: set
    values: capability          # name of a value_set, or an inline map of values
    applies_to: [agent, tool, mcp_server]
    label: Capabilities
    question: What can it do?
  effective_capabilities:
    type: set
    values: capability
    applies_to: [agent]
    derived: true               # computed by the engine, never stored or accepted from input
    label: Capabilities including connected tools
```

Each enum value and set value has a `label` and `description` in plain language, used by the inventory form and in finding evidence.

Rules for the vocabulary:
- Names are lowercase `snake_case`. Attribute names and values are never renamed or reused. To retire one, add `deprecated: true`: the form hides it, existing values stay readable, active rules may not use it.
- Adding attributes or values raises the vocabulary `version`, which is part of the signed rule-set bundle.
- The API validates every attribute write against the vocabulary: known name, applies to the asset's type, not derived, value of the right type and in range. Scanners and discovery connectors use the same validator.
- The web app gets the vocabulary from `GET /api/v1/vocabulary` and builds the inventory questions from it; nothing is hard-coded in the front end.
- Rust code that refers to a specific attribute (scanners, the derived attribute) uses named constants, and a unit test checks each constant exists in the vocabulary with the expected type.

### Derived attribute

There is one derived attribute in version 1. It exists because "what can this agent do?" depends on the agent's own answer and on the tools and MCP servers connected to it, and writing that union by hand in every rule would be error-prone.

`effective_capabilities` (agent) = the agent's own `capabilities`, plus `capabilities` of every tool it `uses`, plus `capabilities` of every MCP server it `uses` and of every tool those servers `provide`.

- A value is reported present if any source contains it.
- If no source contains it and any source is missing `capabilities`, the result for that value is unknown.
- If the agent's own `capabilities` is missing and it has no tool or MCP server links, the whole attribute is missing (unknown).
- Agents reached through `uses` agent to agent are not included (no recursion).

The engine computes this from the asset graph it is given (the asset and its neighbours up to two links away), before evaluating rules.

### Starting attribute list (vocabulary version 1, draft)

The Curator may add attributes and values in WP 1.2. The names below are reserved and should not be changed without a reason recorded in the review sheet.

| Attribute | Type | Applies to | Meaning and allowed values |
|---|---|---|---|
| `environment` | enum | all | `production`, `staging`, `development`, `research` |
| `hosting` | enum | all | `provider_managed`, `self_hosted_cloud`, `on_premises`, `on_device` |
| `internet_exposed` | bool | all | Reachable from the public internet |
| `data_sensitivity` | enum | all | Most sensitive data it handles: `public`, `internal`, `confidential`, `restricted` |
| `handles_personal_data` | bool | all | Processes personal data |
| `supplier` | enum | all | `in_house`, `third_party_vetted`, `third_party_unvetted`, `open_source_community` |
| `autonomy` | enum | agent | `suggest_only`, `human_approves_actions`, `autonomous` |
| `reads_untrusted_input` | bool | agent, application | Reads content from outside the organisation's control |
| `input_channels` | set | agent, application | `internal_users`, `external_users`, `anonymous_public`, `email`, `web_content`, `documents_and_files`, `api_clients`, `other_agents`, `code_repositories` |
| `output_handling` | set | agent, application | How model output is used: `shown_as_plain_text`, `rendered_as_markdown_or_html`, `executed_as_code`, `passed_to_tools`, `sent_to_other_systems` |
| `capabilities` | set (`capability`) | agent, tool, mcp_server | `shell_exec`, `code_exec`, `file_read`, `file_write`, `network_request`, `send_message`, `database_read`, `database_write`, `payment_or_transaction`, `browser_control`, `credential_access`, `configuration_change`, `memory_write` |
| `effective_capabilities` | set (`capability`), derived | agent | See above |
| `has_persistent_memory` | bool | agent | Keeps memory across sessions |
| `credential_access` | enum | agent | `none`, `scoped`, `broad` |
| `can_change_own_configuration` | bool | agent | Can alter its own instructions, tools or settings |
| `audience` | enum | application | `internal_users`, `customers`, `anonymous_public` |
| `model_kind` | enum | model | `generative_text`, `generative_multimodal`, `predictive`, `embedding` |
| `weights_source` | enum | model | `trained_in_house`, `fine_tuned_in_house`, `public_model_hub`, `vendor_api_only` |
| `artifact_format` | enum | model | `safetensors`, `pickle_based`, `onnx`, `gguf`, `other`, `not_applicable` |
| `inference_api_exposure` | enum | model | `none`, `internal`, `authenticated_external`, `public` |
| `returns_confidence_scores` | bool | model | Returns scores or probabilities to callers |
| `learns_from_production_data` | bool | model | Retrained or fine-tuned on data collected in use |
| `origins` | set | dataset | `internal`, `public_web`, `third_party_licensed`, `user_contributed`, `synthetic` |
| `used_for` | set | dataset | `training`, `fine_tuning`, `evaluation`, `retrieval` |
| `provenance_verified` | bool | dataset | Source and integrity checked (checksums, signed manifests) |
| `write_access` | enum | dataset, knowledge_base | Who can change the content: `restricted`, `broad` |
| `requires_human_approval` | bool | tool | Each call needs a person to approve |
| `sandboxed` | bool | tool | Runs isolated from the host and network |
| `transport` | enum | mcp_server | `stdio`, `streamable_http`, `sse` |
| `authentication` | enum | mcp_server | `none`, `static_secret`, `oauth` |
| `tool_definitions_pinned` | bool | mcp_server | Tool descriptions are reviewed and pinned, so the server cannot change them silently |
| `content_sources` | set | knowledge_base | `internal_curated`, `user_uploads`, `public_web`, `third_party_feeds`, `email_or_chat` |
| `retrieval_access_control` | bool | knowledge_base | Enforces each user's permissions when retrieving |

## Consequences

Good:
- One vocabulary file is the contract between rules, inventory, API, scanners and discovery. A misspelt attribute fails validation instead of silently never matching.
- Plain-language labels and questions in the same file mean the Curator, not a developer, controls how questions are asked.
- Provenance on every value lets a finding say "because the MCP config scanner found shell access on 2026-12-03", which is stronger evidence than "because someone said so".

Bad:
- New situations need a new attribute before a rule can express them, which is a signed vocabulary change.
- `set` versus "missing" is a subtle difference ("no capabilities" versus "not answered") that the inventory form must make obvious.
- Missing links cannot be detected: if a customer forgets to link a tool, the engine cannot know. The agent's own `capabilities` answer is the safety net.

## Alternatives considered

- **Attributes as Rust enums**: compile-time safety for scanners, but every wording or value change becomes a code change outside the Curator's control, and the front end would need regeneration.
- **Free-form key-value attributes**: flexible, but rules would never be checkable and customers would invent their own names.
- **More asset types (pipeline, prompt, infrastructure)**: more precise, but more questions for customers before they get value. Can be added in a later vocabulary version.
- **Derive everything through links only (no own `capabilities` on agents)**: purer, but makes "the customer has not registered the tools yet" indistinguishable from "the agent has no tools".
