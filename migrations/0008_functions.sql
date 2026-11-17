-- 0008_functions: pre-sign-in table and SECURITY DEFINER functions (B8)
-- Source: docs/architecture/phase-1-handoff.md, Part B. Runs as aegis_owner.

CREATE TABLE login_attempts (
  id_hash       bytea PRIMARY KEY CHECK (octet_length(id_hash) = 32),   -- SHA-256 of the __Host-aegis_login cookie value
  state         text NOT NULL CHECK (char_length(state) = 43),
  nonce         text NOT NULL CHECK (char_length(nonce) = 43),
  pkce_verifier text NOT NULL CHECK (char_length(pkce_verifier) BETWEEN 43 AND 128),
  return_to     text NOT NULL DEFAULT '/' CHECK (char_length(return_to) <= 512),
  -- filled after the callback when the person must choose a tenant:
  oidc_issuer   text NULL,
  oidc_subject  text NULL,
  email         text NULL,
  display_name  text NULL,
  created_at    timestamptz NOT NULL DEFAULT now(),
  expires_at    timestamptz NOT NULL CHECK (expires_at <= created_at + interval '15 minutes')
);
CREATE INDEX login_attempts_expiry ON login_attempts (expires_at);
GRANT SELECT, INSERT, UPDATE, DELETE ON login_attempts TO aegis_app;

CREATE FUNCTION aegis_auth_session(p_token_hash bytea)
RETURNS TABLE (session_id uuid, tenant_id uuid, user_id uuid, role text, csrf_token text,
               expires_at timestamptz, idle_expires_at timestamptz)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  SELECT s.id, s.tenant_id, s.user_id, u.role, s.csrf_token, s.expires_at, s.idle_expires_at
  FROM public.sessions s
  JOIN public.users u ON u.tenant_id = s.tenant_id AND u.id = s.user_id
  WHERE s.token_hash = p_token_hash AND s.expires_at > now() AND s.idle_expires_at > now()
$$;

CREATE FUNCTION aegis_auth_api_token(p_token_hash bytea)
RETURNS TABLE (token_id uuid, tenant_id uuid, user_id uuid, role text, scopes text[], expires_at timestamptz)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  SELECT t.id, t.tenant_id, t.user_id, u.role, t.scopes, t.expires_at
  FROM public.api_tokens t
  JOIN public.users u ON u.tenant_id = t.tenant_id AND u.id = t.user_id
  WHERE t.token_hash = p_token_hash AND t.revoked_at IS NULL AND t.expires_at > now()
$$;

CREATE FUNCTION aegis_memberships_for_subject(p_issuer text, p_subject text)
RETURNS TABLE (tenant_id uuid, tenant_name text, user_id uuid, role text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  SELECT u.tenant_id, t.name, u.id, u.role
  FROM public.users u JOIN public.tenants t ON t.id = u.tenant_id
  WHERE u.oidc_issuer = p_issuer AND u.oidc_subject = p_subject
  ORDER BY t.name, u.tenant_id
$$;

CREATE FUNCTION aegis_accept_invitations(p_issuer text, p_subject text, p_email text,
    p_email_verified boolean, p_display_name text, p_request_id uuid, p_ip inet, p_user_agent text)
RETURNS integer
LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
DECLARE inv record; new_user uuid; n integer := 0;
BEGIN
  IF NOT coalesce(p_email_verified, false) OR p_email IS NULL
     OR char_length(p_email) NOT BETWEEN 3 AND 320
     OR char_length(p_issuer) NOT BETWEEN 1 AND 2048
     OR char_length(p_subject) NOT BETWEEN 1 AND 255 THEN
    RETURN 0;
  END IF;
  FOR inv IN
    SELECT i.id, i.tenant_id, i.role
    FROM public.invitations i
    WHERE lower(i.email) = lower(p_email)
      AND i.accepted_at IS NULL AND i.revoked_at IS NULL AND i.expires_at > now()
      AND NOT EXISTS (SELECT 1 FROM public.users u
                      WHERE u.tenant_id = i.tenant_id AND u.oidc_issuer = p_issuer AND u.oidc_subject = p_subject)
    ORDER BY i.tenant_id
    FOR UPDATE OF i
  LOOP
    new_user := public.aegis_uuid_v7();
    INSERT INTO public.users (id, tenant_id, oidc_issuer, oidc_subject, email, display_name, role)
      VALUES (new_user, inv.tenant_id, p_issuer, p_subject, p_email, left(coalesce(p_display_name, ''), 200), inv.role);
    UPDATE public.invitations SET accepted_at = now(), accepted_user_id = new_user WHERE id = inv.id;
    INSERT INTO public.audit_log (id, tenant_id, actor_type, actor_id, action, target_type, target_id,
                                  outcome, request_id, ip, user_agent, details)
      VALUES (public.aegis_uuid_v7(), inv.tenant_id, 'user', new_user, 'member.join', 'user', new_user::text,
              'success', p_request_id, p_ip, left(p_user_agent, 200),
              jsonb_build_object('invitation_id', inv.id, 'role', inv.role));
    n := n + 1;
  END LOOP;
  RETURN n;
END $$;

CREATE FUNCTION aegis_record_login_denied(p_issuer text, p_subject text, p_email text, p_reason text,
    p_request_id uuid, p_ip inet, p_user_agent text)
RETURNS void
LANGUAGE sql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public AS $$
  INSERT INTO public.audit_log (id, tenant_id, actor_type, action, outcome, request_id, ip, user_agent, details)
  VALUES (public.aegis_uuid_v7(), NULL, 'user', 'auth.login_denied', 'denied', p_request_id, p_ip,
          left(p_user_agent, 200),
          jsonb_build_object('issuer', left(p_issuer, 300), 'subject', left(p_subject, 255),
                             'email', left(p_email, 320),
                             'reason', CASE WHEN p_reason IN ('no_membership','email_not_verified','idp_error','invalid_response')
                                            THEN p_reason ELSE 'other' END))
$$;

-- Definer functions: owner only, EXECUTE for aegis_app only (B8).
REVOKE ALL ON FUNCTION aegis_auth_session(bytea), aegis_auth_api_token(bytea),
  aegis_memberships_for_subject(text, text),
  aegis_accept_invitations(text, text, text, boolean, text, uuid, inet, text),
  aegis_record_login_denied(text, text, text, text, uuid, inet, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION aegis_auth_session(bytea), aegis_auth_api_token(bytea),
  aegis_memberships_for_subject(text, text),
  aegis_accept_invitations(text, text, text, boolean, text, uuid, inet, text),
  aegis_record_login_denied(text, text, text, text, uuid, inet, text) TO aegis_app;
