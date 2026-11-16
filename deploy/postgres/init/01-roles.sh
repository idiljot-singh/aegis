#!/bin/bash
# Runs once, on first start of an empty volume, as the postgres superuser.
# Table grants come from migrations (phase 1), not from this script.
set -euo pipefail

psql -v ON_ERROR_STOP=1 --username postgres --dbname postgres \
  -v owner_pw="$AEGIS_OWNER_PASSWORD" -v app_pw="$AEGIS_APP_PASSWORD" <<'SQL'
CREATE ROLE aegis_owner LOGIN BYPASSRLS PASSWORD :'owner_pw';
CREATE ROLE aegis_app LOGIN NOBYPASSRLS NOSUPERUSER NOCREATEDB NOCREATEROLE PASSWORD :'app_pw';
CREATE DATABASE aegis OWNER aegis_owner;
REVOKE ALL ON DATABASE aegis FROM PUBLIC;
GRANT CONNECT ON DATABASE aegis TO aegis_app;
SQL

psql -v ON_ERROR_STOP=1 --username postgres --dbname aegis <<'SQL'
ALTER SCHEMA public OWNER TO aegis_owner;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO aegis_app;
SQL
