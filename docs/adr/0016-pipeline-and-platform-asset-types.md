# ADR 0016: Two more asset types, pipeline and ML platform

## Status

Accepted 2026-11-16 (orchestrator, on the owner's instruction to find what the asset list was missing). Amends the "Asset types" and "Links" sections of [ADR 0009](0009-asset-model-and-vocabulary.md); everything else in ADR 0009 stands.

## Context

ADR 0009 listed seven asset types and left out training pipelines and ML platforms, saying their risks could be recorded as attributes of the model and dataset. Checking the pinned ATLAS release 2026.10 shows that this hides real attack surface. ATLAS names these as places attackers target in their own right: "Exploit Automated Artifact Processing Pipeline", "AI Artifact Repository", "Model Repository", "Container Registry", "AI Development Workspaces", "Code Repositories", "Publish Poisoned AI Artifacts" and "Unsafe AI Artifacts". A model's attributes cannot say "the registry it is pulled from lets anyone push" or "the pipeline that builds it runs code from pull requests", because one registry or pipeline serves many models and has its own owner, access rules and controls.

Other candidates were checked and stay out, because an existing type or attribute already covers them:

| Candidate | Covered by |
|---|---|
| Bought AI services (a vendor chatbot or copilot) | `application` or `agent` with `supplier` set to a third-party value |
| Coding assistants | `agent` |
| System prompts and prompt templates | Attribute of the agent or application |
| Agent memory | `has_persistent_memory` on the agent |
| Guardrails and filters | These are defences, tracked as controls in phase 2, not assets |
| Credentials and secrets | `credential_access` and capability values |
| Servers, GPUs, networks, sensors | Generic infrastructure, out of scope (ADR 0009) |

## Decision

In plain words: AEGIS gets two more kinds of asset. A *pipeline* is the automated process that trains, fine-tunes, tests, packages or deploys a model. An *ML platform* is a shared place where AI work and AI files live: a model or artifact registry, a container registry used for models, a notebook or development workspace, a feature store or an experiment tracker.

| Type | Meaning |
|---|---|
| `pipeline` | An automated process that trains, fine-tunes, evaluates, packages or deploys a model or builds a knowledge base |
| `ml_platform` | A shared service that stores or hosts AI artifacts or AI development work |

New links:

| Link type | From | To |
|---|---|---|
| `produces` | `pipeline` | `model`, `knowledge_base` |
| `consumes` | `pipeline` | `dataset`, `model` |
| `runs_on` | `pipeline` | `ml_platform` |
| `stored_in` | `model`, `dataset` | `ml_platform` |

The common attributes marked "all" in ADR 0009 apply to both types. The Curator defines the type-specific attributes in WP 1.2 with the first rule set, starting from these questions: who can start or change a pipeline, whether it runs code or files from outside the organisation, whether its dependencies are pinned, whether it holds deployment credentials; what kind of platform it is, who can publish to it, whether artifacts are signed or scanned before use, and whether it is reachable from the internet.

## Consequences

Good:
- Supply-chain techniques can be mapped to the thing that is actually exposed, and one finding on a registry covers every model stored in it.
- Controls such as "scan model files before loading" attach to the platform that enforces them.

Bad:
- Nine types instead of seven means more questions. Small organisations that only buy AI services will register none of these, so both types must be optional in onboarding.
- Four more link types for customers to keep correct. A missing link cannot be detected (same limit as ADR 0009).

## Alternatives considered

- **Keep them as attributes of the model and dataset** (ADR 0009): fewer questions, but the same fact would be repeated on every model and could not carry its own owner or controls.
- **One combined type**: simpler, but a process and a storage place fail differently and need different questions.
- **Separate types for registry, workspace and feature store**: more precise, but too many near-identical types. A `platform_kind` attribute does the same job.
