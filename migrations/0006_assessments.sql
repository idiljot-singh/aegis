-- 0006_assessments: assessments, findings, snapshots (B6)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE assessments (
  id                    uuid PRIMARY KEY,
  tenant_id             uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  asset_id              uuid NOT NULL,
  trigger               text NOT NULL CHECK (trigger IN ('manual','api')),   -- 'mcp' (phase 3), 'content_upgrade' (worker) added later
  requested_by_user_id  uuid NULL,
  requested_by_token_id uuid NULL,
  created_at            timestamptz NOT NULL DEFAULT now(),
  engine_version        text NOT NULL,
  scoring_version       int  NOT NULL,
  rule_bundle_sha256    bytea NOT NULL REFERENCES rule_sets (bundle_sha256),
  rules_signed          boolean NOT NULL,
  atlas_release         text NOT NULL REFERENCES atlas_versions (release),
  vocabulary_version    int  NOT NULL,
  input_graph           jsonb NOT NULL,      -- AssetGraphInput (A5)
  input_sha256          bytea NOT NULL CHECK (octet_length(input_sha256) = 32),
  output                jsonb NOT NULL,      -- Assessment (A8)
  output_sha256         bytea NOT NULL CHECK (octet_length(output_sha256) = 32),
  applies_count         int  NOT NULL CHECK (applies_count >= 0),
  undetermined_count    int  NOT NULL CHECK (undetermined_count >= 0),
  score                 int  NOT NULL CHECK (score >= 0),
  potential_score       int  NOT NULL CHECK (potential_score >= 0),
  rating                text NOT NULL CHECK (rating IN ('critical','high','medium','low','none')),
  potential_rating      text NOT NULL CHECK (potential_rating IN ('critical','high','medium','low','none')),
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id) REFERENCES assets (tenant_id, id)
);
CREATE INDEX assessments_by_asset ON assessments (tenant_id, asset_id, created_at DESC, id DESC);

CREATE TABLE assessment_findings (
  tenant_id          uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  assessment_id      uuid NOT NULL,
  asset_id           uuid NOT NULL,
  technique_id       text NOT NULL CHECK (technique_id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  rule_id            text NOT NULL CHECK (rule_id ~ '^R-[0-9]{4}$'),
  status             text NOT NULL CHECK (status IN ('applies','undetermined')),
  severity           text NOT NULL CHECK (severity IN ('info','low','medium','high','critical')),
  atlas_release      text NOT NULL,
  missing_attributes text[] NOT NULL DEFAULT '{}',
  PRIMARY KEY (tenant_id, assessment_id, technique_id, rule_id),
  FOREIGN KEY (tenant_id, assessment_id) REFERENCES assessments (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id)      REFERENCES assets (tenant_id, id),
  FOREIGN KEY (atlas_release, technique_id) REFERENCES atlas_techniques (release, id)
);
CREATE INDEX assessment_findings_by_technique ON assessment_findings (tenant_id, technique_id);

CREATE TABLE assessment_snapshots (
  id                     uuid PRIMARY KEY,
  tenant_id              uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  created_at             timestamptz NOT NULL DEFAULT now(),
  assessment_id          uuid NOT NULL,      -- the run that produced this snapshot
  reason                 text NOT NULL CHECK (reason IN ('assessment')),   -- 'content_upgrade' added with the worker
  rule_bundle_sha256     bytea NOT NULL REFERENCES rule_sets (bundle_sha256),
  atlas_release          text NOT NULL REFERENCES atlas_versions (release),
  scoring_version        int  NOT NULL,
  assets_total           int  NOT NULL,      -- live assets
  assets_assessed        int  NOT NULL,      -- live assets with at least one assessment
  assets_on_old_rules    int  NOT NULL,      -- latest assessment used another rule bundle
  score_total            int  NOT NULL,      -- sum of latest scores of live assets
  potential_score_total  int  NOT NULL,
  rating_counts          jsonb NOT NULL,     -- {"critical":n,"high":n,"medium":n,"low":n,"none":n}
  technique_counts       jsonb NOT NULL,     -- {"AML.T0051":{"applies":n,"undetermined":m}, ...} keys ascending
  UNIQUE (tenant_id, id),
  FOREIGN KEY (tenant_id, assessment_id) REFERENCES assessments (tenant_id, id)
);
CREATE INDEX assessment_snapshots_by_time ON assessment_snapshots (tenant_id, created_at DESC, id DESC);


-- Append-only for every role, including the owner (B6).
CREATE TRIGGER assessments_append_only BEFORE UPDATE OR DELETE ON assessments
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessments_no_truncate BEFORE TRUNCATE ON assessments
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessment_findings_append_only BEFORE UPDATE OR DELETE ON assessment_findings
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessment_findings_no_truncate BEFORE TRUNCATE ON assessment_findings
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessment_snapshots_append_only BEFORE UPDATE OR DELETE ON assessment_snapshots
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessment_snapshots_no_truncate BEFORE TRUNCATE ON assessment_snapshots
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();

-- Row-level security (B7).
ALTER TABLE assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessments FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON assessments
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE assessment_findings ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessment_findings FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON assessment_findings
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

ALTER TABLE assessment_snapshots ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessment_snapshots FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON assessment_snapshots
  USING (tenant_id = aegis_current_tenant())
  WITH CHECK (tenant_id = aegis_current_tenant());

-- Grants (B2).
GRANT SELECT, INSERT ON assessments, assessment_findings, assessment_snapshots TO aegis_app;
