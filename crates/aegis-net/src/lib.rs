#![forbid(unsafe_code)]
//! The only outbound HTTP path (ADR 0002, ADR 0011 rule 6, ADR 0021).
//!
//! Every call: `http`/`https` only (`http` only where the policy allows it), the host is resolved
//! first, every resolved address is checked, the connection goes to a checked address, redirects
//! are never followed, connect and total timeouts apply and the body is capped.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

/// Raw request type: `http::Request` with a byte body.
pub type HttpRequest = http::Request<Vec<u8>>;
/// Raw response type.
pub type HttpResponse = http::Response<Vec<u8>>;

/// Why a call was refused or failed. Messages never contain URLs' query strings or bodies.
#[derive(Debug, thiserror::Error)]
pub enum NetError {
    /// The destination is not allowed (scheme, address range, malformed URL).
    #[error("destination refused: {0}")]
    Refused(&'static str),
    /// DNS resolution failed or gave no address.
    #[error("could not resolve host")]
    Resolve,
    /// Connect or total timeout.
    #[error("timed out")]
    Timeout,
    /// The response was larger than the cap.
    #[error("response too large")]
    TooLarge,
    /// Transport failure.
    #[error("transport error")]
    Transport,
}

/// An origin set by the operator (ADR 0021), for example the OIDC issuer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorOrigin {
    /// `http` or `https`.
    pub scheme: String,
    /// Lowercase host.
    pub host: String,
    /// Port (default for the scheme when absent).
    pub port: u16,
}

impl OperatorOrigin {
    /// Parse the origin of an absolute URL.
    pub fn from_url(url: &str) -> Result<Self, NetError> {
        let uri: http::Uri = url
            .parse()
            .map_err(|_| NetError::Refused("malformed url"))?;
        origin_of(&uri)
    }
}

/// Where calls may go.
#[derive(Debug, Clone, Default)]
pub struct Policy {
    /// Origins set by the operator: skip the private and loopback checks; metadata addresses are
    /// still refused.
    pub operator_origins: Vec<OperatorOrigin>,
    /// Allow `http` for operator origins (`AEGIS_OIDC_ALLOW_HTTP`).
    pub operator_allow_http: bool,
    /// Allow private ranges for other destinations (self-hosted with
    /// `AEGIS_OUTBOUND_ALLOW_PRIVATE=true`).
    pub allow_private: bool,
}

/// Per-call limits.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Connect timeout.
    pub connect: Duration,
    /// Total timeout.
    pub total: Duration,
    /// Response body cap in bytes.
    pub max_body: usize,
}

impl Limits {
    /// Identity provider calls (ADR 0021): 5 s, 10 s, 256 KiB.
    pub const IDP: Limits = Limits {
        connect: Duration::from_secs(5),
        total: Duration::from_secs(10),
        max_body: 256 * 1024,
    };
}

/// The outbound client.
#[derive(Debug, Clone)]
pub struct Client {
    policy: Arc<Policy>,
    tls: Arc<rustls::ClientConfig>,
}

fn origin_of(uri: &http::Uri) -> Result<OperatorOrigin, NetError> {
    let scheme = match uri.scheme_str() {
        Some("https") => "https",
        Some("http") => "http",
        _ => return Err(NetError::Refused("scheme")),
    };
    let host = uri
        .host()
        .ok_or(NetError::Refused("no host"))?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase();
    if uri.authority().is_some_and(|a| a.as_str().contains('@')) {
        return Err(NetError::Refused("userinfo"));
    }
    let port = uri
        .port_u16()
        .unwrap_or(if scheme == "https" { 443 } else { 80 });
    Ok(OperatorOrigin {
        scheme: scheme.to_owned(),
        host,
        port,
    })
}

/// Cloud metadata addresses: refused for every destination, operator ones included.
pub fn is_metadata(ip: IpAddr) -> bool {
    match canonical(ip) {
        IpAddr::V4(v4) => v4 == Ipv4Addr::new(169, 254, 169, 254),
        IpAddr::V6(v6) => v6 == Ipv6Addr::new(0xfd00, 0xec2, 0, 0, 0, 0, 0, 0x254),
    }
}

fn canonical(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        v4 => v4,
    }
}

/// Always refused (ADR 0011 rule 6): loopback, link-local, unspecified, multicast, broadcast,
/// documentation and other special ranges, and IPv4-mapped forms of these.
pub fn is_always_refused(ip: IpAddr) -> bool {
    match canonical(ip) {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_loopback()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_multicast()
                || v.is_broadcast()
                || v.is_documentation()
                || o[0] == 0
                || o[0] >= 240
                || (o[0] == 192 && o[1] == 0 && o[2] == 0)
                || (o[0] == 198 && (o[1] & 0xfe) == 18)
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            v.is_loopback()
                || v.is_unspecified()
                || v.is_multicast()
                || (s[0] & 0xffc0) == 0xfe80
                || (s[0] == 0x2001 && s[1] == 0x0db8)
                || (s[0] == 0x0064 && s[1] == 0xff9b)
                || s[0] == 0x0100 && s[1] == 0 && s[2] == 0 && s[3] == 0
                || is_metadata(IpAddr::V6(v))
        }
    }
}

/// Private and carrier-grade NAT ranges: refused unless the policy allows private addresses.
pub fn is_private(ip: IpAddr) -> bool {
    match canonical(ip) {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_private() || (o[0] == 100 && (o[1] & 0xc0) == 64)
        }
        IpAddr::V6(v) => (v.segments()[0] & 0xfe00) == 0xfc00,
    }
}

impl Client {
    /// Build a client with the given policy. TLS uses the Mozilla roots (webpki-roots) and ring.
    pub fn new(policy: Policy) -> Result<Self, NetError> {
        let roots =
            rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|_| NetError::Transport)?
        .with_root_certificates(roots)
        .with_no_client_auth();
        Ok(Self {
            policy: Arc::new(policy),
            tls: Arc::new(tls),
        })
    }

    /// Check a destination and return the addresses to connect to.
    pub async fn check(&self, uri: &http::Uri) -> Result<Vec<SocketAddr>, NetError> {
        let o = origin_of(uri)?;
        let operator = self.policy.operator_origins.contains(&o);
        if o.scheme == "http" && !(operator && self.policy.operator_allow_http) {
            return Err(NetError::Refused("http not allowed"));
        }
        let addrs: Vec<SocketAddr> = match o.host.parse::<IpAddr>() {
            Ok(ip) => vec![SocketAddr::new(ip, o.port)],
            Err(_) => tokio::net::lookup_host((o.host.as_str(), o.port))
                .await
                .map_err(|_| NetError::Resolve)?
                .collect(),
        };
        if addrs.is_empty() {
            return Err(NetError::Resolve);
        }
        for a in &addrs {
            let ip = a.ip();
            if is_metadata(ip) {
                return Err(NetError::Refused("metadata address"));
            }
            if operator {
                continue;
            }
            if is_always_refused(ip) || (is_private(ip) && !self.policy.allow_private) {
                return Err(NetError::Refused("address range"));
            }
        }
        Ok(addrs)
    }

    /// Send one request. Redirects are returned as they are (never followed).
    pub async fn send(&self, req: HttpRequest, limits: Limits) -> Result<HttpResponse, NetError> {
        let addrs = self.check(req.uri()).await?;
        let host = req
            .uri()
            .host()
            .ok_or(NetError::Refused("no host"))?
            .to_owned();
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured((*self.tls).clone())
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .connect_timeout(limits.connect)
            .timeout(limits.total)
            .resolve_to_addrs(&host, &addrs)
            .build()
            .map_err(|_| NetError::Transport)?;
        let req = reqwest::Request::try_from(req).map_err(|_| NetError::Refused("malformed"))?;
        let fut = async {
            let mut resp = client.execute(req).await.map_err(map_err)?;
            if resp
                .content_length()
                .is_some_and(|n| n > limits.max_body as u64)
            {
                return Err(NetError::TooLarge);
            }
            let mut out = http::Response::builder().status(resp.status());
            if let Some(h) = out.headers_mut() {
                *h = resp.headers().clone();
            }
            let mut body = Vec::new();
            while let Some(chunk) = resp.chunk().await.map_err(map_err)? {
                if body.len() + chunk.len() > limits.max_body {
                    return Err(NetError::TooLarge);
                }
                body.extend_from_slice(&chunk);
            }
            out.body(body).map_err(|_| NetError::Transport)
        };
        tokio::time::timeout(limits.total, fut)
            .await
            .map_err(|_| NetError::Timeout)?
    }
}

fn map_err(e: reqwest::Error) -> NetError {
    if e.is_timeout() {
        NetError::Timeout
    } else {
        NetError::Transport
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn ranges() {
        for s in [
            "127.0.0.1",
            "169.254.169.254",
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "192.0.2.1",
            "::1",
            "fe80::1",
            "fd00:ec2::254",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
        ] {
            assert!(is_always_refused(ip(s)), "{s}");
        }
        for s in [
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "100.64.0.1",
            "fc00::1",
        ] {
            assert!(is_private(ip(s)), "{s}");
            assert!(!is_always_refused(ip(s)), "{s}");
        }
        for s in ["8.8.8.8", "2606:4700::1111"] {
            assert!(!is_private(ip(s)) && !is_always_refused(ip(s)), "{s}");
        }
        assert!(is_metadata(ip("::ffff:169.254.169.254")));
    }

    #[tokio::test]
    async fn policy() {
        let op = OperatorOrigin::from_url("http://127.0.0.1:8081/realms/x").unwrap();
        let c = Client::new(Policy {
            operator_origins: vec![op],
            operator_allow_http: true,
            allow_private: false,
        })
        .unwrap();
        let u = |s: &str| s.parse::<http::Uri>().unwrap();
        assert!(c.check(&u("http://127.0.0.1:8081/token")).await.is_ok());
        assert!(c.check(&u("http://127.0.0.1:8082/token")).await.is_err());
        assert!(c.check(&u("https://127.0.0.1/")).await.is_err());
        assert!(c.check(&u("https://10.0.0.1/")).await.is_err());
        assert!(c.check(&u("https://169.254.169.254/")).await.is_err());
        assert!(c.check(&u("ftp://example.com/")).await.is_err());
        assert!(c.check(&u("https://user@8.8.8.8/")).await.is_err());
        assert!(c.check(&u("http://8.8.8.8/")).await.is_err());
        assert!(c.check(&u("https://8.8.8.8/")).await.is_ok());
        let meta = Client::new(Policy {
            operator_origins: vec![OperatorOrigin::from_url("http://169.254.169.254").unwrap()],
            operator_allow_http: true,
            allow_private: true,
        })
        .unwrap();
        assert!(meta.check(&u("http://169.254.169.254/")).await.is_err());
    }
}
