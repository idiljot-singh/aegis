-- 0013_imports: config import review queue (phase 2b handoff, Part D; ADR 0031). Runs as aegis_owner.
-- A run records the file's name, size and SHA-256, never its bytes.

CREATE TABLE import_runs (
  id            uuid PRIMARY KEY,
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  kind          text NOT NULL CHECK (kind IN ('mcp_config','tools_list','oauth_scopes')),
  file_name     text NOT NULL CHECK (char_length(file_name) BETWEEN 1 AND 120),
  file_sha256   text NOT NULL CHECK (file_sha256 ~ '^[0-9a-f]{64}$'),
  file_size     integer NOT NULL CHECK (file_size BETWEEN 1 AND 1048576),
  target_asset_id uuid NULL,
  notes         jsonb NOT NULL DEFAULT '[]',
  created_by_user_id  uuid NULL,
  created_by_token_id uuid NULL,
  created_at    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, target_asset_id) REFERENCES assets (tenant_id, id)
);
CREATE INDEX import_runs_newest ON import_runs (tenant_id, created_at DESC, id DESC);

CREATE TABLE import_proposals (
  id          uuid PRIMARY KEY,
  tenant_id   uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  run_id      uuid NOT NULL,
  seq         integer NOT NULL,
  op          text NOT NULL CHECK (op IN ('create_asset','set_attribute','add_link')),
  payload     jsonb NOT NULL CHECK (octet_length(payload::text) <= 16384),
  parent_id   uuid NULL,
  matched_asset_id uuid NULL,
  notes       jsonb NOT NULL DEFAULT '[]',
  status      text NOT NULL DEFAULT 'new' CHECK (status IN ('new','confirmed','ignored')),
  decided_by_user_id uuid NULL,
  decided_at  timestamptz NULL,
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, run_id, seq),
  FOREIGN KEY (tenant_id, run_id) REFERENCES import_runs (tenant_id, id) ON DELETE CASCADE
);

ALTER TABLE import_runs ENABLE ROW LEVEL SECURITY;
ALTER TABLE import_runs FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON import_runs
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE import_proposals ENABLE ROW LEVEL SECURITY;
ALTER TABLE import_proposals FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON import_proposals
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

GRANT SELECT, INSERT, DELETE ON import_runs TO aegis_app;
GRANT SELECT, INSERT, UPDATE (status, matched_asset_id, decided_by_user_id, decided_at) ON import_proposals TO aegis_app;
