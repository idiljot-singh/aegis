-- 0001_foundation: helper functions (B3)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

-- Functions created by aegis_owner are not executable by PUBLIC unless granted.
ALTER DEFAULT PRIVILEGES FOR ROLE aegis_owner REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;

CREATE FUNCTION aegis_current_tenant() RETURNS uuid
  LANGUAGE sql STABLE
  AS $$ SELECT NULLIF(current_setting('aegis.tenant_id', true), '')::uuid $$;

-- UUID v7 for rows created inside SECURITY DEFINER functions (application code generates its own).
CREATE FUNCTION aegis_uuid_v7() RETURNS uuid
  LANGUAGE sql VOLATILE
  AS $$
    SELECT encode(
      set_bit(set_bit(
        overlay(uuid_send(gen_random_uuid())
                placing substring(int8send((extract(epoch FROM clock_timestamp()) * 1000)::bigint) FROM 3)
                FROM 1 FOR 6),
        52, 1), 53, 1), 'hex')::uuid
  $$;

CREATE FUNCTION aegis_text_array_ok(a text[], max_items int, max_len int) RETURNS boolean
  LANGUAGE sql IMMUTABLE
  AS $$ SELECT cardinality(a) <= max_items
           AND NOT EXISTS (SELECT 1 FROM unnest(a) t WHERE t IS NULL OR char_length(t) NOT BETWEEN 1 AND max_len) $$;

CREATE FUNCTION aegis_reject_change() RETURNS trigger
  LANGUAGE plpgsql
  AS $$ BEGIN
    RAISE EXCEPTION '% is append-only', TG_TABLE_NAME USING ERRCODE = 'insufficient_privilege';
  END $$;

GRANT EXECUTE ON FUNCTION aegis_current_tenant(), aegis_text_array_ok(text[], int, int) TO aegis_app;
