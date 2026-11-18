//! OpenID Connect relying party (ADR 0005, ADR 0021, handoff C5). Every call to the identity
//! provider goes through `aegis-net` with the IdP limits; the issuer is the operator origin.
//! ID tokens are verified with `jsonwebtoken` (see the root `Cargo.toml` for why not
//! `openidconnect`).

use std::sync::RwLock;
use std::time::{Duration, Instant};

use aegis_db::pre_auth::Identity;
use aegis_net::{Client, Limits, OperatorOrigin, Policy};
use base64::Engine as _;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::Value;

use crate::Config;

/// Why sign-in failed. Messages carry no token, code or claim values.
#[derive(Debug, thiserror::Error)]
pub enum OidcError {
    /// Discovery has not succeeded yet.
    #[error("identity provider not ready")]
    NotReady,
    /// Network or SSRF refusal.
    #[error("identity provider call failed: {0}")]
    Net(#[from] aegis_net::NetError),
    /// The IdP answered something unusable.
    #[error("identity provider response invalid: {0}")]
    Invalid(&'static str),
}

#[derive(Debug, Clone)]
struct Discovery {
    authorization_endpoint: String,
    token_endpoint: String,
    jwks_uri: String,
    end_session_endpoint: Option<String>,
}

struct Keys {
    set: JwkSet,
    fetched: Option<Instant>,
}

/// The identity provider client.
pub struct Oidc {
    issuer: String,
    client_id: String,
    secret: SecretString,
    redirect_uri: String,
    public_url: String,
    net: Client,
    disc: RwLock<Option<Discovery>>,
    keys: tokio::sync::Mutex<Keys>,
}

/// Allowed ID token algorithms (no `none`, no HMAC).
const ALGS: [Algorithm; 3] = [Algorithm::RS256, Algorithm::PS256, Algorithm::ES256];
const KEY_REFRESH: Duration = Duration::from_secs(60);
const SKEW: i64 = 60;
/// Oldest accepted `iat`: the token comes straight from the token endpoint.
const MAX_AGE: i64 = 600;

/// Percent-encode for query strings and forms (RFC 3986 unreserved kept).
pub fn enc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

fn query(base: &str, params: &[(&str, &str)]) -> String {
    let sep = if base.contains('?') { '&' } else { '?' };
    let q: Vec<String> = params
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect();
    format!("{base}{sep}{}", q.join("&"))
}

/// PKCE S256 challenge.
pub fn pkce_challenge(verifier: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(crate::auth::hash(verifier))
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    iat: Option<i64>,
    #[serde(default)]
    aud: Value,
    nonce: Option<String>,
    azp: Option<String>,
    email: Option<String>,
    #[serde(default)]
    email_verified: Value,
    name: Option<String>,
}

impl Oidc {
    /// Build from configuration; no network calls.
    pub fn new(cfg: &Config) -> Result<Self, OidcError> {
        let net = Client::new(Policy {
            operator_origins: vec![OperatorOrigin::from_url(&cfg.oidc_issuer)?],
            operator_allow_http: cfg.oidc_allow_http,
            allow_private: false,
        })?;
        Ok(Self {
            issuer: cfg.oidc_issuer.clone(),
            client_id: cfg.oidc_client_id.clone(),
            secret: cfg.oidc_client_secret.clone(),
            redirect_uri: format!("{}/api/v1/auth/callback", cfg.public_url),
            public_url: cfg.public_url.clone(),
            net,
            disc: RwLock::new(None),
            keys: tokio::sync::Mutex::new(Keys {
                set: JwkSet { keys: Vec::new() },
                fetched: None,
            }),
        })
    }

    /// True once discovery succeeded.
    pub fn ready(&self) -> bool {
        self.disc.read().map(|d| d.is_some()).unwrap_or(false)
    }

    fn disc(&self) -> Result<Discovery, OidcError> {
        self.disc
            .read()
            .ok()
            .and_then(|d| d.clone())
            .ok_or(OidcError::NotReady)
    }

    async fn get_json(&self, url: &str) -> Result<Value, OidcError> {
        let req = http::Request::get(url)
            .header("accept", "application/json")
            .body(Vec::new())
            .map_err(|_| OidcError::Invalid("url"))?;
        let resp = self.net.send(req, Limits::IDP).await?;
        if !resp.status().is_success() {
            return Err(OidcError::Invalid("status"));
        }
        serde_json::from_slice(resp.body()).map_err(|_| OidcError::Invalid("json"))
    }

    /// Fetch the discovery document and keys; every endpoint must share the issuer's origin.
    pub async fn discover(&self) -> Result<(), OidcError> {
        let d = self
            .get_json(&format!("{}/.well-known/openid-configuration", self.issuer))
            .await?;
        if d["issuer"].as_str() != Some(self.issuer.as_str()) {
            return Err(OidcError::Invalid("issuer mismatch"));
        }
        let origin = OperatorOrigin::from_url(&self.issuer)?;
        let ep = |k: &'static str| -> Result<String, OidcError> {
            let u = d[k].as_str().ok_or(OidcError::Invalid(k))?;
            if OperatorOrigin::from_url(u)? != origin {
                return Err(OidcError::Invalid(
                    "endpoint origin differs from the issuer",
                ));
            }
            Ok(u.to_owned())
        };
        let disc = Discovery {
            authorization_endpoint: ep("authorization_endpoint")?,
            token_endpoint: ep("token_endpoint")?,
            jwks_uri: ep("jwks_uri")?,
            end_session_endpoint: match d.get("end_session_endpoint") {
                Some(Value::String(_)) => Some(ep("end_session_endpoint")?),
                _ => None,
            },
        };
        let set = self.fetch_keys(&disc.jwks_uri).await?;
        // Only refreshes count towards the once-per-60-s limit.
        self.keys.lock().await.set = set;
        if let Ok(mut w) = self.disc.write() {
            *w = Some(disc);
        }
        Ok(())
    }

    async fn fetch_keys(&self, uri: &str) -> Result<JwkSet, OidcError> {
        serde_json::from_value(self.get_json(uri).await?).map_err(|_| OidcError::Invalid("jwks"))
    }

    /// The authorisation URL for a login attempt.
    pub fn auth_url(&self, state: &str, nonce: &str, verifier: &str) -> Result<String, OidcError> {
        let d = self.disc()?;
        Ok(query(
            &d.authorization_endpoint,
            &[
                ("response_type", "code"),
                ("client_id", &self.client_id),
                ("scope", "openid email profile"),
                ("redirect_uri", &self.redirect_uri),
                ("state", state),
                ("nonce", nonce),
                ("code_challenge", &pkce_challenge(verifier)),
                ("code_challenge_method", "S256"),
            ],
        ))
    }

    /// Where the browser goes after sign-out.
    pub fn logout_url(&self) -> String {
        match self.disc().ok().and_then(|d| d.end_session_endpoint) {
            Some(e) => query(
                &e,
                &[
                    ("client_id", &self.client_id),
                    ("post_logout_redirect_uri", &format!("{}/", self.public_url)),
                ],
            ),
            None => "/".into(),
        }
    }

    /// Exchange the code (with the PKCE verifier) and verify the ID token.
    pub async fn sign_in(
        &self,
        code: &str,
        verifier: &SecretString,
        nonce: &SecretString,
    ) -> Result<Identity, OidcError> {
        let d = self.disc()?;
        let form = format!(
            "grant_type=authorization_code&code={}&redirect_uri={}&code_verifier={}",
            enc(code),
            enc(&self.redirect_uri),
            enc(verifier.expose_secret())
        );
        let basic = base64::engine::general_purpose::STANDARD.encode(format!(
            "{}:{}",
            enc(&self.client_id),
            enc(self.secret.expose_secret())
        ));
        let req = http::Request::post(&d.token_endpoint)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("accept", "application/json")
            .header("authorization", format!("Basic {basic}"))
            .body(form.into_bytes())
            .map_err(|_| OidcError::Invalid("token request"))?;
        let resp = self.net.send(req, Limits::IDP).await?;
        if !resp.status().is_success() {
            return Err(OidcError::Invalid("token endpoint status"));
        }
        let body: Value =
            serde_json::from_slice(resp.body()).map_err(|_| OidcError::Invalid("token json"))?;
        let id_token = SecretString::from(
            body["id_token"]
                .as_str()
                .ok_or(OidcError::Invalid("no id_token"))?
                .to_owned(),
        );
        self.verify(&id_token, nonce, &d).await
    }

    async fn key_for(&self, kid: Option<&str>, d: &Discovery) -> Result<DecodingKey, OidcError> {
        let mut k = self.keys.lock().await;
        let pick = |set: &JwkSet| match kid {
            Some(kid) => set.find(kid).cloned(),
            None if set.keys.len() == 1 => set.keys.first().cloned(),
            None => None,
        };
        let jwk = match pick(&k.set) {
            Some(j) => j,
            None => {
                if k.fetched.is_some_and(|t| t.elapsed() < KEY_REFRESH) {
                    return Err(OidcError::Invalid("unknown key"));
                }
                k.fetched = Some(Instant::now());
                k.set = self.fetch_keys(&d.jwks_uri).await?;
                pick(&k.set).ok_or(OidcError::Invalid("unknown key"))?
            }
        };
        DecodingKey::from_jwk(&jwk).map_err(|_| OidcError::Invalid("key"))
    }

    async fn verify(
        &self,
        token: &SecretString,
        nonce: &SecretString,
        d: &Discovery,
    ) -> Result<Identity, OidcError> {
        let t = token.expose_secret();
        let header = jsonwebtoken::decode_header(t).map_err(|_| OidcError::Invalid("header"))?;
        if !ALGS.contains(&header.alg) {
            return Err(OidcError::Invalid("algorithm"));
        }
        let key = self.key_for(header.kid.as_deref(), d).await?;
        let mut v = Validation::new(header.alg);
        v.set_issuer(&[&self.issuer]);
        v.set_audience(&[&self.client_id]);
        v.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        v.leeway = SKEW as u64;
        let c = jsonwebtoken::decode::<Claims>(t, &key, &v)
            .map_err(|_| OidcError::Invalid("id token"))?
            .claims;
        let now = chrono::Utc::now().timestamp();
        match c.iat {
            Some(iat) if iat <= now + SKEW && iat >= now - MAX_AGE => {}
            _ => return Err(OidcError::Invalid("iat")),
        }
        // OIDC Core 3.1.3.7: several audiences need an azp naming this client.
        let several = matches!(&c.aud, Value::Array(a) if a.len() > 1);
        if several && c.azp.is_none() || c.azp.as_deref().is_some_and(|a| a != self.client_id) {
            return Err(OidcError::Invalid("azp"));
        }
        let sent = c.nonce.as_deref().unwrap_or("");
        if sent.is_empty() || !crate::auth::ct_eq(sent, nonce.expose_secret()) {
            return Err(OidcError::Invalid("nonce"));
        }
        Ok(Identity {
            issuer: c.iss,
            subject: c.sub,
            email: c.email,
            email_verified: matches!(&c.email_verified, Value::Bool(true))
                || c.email_verified.as_str() == Some("true"),
            display_name: c.name.map(|n| n.chars().take(200).collect()),
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn encoding_and_pkce() {
        assert_eq!(super::enc("a b/c"), "a%20b%2Fc");
        // RFC 7636 appendix B.
        assert_eq!(
            super::pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }
}
