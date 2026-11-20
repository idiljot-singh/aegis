ALTER TABLE assessments
  ADD COLUMN control_states jsonb NOT NULL DEFAULT '{}'::jsonb
    CHECK (jsonb_typeof(control_states) = 'object' AND octet_length(control_states::text) <= 16384);
ALTER TABLE assessments DROP CONSTRAINT assessments_trigger_check;
ALTER TABLE assessments ADD CONSTRAINT assessments_trigger_check
  CHECK (trigger IN ('manual','api','control_change'));

CREATE TABLE assessment_techniques (
  tenant_id     uuid NOT NULL DEFAULT aegis_current_tenant() REFERENCES tenants (id),
  assessment_id uuid NOT NULL,
  asset_id      uuid NOT NULL,
  technique_id  text NOT NULL CHECK (technique_id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  family        text NOT NULL CHECK (family ~ '^AML\.T[0-9]{4}$'),
  status        text NOT NULL CHECK (status IN ('applies','undetermined')),
  severity      text NOT NULL CHECK (severity IN ('info','low','medium','high','critical')),
  inherent      int  NOT NULL CHECK (inherent BETWEEN 1 AND 60),
  f             int  NOT NULL CHECK (f IN (1, 2, 4)),
  residual      int  NOT NULL CHECK (residual BETWEEN 1 AND 60),
  counted       boolean NOT NULL,
  d_assumed     boolean NOT NULL,
  atlas_release text NOT NULL,
  PRIMARY KEY (tenant_id, assessment_id, technique_id),
  FOREIGN KEY (tenant_id, assessment_id) REFERENCES assessments (tenant_id, id),
  FOREIGN KEY (tenant_id, asset_id)      REFERENCES assets (tenant_id, id),
  FOREIGN KEY (atlas_release, technique_id) REFERENCES atlas_techniques (release, id)
);
CREATE INDEX assessment_techniques_by_technique ON assessment_techniques (tenant_id, technique_id);
CREATE INDEX assessment_techniques_by_asset     ON assessment_techniques (tenant_id, asset_id);
CREATE TRIGGER assessment_techniques_append_only BEFORE UPDATE OR DELETE ON assessment_techniques
  FOR EACH ROW EXECUTE FUNCTION aegis_reject_change();
CREATE TRIGGER assessment_techniques_no_truncate BEFORE TRUNCATE ON assessment_techniques
  FOR EACH STATEMENT EXECUTE FUNCTION aegis_reject_change();
ALTER TABLE assessment_techniques ENABLE ROW LEVEL SECURITY;
ALTER TABLE assessment_techniques FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON assessment_techniques
  USING (tenant_id = aegis_current_tenant()) WITH CHECK (tenant_id = aegis_current_tenant());
GRANT SELECT, INSERT ON assessment_techniques TO aegis_app;

-- Backfill from phase 1 assessments (runs as aegis_owner, which bypasses RLS).
INSERT INTO assessment_techniques (tenant_id, assessment_id, asset_id, technique_id, family, status, severity,
                                   inherent, f, residual, counted, d_assumed, atlas_release)
SELECT a.tenant_id, a.id, a.asset_id, t->>'technique_id', t->'score'->>'family', t->>'status', t->>'severity',
       (t->'score'->>'inherent')::int, (t->'score'->>'f')::int, (t->'score'->>'residual')::int,
       (t->'score'->>'counted')::boolean, (t->'score'->>'d_assumed')::boolean, a.atlas_release
FROM assessments a CROSS JOIN LATERAL jsonb_array_elements(a.output->'techniques') AS t;

-- NULL on rows written before phase 2 means "not recorded"; run_assessment always fills them.
ALTER TABLE assessment_snapshots
  ADD COLUMN blockers                int NULL CHECK (blockers >= 0),
  ADD COLUMN controls_relevant       int NULL CHECK (controls_relevant >= 0),
  ADD COLUMN controls_implemented    int NULL CHECK (controls_implemented >= 0),
  ADD COLUMN controls_verified       int NULL CHECK (controls_verified >= 0),
  ADD COLUMN controls_not_applicable int NULL CHECK (controls_not_applicable >= 0),
  ADD COLUMN acceptances_active      int NULL CHECK (acceptances_active >= 0);
