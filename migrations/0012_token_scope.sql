-- Phase 2 (handoff M5): API tokens may hold the new scope `controls:implement`.
-- `api_tokens_scopes_check` is PostgreSQL's default name for the 0004 column check.
ALTER TABLE api_tokens DROP CONSTRAINT api_tokens_scopes_check;
ALTER TABLE api_tokens ADD CONSTRAINT api_tokens_scopes_check CHECK (
  cardinality(scopes) BETWEEN 1 AND 12
  AND scopes <@ ARRAY['atlas:read','assets:read','assets:write','assessments:read',
    'assessments:run','controls:read','controls:write','controls:implement','intel:read',
    'scans:import','reports:export','audit:read']::text[]);
