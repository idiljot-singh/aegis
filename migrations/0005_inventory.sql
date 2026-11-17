-- 0005_inventory: assets, attributes, links (B6)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE assets (
  id            uuid PRIMARY KEY,
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  type          text NOT NULL CHECK (type IN ('agent','application','model','dataset','tool',
                  'mcp_server','knowledge_base','pipeline','ml_platform')),
  name          text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
  description   text NOT NULL DEFAULT '' CHECK (char_length(description) <= 5000),
  owner_user_id uuid NULL,
  tags          text[] NOT NULL DEFAULT '{}' CHECK (aegis_text_array_ok(tags, 20, 50)),
  origin        text NOT NULL CHECK (origin IN ('manual','api','mcp','scan','discovery')),
  created_at    timestamptz NOT NULL DEFAULT now(),
  updated_at    timestamptz NOT NULL DEFAULT now(),
  deleted_at    timestamptz NULL,
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, owner_user_id) REFERENCES users (tenant_id, id) ON DELETE SET NULL (owner_user_id)
);
CREATE INDEX assets_live ON assets (tenant_id, type, id) WHERE deleted_at IS NULL;
CREATE INDEX assets_live_name ON assets (tenant_id, lower(name)) WHERE deleted_at IS NULL;

CREATE TABLE asset_attributes (
  tenant_id       uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id        uuid NOT NULL,
  name            text NOT NULL CHECK (name ~ '^[a-z][a-z0-9_]{0,63}$'),
  value           jsonb NOT NULL CHECK (jsonb_typeof(value) IN ('boolean','string','array','number')
                                        AND octet_length(value::text) <= 4096),
  source          text NOT NULL CHECK (source IN ('manual','scan','discovery','import','mcp','api')),
  source_ref      text NULL CHECK (char_length(source_ref) <= 200),
  set_by_user_id  uuid NULL,      -- provenance only, no foreign key: survives the user's removal
  set_by_token_id uuid NULL,
  set_at          timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, asset_id, name),
  FOREIGN KEY (tenant_id, asset_id) REFERENCES assets (tenant_id, id)
);

CREATE TABLE asset_links (
  id                  uuid PRIMARY KEY,
  tenant_id           uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  from_asset_id       uuid NOT NULL,
  rel                 text NOT NULL CHECK (rel IN ('uses','provides','trained_on','built_from',
                        'produces','consumes','runs_on','stored_in')),
  to_asset_id         uuid NOT NULL,
  created_at          timestamptz NOT NULL DEFAULT now(),
  created_by_user_id  uuid NULL,
  created_by_token_id uuid NULL,
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, from_asset_id, rel, to_asset_id),
  CHECK (from_asset_id <> to_asset_id),
  FOREIGN KEY (tenant_id, from_asset_id) REFERENCES assets (tenant_id, id),
  FOREIGN KEY (tenant_id, to_asset_id)   REFERENCES assets (tenant_id, id)
);
CREATE INDEX asset_links_to ON asset_links (tenant_id, to_asset_id);


-- Row-level security (B7).
ALTER TABLE assets ENABLE ROW LEVEL SECURITY;
ALTER TABLE assets FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON assets
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE asset_attributes ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_attributes FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON asset_attributes
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE asset_links ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_links FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON asset_links
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

-- Grants (B2).
GRANT SELECT, INSERT, UPDATE (name, description, owner_user_id, tags, updated_at, deleted_at) ON assets TO aegis_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON asset_attributes TO aegis_app;
GRANT SELECT, INSERT, DELETE ON asset_links TO aegis_app;
