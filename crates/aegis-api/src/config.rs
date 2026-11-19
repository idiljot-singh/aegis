//! Configuration from the environment (handoff C2). Errors name the variable, never its value.

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use secrecy::SecretString;

/// Deployment edition (ADR 0003).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// Hosted.
    Saas,
    /// Customer-run.
    SelfHosted,
}

/// A CIDR block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cidr {
    net: IpAddr,
    prefix: u8,
}

impl Cidr {
    fn parse(s: &str) -> Option<Self> {
        let (a, p) = s.split_once('/').unwrap_or((s, ""));
        let net: IpAddr = a.trim().parse().ok()?;
        let max = if net.is_ipv4() { 32 } else { 128 };
        let prefix = if p.is_empty() {
            max
        } else {
            p.trim().parse().ok()?
        };
        (prefix <= max).then_some(Self { net, prefix })
    }

    /// True when `ip` is inside the block.
    pub fn contains(&self, ip: IpAddr) -> bool {
        let to_bits = |ip: IpAddr| match ip {
            IpAddr::V4(v) => (u128::from(u32::from(v)), 32u32),
            IpAddr::V6(v) => (u128::from(v), 128u32),
        };
        let (n, w) = to_bits(self.net);
        let (i, wi) = to_bits(ip);
        if w != wi {
            return false;
        }
        let shift = w - u32::from(self.prefix);
        shift >= 128 || (n >> shift) == (i >> shift)
    }
}

/// Server configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// `AEGIS_EDITION`.
    pub edition: Edition,
    /// `AEGIS_DATABASE_URL`.
    pub database_url: SecretString,
    /// `AEGIS_PUBLIC_URL`, the single origin without a trailing slash.
    pub public_url: String,
    /// `AEGIS_LISTEN`.
    pub listen: SocketAddr,
    /// `AEGIS_OIDC_ISSUER` (no trailing slash).
    pub oidc_issuer: String,
    /// `AEGIS_OIDC_CLIENT_ID`.
    pub oidc_client_id: String,
    /// `AEGIS_OIDC_CLIENT_SECRET`.
    pub oidc_client_secret: SecretString,
    /// `AEGIS_OIDC_ALLOW_HTTP`.
    pub oidc_allow_http: bool,
    /// `AEGIS_SESSION_IDLE_MINUTES`.
    pub session_idle: Duration,
    /// `AEGIS_SESSION_MAX_HOURS`.
    pub session_max: Duration,
    /// `AEGIS_ALLOW_UNSIGNED_RULES`.
    pub allow_unsigned_rules: bool,
    /// `AEGIS_WEB_DIR`.
    pub web_dir: PathBuf,
    /// `AEGIS_TRUSTED_PROXIES`.
    pub trusted_proxies: Vec<Cidr>,
    /// `AEGIS_LOG`.
    pub log: String,
    /// `AEGIS_LOG_FORMAT=json`.
    pub log_json: bool,
    /// `AEGIS_DB_MAX_CONNECTIONS`.
    pub db_max_connections: u32,
    /// `AEGIS_EVIDENCE_KEYS` (handoff E3), checked here and parsed again by `build`.
    pub evidence_keys: SecretString,
}

fn bad(var: &str) -> String {
    format!("{var} is missing or malformed")
}

fn origin_ok(url: &str, allow_http: bool) -> bool {
    let rest = match url.split_once("://") {
        Some(("https", r)) => r,
        Some(("http", r)) if allow_http => r,
        _ => return false,
    };
    !rest.is_empty() && !rest.contains(['@', '?', '#', ' ']) && !rest.ends_with('/')
}

impl Config {
    /// From the process environment.
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// From any lookup (tests).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let req = |k: &str| get(k).filter(|v| !v.is_empty()).ok_or_else(|| bad(k));
        let flag = |k: &str| match get(k).as_deref() {
            None | Some("") | Some("false") => Ok(false),
            Some("true") => Ok(true),
            Some(_) => Err(bad(k)),
        };
        let num = |k: &str, def: u64, lo: u64, hi: u64| match get(k).filter(|v| !v.is_empty()) {
            None => Ok(def),
            Some(v) => v
                .parse::<u64>()
                .ok()
                .filter(|n| (lo..=hi).contains(n))
                .ok_or_else(|| bad(k)),
        };
        let edition = match req("AEGIS_EDITION")?.as_str() {
            "saas" => Edition::Saas,
            "self_hosted" => Edition::SelfHosted,
            _ => return Err(bad("AEGIS_EDITION")),
        };
        let public_url = req("AEGIS_PUBLIC_URL")?;
        if !origin_ok(&public_url, true)
            || public_url[public_url.find("://").unwrap_or(0) + 3..].contains('/')
        {
            return Err(bad("AEGIS_PUBLIC_URL"));
        }
        let oidc_allow_http = flag("AEGIS_OIDC_ALLOW_HTTP")?;
        let oidc_issuer = req("AEGIS_OIDC_ISSUER")?;
        if !origin_ok(&oidc_issuer, oidc_allow_http) {
            return Err(bad("AEGIS_OIDC_ISSUER"));
        }
        let listen = match get("AEGIS_LISTEN").filter(|v| !v.is_empty()) {
            None => SocketAddr::from(([127, 0, 0, 1], 8080)),
            Some(v) => v.parse().map_err(|_| bad("AEGIS_LISTEN"))?,
        };
        let trusted_proxies = match get("AEGIS_TRUSTED_PROXIES").filter(|v| !v.is_empty()) {
            None => Vec::new(),
            Some(v) => v
                .split(',')
                .map(Cidr::parse)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| bad("AEGIS_TRUSTED_PROXIES"))?,
        };
        let log_json = match get("AEGIS_LOG_FORMAT").as_deref() {
            None | Some("") | Some("text") => false,
            Some("json") => true,
            Some(_) => return Err(bad("AEGIS_LOG_FORMAT")),
        };
        let evidence_keys = SecretString::from(req("AEGIS_EVIDENCE_KEYS")?);
        crate::evidence::Keys::parse(&evidence_keys)?;
        Ok(Self {
            evidence_keys,
            edition,
            database_url: SecretString::from(req("AEGIS_DATABASE_URL")?),
            public_url,
            listen,
            oidc_issuer,
            oidc_client_id: req("AEGIS_OIDC_CLIENT_ID")?,
            oidc_client_secret: SecretString::from(req("AEGIS_OIDC_CLIENT_SECRET")?),
            oidc_allow_http,
            session_idle: Duration::from_secs(60 * num("AEGIS_SESSION_IDLE_MINUTES", 30, 5, 240)?),
            session_max: Duration::from_secs(3600 * num("AEGIS_SESSION_MAX_HOURS", 12, 1, 24)?),
            allow_unsigned_rules: flag("AEGIS_ALLOW_UNSIGNED_RULES")?,
            web_dir: PathBuf::from(
                get("AEGIS_WEB_DIR")
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| "web/dist".into()),
            ),
            trusted_proxies,
            log: get("AEGIS_LOG")
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "info".into()),
            log_json,
            db_max_connections: u32::try_from(num("AEGIS_DB_MAX_CONNECTIONS", 20, 1, 1000)?)
                .unwrap_or(20),
        })
    }

    /// True when the public URL is https (HSTS).
    pub fn https(&self) -> bool {
        self.public_url.starts_with("https://")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(extra: &[(&str, &str)]) -> Result<Config, String> {
        let mut v: Vec<(String, String)> = [
            ("AEGIS_EDITION", "saas"),
            (
                "AEGIS_DATABASE_URL",
                "postgres://aegis_app:dev-only@localhost/aegis",
            ),
            ("AEGIS_PUBLIC_URL", "http://localhost:5173"),
            ("AEGIS_OIDC_ISSUER", "https://idp.example.test/realms/aegis"),
            ("AEGIS_OIDC_CLIENT_ID", "aegis"),
            ("AEGIS_OIDC_CLIENT_SECRET", "dev-only-secret"),
            (
                "AEGIS_EVIDENCE_KEYS",
                "dev-only:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
            ),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        for (k, val) in extra {
            v.retain(|(a, _)| a != k);
            v.push((k.to_string(), val.to_string()));
        }
        Config::from_lookup(|k| v.iter().find(|(a, _)| a == k).map(|(_, b)| b.clone()))
    }

    #[test]
    fn parses_and_names_variable_not_value() {
        let c = cfg(&[]).unwrap();
        assert_eq!(c.session_idle, Duration::from_secs(1800));
        let e = cfg(&[("AEGIS_SESSION_IDLE_MINUTES", "4")]).unwrap_err();
        assert!(e.contains("AEGIS_SESSION_IDLE_MINUTES") && !e.contains('4'));
        let e = cfg(&[("AEGIS_OIDC_ISSUER", "http://idp.secret-host")]).unwrap_err();
        assert!(!e.contains("secret-host"));
        assert!(
            cfg(&[
                ("AEGIS_OIDC_ISSUER", "http://x"),
                ("AEGIS_OIDC_ALLOW_HTTP", "true")
            ])
            .is_ok()
        );
        assert!(cfg(&[("AEGIS_PUBLIC_URL", "https://a.example/app")]).is_err());
        assert!(cfg(&[("AEGIS_EDITION", "x")]).is_err());
        let e = cfg(&[("AEGIS_EVIDENCE_KEYS", "k1:c2VjcmV0")]).unwrap_err();
        assert_eq!(e, "AEGIS_EVIDENCE_KEYS is missing or malformed");
        assert!(cfg(&[("AEGIS_EVIDENCE_KEYS", "")]).is_err());
    }

    #[test]
    fn cidr() {
        let c = Cidr::parse("10.0.0.0/8").unwrap();
        assert!(c.contains("10.9.9.9".parse().unwrap()));
        assert!(!c.contains("11.0.0.1".parse().unwrap()));
        assert!(Cidr::parse("::1").unwrap().contains("::1".parse().unwrap()));
        assert!(
            Cidr::parse("0.0.0.0/0")
                .unwrap()
                .contains("1.2.3.4".parse().unwrap())
        );
        assert!(Cidr::parse("1.2.3.4/33").is_none());
    }
}
