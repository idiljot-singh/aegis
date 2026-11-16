# ADR 0014: PostgreSQL as the only database, job queue and session store

## Status

Accepted 2026-11-16 after the phase 0 gate. Proposed 2026-11-16 (Architect, WP 0.2). The plan lists PostgreSQL and object storage and no other stateful service, but does not say where jobs, sessions and schedules live. This record makes that explicit. The job table design is completed in WP 4.1.

## Context

The worker runs scheduled and background jobs (feed ingestion, alerts, re-assessment after an upgrade, risk-acceptance expiry). The API keeps sessions. Many products add Redis or a message broker for these. Every extra service is one more thing for a self-hosted customer to install, secure, back up and upgrade.

## Decision

In plain words: PostgreSQL holds everything that must survive a restart: data, sessions, the job queue and scheduling locks. Files go to object storage. There is no Redis, no message broker and no separate scheduler.

Technical detail:
- **Jobs**: a system table `jobs` (ADR 0004: not visible to `aegis_app` directly) with `id`, `tenant_id` (NULL for global jobs), `kind`, `payload` (JSON, size-capped), `run_after`, `attempts`, `max_attempts`, `locked_by`, `locked_until`, `last_error` (truncated), `created_at`. Code enqueues through `aegis_enqueue_job`, which takes `tenant_id` from the current tenant setting rather than from its arguments, so one tenant's transaction cannot create work for another tenant. Workers claim with `aegis_claim_job`, which uses `SELECT ... FOR UPDATE SKIP LOCKED` so several workers never take the same job. Failed jobs retry with exponential back-off up to `max_attempts`, then stay in a failed state for operators. Locks expire, so a crashed worker's job is picked up again; jobs must therefore be safe to run twice (idempotent).
- **Schedules**: the worker holds a fixed, code-defined schedule (for example "fetch feeds every hour"). Before enqueuing a scheduled job it takes `pg_try_advisory_xact_lock(<job kind key>)`, so with several worker replicas only one enqueues it.
- **Sessions and login attempts**: tables (ADR 0005). Expired rows are deleted by a scheduled job.
- **Rate limits**: kept in memory per API or MCP process for now. With several replicas the effective limit is the per-replica limit times the replica count; WP 8.1 revisits this if it matters.
- **Caching**: none until a measurement shows a need. The ATLAS release and rule set are compiled into the binaries and parsed once at start-up.
- The job queue is hand-written (a table and two functions). A queue library is not added unless phase 4 finds a need this does not cover.

## Consequences

Good:
- The self-hosted bundle is PostgreSQL, object storage and AEGIS. Backups are one database dump plus the bucket.
- Jobs are created in the same transaction as the data that triggers them, so a job is never lost or created for a change that rolled back.

Bad:
- PostgreSQL carries more load. At very high job volumes a dedicated queue would be faster; AEGIS's job volume (feeds hourly, re-assessments on change) is far below that.
- In-memory rate limits are approximate across replicas.

## Alternatives considered

- **Redis for sessions, rate limits and queues**: fast and common, but one more service for every self-hosted customer.
- **A message broker (RabbitMQ, NATS, Kafka)**: built for high-volume event streams AEGIS does not have.
- **A Rust job-queue library on PostgreSQL**: less code to write, but another dependency with its own schema; the hand-written version is small. Revisit in WP 4.1.
- **Operating-system cron calling the CLI**: simple, but does not work the same way in containers and Kubernetes, and is hard to observe.
