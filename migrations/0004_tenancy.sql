-- 0004_tenancy: tenants, users, invitations, sessions, API tokens (B5)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE tenants (
  id         uuid PRIMARY KEY,
  name       text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE users (
  id            uuid PRIMARY KEY,
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  oidc_issuer   text NOT NULL CHECK (char_length(oidc_issuer) BETWEEN 1 AND 2048),
  oidc_subject  text NOT NULL CHECK (char_length(oidc_subject) BETWEEN 1 AND 255),
  email         text NOT NULL CHECK (char_length(email) BETWEEN 3 AND 320),
  display_name  text NOT NULL DEFAULT '' CHECK (char_length(display_name) <= 200),
  role          text NOT NULL CHECK (role IN ('admin', 'security_analyst', 'developer', 'auditor')),
  created_at    timestamptz NOT NULL DEFAULT now(),
  updated_at    timestamptz NOT NULL DEFAULT now(),
  last_login_at timestamptz NULL,
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, oidc_issuer, oidc_subject)
);
CREATE INDEX users_subject ON users (oidc_issuer, oidc_subject);      -- for aegis_memberships_for_subject
CREATE INDEX users_tenant_role ON users (tenant_id, role);

CREATE TABLE invitations (
  id               uuid PRIMARY KEY,
  tenant_id        uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  email            text NOT NULL CHECK (char_length(email) BETWEEN 3 AND 320),
  role             text NOT NULL CHECK (role IN ('admin', 'security_analyst', 'developer', 'auditor')),
  invited_by       uuid NULL,                                -- NULL when created by aegis-cli
  created_at       timestamptz NOT NULL DEFAULT now(),
  expires_at       timestamptz NOT NULL,
  accepted_at      timestamptz NULL,
  accepted_user_id uuid NULL,
  revoked_at       timestamptz NULL,
  UNIQUE (tenant_id, id),
  CHECK (expires_at > created_at AND expires_at <= created_at + interval '30 days'),
  CHECK (NOT (accepted_at IS NOT NULL AND revoked_at IS NOT NULL)),
  FOREIGN KEY (tenant_id, invited_by)       REFERENCES users (tenant_id, id) ON DELETE SET NULL (invited_by),
  FOREIGN KEY (tenant_id, accepted_user_id) REFERENCES users (tenant_id, id) ON DELETE SET NULL (accepted_user_id)
);
CREATE UNIQUE INDEX invitations_one_open ON invitations (tenant_id, lower(email))
  WHERE accepted_at IS NULL AND revoked_at IS NULL;
CREATE INDEX invitations_open_by_email ON invitations (lower(email))
  WHERE accepted_at IS NULL AND revoked_at IS NULL;                   -- for aegis_accept_invitations

CREATE TABLE sessions (
  id              uuid PRIMARY KEY,
  tenant_id       uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  user_id         uuid NOT NULL,
  token_hash      bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),  -- SHA-256 of the cookie value
  csrf_token      text NOT NULL CHECK (char_length(csrf_token) = 43),
  created_at      timestamptz NOT NULL DEFAULT now(),
  last_seen_at    timestamptz NOT NULL DEFAULT now(),
  idle_expires_at timestamptz NOT NULL,
  expires_at      timestamptz NOT NULL,
  ip              inet NULL,
  user_agent      text NULL CHECK (char_length(user_agent) <= 200),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, user_id) REFERENCES users (tenant_id, id) ON DELETE CASCADE
);
CREATE INDEX sessions_tenant_user ON sessions (tenant_id, user_id);
CREATE INDEX sessions_expiry ON sessions (expires_at);

CREATE TABLE api_tokens (
  id             uuid PRIMARY KEY,
  tenant_id      uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  user_id        uuid NOT NULL,
  name           text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 100),
  token_hash     bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),   -- SHA-256 of the full token string
  display_prefix text NOT NULL CHECK (char_length(display_prefix) = 8),
  scopes         text[] NOT NULL CHECK (
                   cardinality(scopes) BETWEEN 1 AND 11
                   AND scopes <@ ARRAY['atlas:read','assets:read','assets:write','assessments:read',
                     'assessments:run','controls:read','controls:write','intel:read','scans:import',
                     'reports:export','audit:read']::text[]),
  created_at     timestamptz NOT NULL DEFAULT now(),
  expires_at     timestamptz NOT NULL,
  last_used_at   timestamptz NULL,
  revoked_at     timestamptz NULL,
  revoked_by     uuid NULL,
  UNIQUE (tenant_id, id),
  CHECK (expires_at > created_at AND expires_at <= created_at + interval '365 days'),
  FOREIGN KEY (tenant_id, user_id)    REFERENCES users (tenant_id, id) ON DELETE CASCADE,
  FOREIGN KEY (tenant_id, revoked_by) REFERENCES users (tenant_id, id) ON DELETE SET NULL (revoked_by)
);
CREATE INDEX api_tokens_tenant_user ON api_tokens (tenant_id, user_id);

-- Row-level security (B7).
ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tenants
  USING (id = aegis_current_tenant())
  WITH CHECK (id = aegis_current_tenant());

ALTER TABLE users ENABLE ROW LEVEL SECURITY;
ALTER TABLE users FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON users
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE invitations ENABLE ROW LEVEL SECURITY;
ALTER TABLE invitations FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON invitations
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE sessions ENABLE ROW LEVEL SECURITY;
ALTER TABLE sessions FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sessions
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE api_tokens ENABLE ROW LEVEL SECURITY;
ALTER TABLE api_tokens FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON api_tokens
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

-- Grants (B2).
GRANT SELECT, UPDATE (name, updated_at) ON tenants TO aegis_app;
GRANT SELECT, DELETE, UPDATE (email, display_name, role, last_login_at, updated_at) ON users TO aegis_app;
GRANT SELECT, INSERT, UPDATE (revoked_at) ON invitations TO aegis_app;
GRANT SELECT, INSERT, DELETE, UPDATE (last_seen_at, idle_expires_at) ON sessions TO aegis_app;
GRANT SELECT, INSERT, UPDATE (last_used_at, revoked_at, revoked_by) ON api_tokens TO aegis_app;
