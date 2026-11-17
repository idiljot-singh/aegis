-- 0003_rule_sets: global rule set and sign-off tables (B4)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE rule_sets (
  bundle_sha256      bytea PRIMARY KEY CHECK (octet_length(bundle_sha256) = 32),
  id                 text NOT NULL CHECK (id ~ '^[a-z0-9-]{3,40}$'),
  version            text NOT NULL CHECK (char_length(version) BETWEEN 5 AND 64),
  title              text NOT NULL,
  atlas_release      text NOT NULL REFERENCES atlas_versions (release),
  vocabulary_version int  NOT NULL CHECK (vocabulary_version >= 1),
  loaded_at          timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE signoffs (
  content_kind  text NOT NULL CHECK (content_kind IN ('rule_set')),   -- phase 2 adds crosswalk kinds
  content_id    text NOT NULL,
  version       text NOT NULL,
  bundle_sha256 bytea NOT NULL UNIQUE CHECK (octet_length(bundle_sha256) = 32),
  atlas_release text NOT NULL,
  approved_by   text NOT NULL CHECK (char_length(approved_by) BETWEEN 1 AND 200),
  approved_on   date NOT NULL,
  review_sheet  text NOT NULL CHECK (char_length(review_sheet) BETWEEN 1 AND 300),
  loaded_at     timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (content_kind, content_id, version)
);

GRANT SELECT ON rule_sets, signoffs TO aegis_app;
