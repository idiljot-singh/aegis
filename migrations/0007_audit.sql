-- 0007_audit: append-only audit log (B6)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE audit_log (
  id          uuid PRIMARY KEY,
  tenant_id   uuid NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  occurred_at timestamptz NOT NULL DEFAULT now(),
  actor_type  text NOT NULL CHECK (actor_type IN ('user','api_token','system','scim')),
  actor_id    uuid NULL,
  token_id    uuid NULL,
  action      text NOT NULL CHECK (action ~ '^[a-z_]+\.[a-z_]+$'),
  target_type text NULL CHECK (char_length(target_type) <= 50),
  target_id   text NULL CHECK (char_length(target_id) <= 100),
  outcome     text NOT NULL CHECK (outcome IN ('success','denied','failed')),
  request_id  uuid NULL,
  ip          inet NULL,
  user_agent  text NULL CHECK (char_length(user_agent) <= 200),
  details     jsonb NOT NULL DEFAULT '{}' CHECK (octet_length(details::text) <= 16384),
  UNIQUE (tenant_id, id),
  CHECK (tenant_id IS NOT NULL OR action = 'auth.login_denied')     -- ADR 0018
);
CREATE INDEX audit_log_by_time   ON audit_log (tenant_id, occurred_at DESC, id DESC);
CREATE INDEX audit_log_by_target ON audit_log (tenant_id, target_type, target_id);

-- Append-only, for every role including the owner (an owner-run retention procedure in WP 8.1 disables the trigger explicitly).
CREATE TRIGGER audit_log_append_only BEFORE UPDATE OR DELETE ON audit_log
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER audit_log_no_truncate BEFORE TRUNCATE ON audit_log
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();

-- Row-level security (B7).
ALTER TABLE audit_log ENABLE ROW LEVEL SECURITY;
ALTER TABLE audit_log FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON audit_log
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

-- Grants (B2).
GRANT SELECT, INSERT ON audit_log TO aegis_app;
