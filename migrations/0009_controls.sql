ALTER TABLE tenants
  ADD COLUMN fact_review_days        int NOT NULL DEFAULT 180 CHECK (fact_review_days BETWEEN 30 AND 730),
  ADD COLUMN verification_valid_days int NOT NULL DEFAULT 365 CHECK (verification_valid_days BETWEEN 30 AND 730);
GRANT UPDATE (fact_review_days, verification_valid_days) ON tenants TO aegis_app;

ALTER TABLE asset_attributes
  ADD COLUMN confirmed_at         timestamptz NULL,
  ADD COLUMN confirmed_by_user_id uuid NULL;          -- provenance only, no foreign key (as set_by_user_id)

CREATE TABLE controls (
  id                        uuid PRIMARY KEY,
  tenant_id                 uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id                  uuid NOT NULL,
  mitigation_id             text NOT NULL CHECK (mitigation_id ~ '^AML\.M[0-9]{4}$'),
  status                    text NOT NULL DEFAULT 'open'
                              CHECK (status IN ('open','in_progress','implemented','verified','not_applicable')),
  relevant                  boolean NOT NULL DEFAULT true,
  owner_user_id             uuid NULL,
  due_on                    date NULL,
  note                      text NOT NULL DEFAULT '' CHECK (char_length(note) <= 2000),
  implemented_at            timestamptz NULL,
  implemented_by_user_id    uuid NULL,      -- NULL when a token set it
  verified_at               timestamptz NULL,
  verified_by_user_id       uuid NULL,
  status_changed_at         timestamptz NOT NULL DEFAULT now(),
  status_changed_by_user_id uuid NULL,
  created_at                timestamptz NOT NULL DEFAULT now(),
  updated_at                timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, asset_id, mitigation_id),
  FOREIGN KEY (tenant_id, asset_id)      REFERENCES assets (tenant_id, id),
  FOREIGN KEY (tenant_id, owner_user_id) REFERENCES users (tenant_id, id) ON DELETE SET NULL (owner_user_id),
  CHECK (status NOT IN ('implemented','verified') OR implemented_at IS NOT NULL),
  CHECK (status <> 'verified' OR (verified_at IS NOT NULL AND verified_by_user_id IS NOT NULL
                                  AND verified_by_user_id IS DISTINCT FROM implemented_by_user_id)),
  CHECK (status <> 'not_applicable' OR char_length(note) >= 20)
);
CREATE INDEX controls_by_asset  ON controls (tenant_id, asset_id);
CREATE INDEX controls_by_status ON controls (tenant_id, status, due_on);
CREATE INDEX controls_by_mitigation ON controls (tenant_id, mitigation_id);

CREATE TABLE evidence (
  id                   uuid PRIMARY KEY,
  tenant_id            uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  control_id           uuid NOT NULL,
  kind                 text NOT NULL CHECK (kind IN ('file','link')),
  title                text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
  url                  text NULL CHECK (url ~ '^https://' AND char_length(url) <= 2048),
  file_name            text NULL CHECK (char_length(file_name) BETWEEN 1 AND 255),
  content_type         text NULL CHECK (content_type IN ('application/pdf','image/png','image/jpeg',
                         'text/plain','text/csv','application/json','text/markdown')),
  size_bytes           int  NULL CHECK (size_bytes BETWEEN 1 AND 10485760),
  sha256               bytea NULL CHECK (octet_length(sha256) = 32),
  created_at           timestamptz NOT NULL DEFAULT now(),
  created_by_user_id   uuid NULL,
  created_by_token_id  uuid NULL,
  withdrawn_at         timestamptz NULL,
  withdrawn_by_user_id uuid NULL,
  withdraw_reason      text NULL CHECK (char_length(withdraw_reason) BETWEEN 10 AND 500),
  purged_at            timestamptz NULL,
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, control_id) REFERENCES controls (tenant_id, id),
  CHECK ((kind = 'link' AND url IS NOT NULL AND file_name IS NULL AND content_type IS NULL
          AND size_bytes IS NULL AND sha256 IS NULL)
      OR (kind = 'file' AND url IS NULL AND file_name IS NOT NULL AND content_type IS NOT NULL
          AND size_bytes IS NOT NULL AND sha256 IS NOT NULL)),
  CHECK ((withdrawn_at IS NULL) = (withdraw_reason IS NULL)),
  CHECK (purged_at IS NULL OR (withdrawn_at IS NOT NULL AND kind = 'file'))
);
CREATE INDEX evidence_by_control ON evidence (tenant_id, control_id, created_at);

CREATE TABLE evidence_blobs (
  tenant_id   uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  evidence_id uuid NOT NULL,
  key_id      text NOT NULL CHECK (key_id ~ '^[a-z0-9-]{1,32}$'),
  nonce       bytea NOT NULL CHECK (octet_length(nonce) = 12),
  ciphertext  bytea NOT NULL CHECK (octet_length(ciphertext) BETWEEN 17 AND 10485776),   -- plaintext + 16-byte tag
  PRIMARY KEY (tenant_id, evidence_id),
  FOREIGN KEY (tenant_id, evidence_id) REFERENCES evidence (tenant_id, id)
);

CREATE TABLE risk_acceptances (
  id                   uuid PRIMARY KEY,
  tenant_id            uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id             uuid NOT NULL,
  technique_id         text NOT NULL CHECK (technique_id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  reason               text NOT NULL CHECK (char_length(reason) BETWEEN 20 AND 2000),
  expires_on           date NOT NULL,
  status               text NOT NULL DEFAULT 'requested'
                         CHECK (status IN ('requested','approved','rejected','revoked')),
  requested_by_user_id uuid NOT NULL,     -- provenance only, no foreign key
  requested_at         timestamptz NOT NULL DEFAULT now(),
  decided_by_user_id   uuid NULL,
  decided_at           timestamptz NULL,
  decision_note        text NULL CHECK (char_length(decision_note) <= 2000),
  revoked_by_user_id   uuid NULL,
  revoked_at           timestamptz NULL,
  revoke_note          text NULL CHECK (char_length(revoke_note) <= 2000),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id) REFERENCES assets (tenant_id, id),
  CHECK (expires_on >  (requested_at AT TIME ZONE 'UTC')::date
     AND expires_on <= (requested_at AT TIME ZONE 'UTC')::date + 365),
  CHECK (decided_by_user_id IS NULL OR decided_by_user_id <> requested_by_user_id),
  CHECK (status <> 'requested' OR (decided_at IS NULL AND revoked_at IS NULL)),
  CHECK (status NOT IN ('approved','rejected') OR (decided_at IS NOT NULL AND decided_by_user_id IS NOT NULL)),
  CHECK (status <> 'revoked' OR (revoked_at IS NOT NULL AND revoked_by_user_id IS NOT NULL))
);
CREATE UNIQUE INDEX risk_acceptances_one_request ON risk_acceptances (tenant_id, asset_id, technique_id)
  WHERE status = 'requested';
CREATE INDEX risk_acceptances_by_target ON risk_acceptances (tenant_id, asset_id, technique_id);
CREATE INDEX risk_acceptances_by_expiry ON risk_acceptances (tenant_id, status, expires_on);

DO $$ DECLARE t text; BEGIN
  FOREACH t IN ARRAY ARRAY['controls','evidence','evidence_blobs','risk_acceptances'] LOOP
    EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
    EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', t);
    EXECUTE format('CREATE POLICY tenant_isolation ON %I USING (tenant_id = aegis_current_tenant())
                    WITH CHECK (tenant_id = aegis_current_tenant())', t);
  END LOOP;
END $$;

GRANT SELECT, INSERT, UPDATE (status, relevant, owner_user_id, due_on, note, implemented_at, implemented_by_user_id,
  verified_at, verified_by_user_id, status_changed_at, status_changed_by_user_id, updated_at) ON controls TO aegis_app;
GRANT SELECT, INSERT, UPDATE (withdrawn_at, withdrawn_by_user_id, withdraw_reason, purged_at) ON evidence TO aegis_app;
GRANT SELECT, INSERT, DELETE ON evidence_blobs TO aegis_app;
GRANT SELECT, INSERT, UPDATE (status, decided_by_user_id, decided_at, decision_note, revoked_by_user_id,
  revoked_at, revoke_note) ON risk_acceptances TO aegis_app;
