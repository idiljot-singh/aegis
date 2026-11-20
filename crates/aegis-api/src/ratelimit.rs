//! In-memory rate limits (handoff C6, ADR 0014): token buckets plus the per-IP 401 window.
//! ponytail: one global mutex over two maps; shard it if lock contention ever shows up.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A limit: `per_minute` refill, at most `burst` tokens.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rate {
    pub per_minute: f64,
    pub burst: f64,
}

/// `/api/v1/auth/*` per client IP.
pub(crate) const AUTH_IP: Rate = Rate {
    per_minute: 30.0,
    burst: 10.0,
};
/// Every authenticated request per session or token.
pub(crate) const CREDENTIAL: Rate = Rate {
    per_minute: 300.0,
    burst: 60.0,
};
/// `POST /assets/{id}/assessments` per tenant.
pub(crate) const ASSESS_TENANT: Rate = Rate {
    per_minute: 60.0,
    burst: 60.0,
};
/// Evidence uploads per tenant (A5).
pub(crate) const UPLOAD_TENANT: Rate = Rate {
    per_minute: 60.0,
    burst: 60.0,
};
/// Report and export routes together per tenant (A5).
pub(crate) const EXPORT_TENANT: Rate = Rate {
    per_minute: 10.0,
    burst: 10.0,
};
/// 401 answers per client IP per minute before the IP is blocked for the rest of the minute.
pub(crate) const MAX_401_PER_MINUTE: u32 = 30;

#[derive(Default)]
struct Maps {
    buckets: BTreeMap<String, (f64, Instant)>,
    unauth: BTreeMap<String, (Instant, u32)>,
    calls: u32,
}

/// The limiter shared by all requests of this process.
#[derive(Default)]
pub struct Limiter(Mutex<Maps>);

const WINDOW: Duration = Duration::from_secs(60);

impl Limiter {
    fn lock(&self) -> std::sync::MutexGuard<'_, Maps> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Take one token for `key`; `Err(seconds)` to wait when empty.
    pub(crate) fn take(&self, key: &str, rate: Rate) -> Result<(), u64> {
        let now = Instant::now();
        let mut m = self.lock();
        m.calls = m.calls.wrapping_add(1);
        if m.calls.is_multiple_of(1024) {
            m.buckets
                .retain(|_, (_, t)| now.duration_since(*t) < Duration::from_secs(600));
            m.unauth.retain(|_, (t, _)| now.duration_since(*t) < WINDOW);
        }
        let per_sec = rate.per_minute / 60.0;
        let (tokens, last) = m.buckets.entry(key.to_owned()).or_insert((rate.burst, now));
        let refilled =
            (*tokens + now.duration_since(*last).as_secs_f64() * per_sec).min(rate.burst);
        *last = now;
        if refilled >= 1.0 {
            *tokens = refilled - 1.0;
            Ok(())
        } else {
            *tokens = refilled;
            Err(((1.0 - refilled) / per_sec).ceil() as u64)
        }
    }

    /// `Some(seconds)` when `ip` is over the 401 limit for the current minute.
    pub(crate) fn unauth_blocked(&self, ip: &str) -> Option<u64> {
        let now = Instant::now();
        let m = self.lock();
        let (start, n) = m.unauth.get(ip)?;
        let left = WINDOW.checked_sub(now.duration_since(*start))?;
        (*n >= MAX_401_PER_MINUTE).then_some(left.as_secs().max(1))
    }

    /// Count one `401` answered to `ip`.
    pub(crate) fn note_401(&self, ip: &str) {
        let now = Instant::now();
        let mut m = self.lock();
        let e = m.unauth.entry(ip.to_owned()).or_insert((now, 0));
        if now.duration_since(e.0) >= WINDOW {
            *e = (now, 0);
        }
        e.1 = e.1.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_and_401_window() {
        let l = Limiter::default();
        for _ in 0..10 {
            assert!(l.take("ip", AUTH_IP).is_ok());
        }
        let wait = l.take("ip", AUTH_IP).unwrap_err();
        assert!((1..=2).contains(&wait));
        assert!(l.take("other", AUTH_IP).is_ok());
        for _ in 0..MAX_401_PER_MINUTE {
            assert!(l.unauth_blocked("x").is_none());
            l.note_401("x");
        }
        assert!(l.unauth_blocked("x").is_some());
    }
}
