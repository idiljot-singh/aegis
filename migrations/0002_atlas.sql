-- 0002_atlas: global ATLAS tables (B4)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE atlas_versions (
  release        text PRIMARY KEY CHECK (release ~ '^[0-9]{4}\.[0-9]{2}(\.[0-9]{1,3})?$'),
  format_version text NOT NULL,
  sha256         bytea NOT NULL UNIQUE CHECK (octet_length(sha256) = 32),
  modified       date NOT NULL,
  loaded_at      timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE atlas_tactics (
  release     text NOT NULL REFERENCES atlas_versions (release),
  id          text NOT NULL CHECK (id ~ '^AML\.TA[0-9]{4}$'),
  position    int  NOT NULL CHECK (position >= 1),
  name        text NOT NULL,
  description text NOT NULL,               -- untrusted ATLAS Markdown, verbatim
  refs        jsonb NOT NULL,              -- [{id, title, url}]
  created     date NOT NULL,
  modified    date NOT NULL,
  PRIMARY KEY (release, id),
  UNIQUE (release, position)
);

CREATE TABLE atlas_techniques (
  release     text NOT NULL REFERENCES atlas_versions (release),
  id          text NOT NULL CHECK (id ~ '^AML\.T[0-9]{4}(\.[0-9]{3})?$'),
  parent_id   text NULL,
  name        text NOT NULL,
  description text NOT NULL,
  refs        jsonb NOT NULL,
  maturity    text NOT NULL CHECK (maturity IN ('Feasible', 'Demonstrated', 'Realized')),
  platforms   text[] NOT NULL CHECK (cardinality(platforms) >= 1),
  tactic_ids  text[] NOT NULL CHECK (cardinality(tactic_ids) >= 1),   -- matrix order
  created     date NOT NULL,
  modified    date NOT NULL,
  PRIMARY KEY (release, id),
  FOREIGN KEY (release, parent_id) REFERENCES atlas_techniques (release, id)
);

CREATE TABLE atlas_mitigations (
  release          text NOT NULL REFERENCES atlas_versions (release),
  id               text NOT NULL CHECK (id ~ '^AML\.M[0-9]{4}$'),
  name             text NOT NULL,
  description      text NOT NULL,
  refs             jsonb NOT NULL,
  categories       text[] NOT NULL,
  lifecycle_phases text[] NOT NULL,
  created          date NOT NULL,
  modified         date NOT NULL,
  PRIMARY KEY (release, id)
);

CREATE TABLE atlas_mitigation_links (
  release       text NOT NULL,
  mitigation_id text NOT NULL,
  technique_id  text NOT NULL,
  description   text NOT NULL,
  PRIMARY KEY (release, mitigation_id, technique_id),
  FOREIGN KEY (release, mitigation_id) REFERENCES atlas_mitigations (release, id),
  FOREIGN KEY (release, technique_id)  REFERENCES atlas_techniques (release, id)
);
CREATE INDEX atlas_mitigation_links_by_technique ON atlas_mitigation_links (release, technique_id);

CREATE TABLE atlas_case_studies (
  release           text NOT NULL REFERENCES atlas_versions (release),
  id                text NOT NULL CHECK (id ~ '^AML\.CS[0-9]{4}$'),
  name              text NOT NULL,
  description       text NOT NULL,
  refs              jsonb NOT NULL,
  kind              text NOT NULL CHECK (kind IN ('Exercise', 'Incident')),
  target            text NOT NULL,
  actor             text NULL,
  reporter          text NULL,
  start_date        date NOT NULL,
  start_granularity text NOT NULL CHECK (start_granularity IN ('Year', 'Month', 'Day')),
  end_date          date NULL,
  end_granularity   text NULL CHECK (end_granularity IN ('Year', 'Month', 'Day')),
  procedure         jsonb NOT NULL,        -- [{step_id, technique_id, tactic_id, description, leads_to}] in file order
  technique_ids     text[] NOT NULL,       -- distinct, ascending
  created           date NOT NULL,
  modified          date NOT NULL,
  PRIMARY KEY (release, id)
);

GRANT SELECT ON atlas_versions, atlas_tactics, atlas_techniques, atlas_mitigations,
  atlas_mitigation_links, atlas_case_studies TO aegis_app;
