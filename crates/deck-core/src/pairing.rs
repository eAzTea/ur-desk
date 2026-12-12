//! One-time pairing: QR token / 6-digit code -> pending request -> confirmation on the PC.

use crate::util::{random_below, random_digits, random_hex, sanitize_name, system_clock, Clock, Secret};
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

pub const SESSION_TTL: Duration = Duration::from_secs(120);
pub const HIDDEN_SESSION_TTL: Duration = Duration::from_secs(30);
pub const PENDING_TTL: Duration = Duration::from_secs(60);
pub const MAX_CODE_ATTEMPTS: u8 = 5;
const FAIL_WINDOW: Duration = Duration::from_secs(60);
const FAIL_LIMIT: u32 = 10;
const BLOCK_FOR: Duration = Duration::from_secs(60);

#[derive(Debug)]
pub enum Decision {
    Approved { token: Secret, device_name: String },
    Denied,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingInfo {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub user_agent: String,
    pub verify: String,
    pub expires_in_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairError {
    Invalid,
    Expired,
    RateLimited { retry_after_secs: u64 },
}

impl PairError {
    pub fn code(&self) -> &'static str {
        match self {
            PairError::Invalid => "invalid",
            PairError::Expired => "expired",
            PairError::RateLimited { .. } => "rateLimited",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PairingSecrets {
    pub token: String,
    pub code: String,
    pub expires_in_secs: u64,
}

struct Session {
    token: Secret,
    code: Secret,
    expires: Instant,
    code_attempts: u8,
}

struct Pending {
    id: String,
    name: String,
    ip: String,
    user_agent: String,
    verify: String,
    created: Instant,
    internal: bool,
    tx: oneshot::Sender<Decision>,
}

#[derive(Default)]
struct Fail {
    count: u32,
    window_start: Option<Instant>,
    blocked_until: Option<Instant>,
}

#[derive(Default)]
struct Inner {
    visible: Option<Session>,
    hidden: Vec<Session>,
    pending: HashMap<String, Pending>,
    failures: HashMap<IpAddr, Fail>,
}

pub struct Redeemed {
    pub id: String,
    pub verify: String,
    pub internal: bool,
    pub rx: oneshot::Receiver<Decision>,
}

pub struct TakenPending {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub internal: bool,
    pub tx: oneshot::Sender<Decision>,
}

pub struct PairingManager {
    inner: Mutex<Inner>,
    clock: Clock,
}

fn new_session(now: Instant, ttl: Duration) -> Session {
    Session {
        token: Secret::new(random_hex(16)),
        code: Secret::new(random_digits(6)),
        expires: now + ttl,
        code_attempts: 0,
    }
}

fn is_code(s: &str) -> bool {
    s.len() == 6 && s.bytes().all(|b| b.is_ascii_digit())
}

impl Inner {
    fn prune(&mut self, now: Instant) {
        if self.visible.as_ref().is_some_and(|s| s.expires <= now) {
            self.visible = None;
        }
        self.hidden.retain(|s| s.expires > now);
        self.pending.retain(|_, p| now.duration_since(p.created) < PENDING_TTL);
        self.failures.retain(|_, f| {
            f.blocked_until.is_some_and(|b| b > now)
                || f.window_start.is_some_and(|w| now.duration_since(w) < FAIL_WINDOW)
        });
    }

    fn record_failure(&mut self, ip: IpAddr, now: Instant) {
        let f = self.failures.entry(ip).or_default();
        if f.window_start.is_none_or(|w| now.duration_since(w) >= FAIL_WINDOW) {
            f.window_start = Some(now);
            f.count = 0;
        }
        f.count += 1;
        if f.count >= FAIL_LIMIT {
            f.blocked_until = Some(now + BLOCK_FOR);
        }
    }
}

impl Default for PairingManager {
    fn default() -> Self {
        Self::new(system_clock())
    }
}

impl PairingManager {
    pub fn new(clock: Clock) -> Self {
        Self { inner: Mutex::new(Inner::default()), clock }
    }

    /// The session currently shown on the PC (QR + code). Creates a fresh one when none is valid.
    pub fn current(&self) -> PairingSecrets {
        let now = (self.clock)();
        let mut g = self.inner.lock();
        g.prune(now);
        let s = g.visible.get_or_insert_with(|| new_session(now, SESSION_TTL));
        PairingSecrets {
            token: s.token.expose().to_string(),
            code: s.code.expose().to_string(),
            expires_in_secs: s.expires.saturating_duration_since(now).as_secs(),
        }
    }

    /// A short-lived session that never shows up in the UI; used by the built-in self-test.
    pub fn issue_hidden(&self) -> String {
        let now = (self.clock)();
        let mut g = self.inner.lock();
        let s = new_session(now, HIDDEN_SESSION_TTL);
        let token = s.token.expose().to_string();
        g.hidden.push(s);
        token
    }

    pub fn redeem(&self, secret: &str, name: &str, ip: IpAddr, user_agent: &str) -> Result<Redeemed, PairError> {
        let now = (self.clock)();
        let mut g = self.inner.lock();
        g.prune(now);

        if let Some(until) = g.failures.get(&ip).and_then(|f| f.blocked_until).filter(|b| *b > now) {
            return Err(PairError::RateLimited { retry_after_secs: until.duration_since(now).as_secs() + 1 });
        }

        let secret = secret.trim();
        let by_secret = |s: &Session| s.token.matches(secret) || (is_code(secret) && s.code.matches(secret));

        let (internal, matched) = if g.visible.as_ref().is_some_and(by_secret) {
            (false, true)
        } else if g.hidden.iter().any(by_secret) {
            (true, true)
        } else {
            (false, false)
        };

        if !matched {
            let had_live = g.visible.is_some() || !g.hidden.is_empty();
            if is_code(secret) {
                // Guessing codes burns attempts of every live session; too many kills the session.
                if let Some(s) = g.visible.as_mut() {
                    s.code_attempts += 1;
                }
                for s in g.hidden.iter_mut() {
                    s.code_attempts += 1;
                }
                if g.visible.as_ref().is_some_and(|s| s.code_attempts >= MAX_CODE_ATTEMPTS) {
                    g.visible = None;
                }
                g.hidden.retain(|s| s.code_attempts < MAX_CODE_ATTEMPTS);
            }
            g.record_failure(ip, now);
            return Err(if had_live { PairError::Invalid } else { PairError::Expired });
        }

        // One-time use: the matched session is consumed.
        if internal {
            if let Some(i) = g.hidden.iter().position(by_secret) {
                g.hidden.remove(i);
            }
        } else {
            g.visible = None;
        }
        g.failures.remove(&ip);

        let id = format!("pr-{}", random_hex(6));
        let verify = format!("{:02}", 10 + random_below(90));
        let (tx, rx) = oneshot::channel();
        g.pending.insert(
            id.clone(),
            Pending {
                id: id.clone(),
                name: sanitize_name(name, "Phone"),
                ip: ip.to_string(),
                user_agent: user_agent.chars().filter(|c| !c.is_control()).take(200).collect(),
                verify: verify.clone(),
                created: now,
                internal,
                tx,
            },
        );
        Ok(Redeemed { id, verify, internal, rx })
    }

    /// Requests awaiting confirmation on the PC (internal self-test requests are not listed).
    pub fn pending(&self) -> Vec<PendingInfo> {
        let now = (self.clock)();
        let mut g = self.inner.lock();
        g.prune(now);
        let mut list: Vec<PendingInfo> = g
            .pending
            .values()
            .filter(|p| !p.internal)
            .map(|p| PendingInfo {
                id: p.id.clone(),
                name: p.name.clone(),
                ip: p.ip.clone(),
                user_agent: p.user_agent.clone(),
                verify: p.verify.clone(),
                expires_in_secs: PENDING_TTL.saturating_sub(now.duration_since(p.created)).as_secs(),
            })
            .collect();
        list.sort_by(|a, b| a.id.cmp(&b.id));
        list
    }

    pub fn take(&self, id: &str) -> Option<TakenPending> {
        let now = (self.clock)();
        let mut g = self.inner.lock();
        g.prune(now);
        g.pending.remove(id).map(|p| TakenPending { id: p.id, name: p.name, ip: p.ip, internal: p.internal, tx: p.tx })
    }

    pub fn take_internal(&self) -> Option<TakenPending> {
        let now = (self.clock)();
        let mut g = self.inner.lock();
        g.prune(now);
        let id = g.pending.values().find(|p| p.internal).map(|p| p.id.clone())?;
        g.pending.remove(&id).map(|p| TakenPending { id: p.id, name: p.name, ip: p.ip, internal: p.internal, tx: p.tx })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    struct FakeClock {
        base: Instant,
        offset_ms: AtomicU64,
    }

    fn manager() -> (PairingManager, Arc<FakeClock>) {
        let fc = Arc::new(FakeClock { base: Instant::now(), offset_ms: AtomicU64::new(0) });
        let c = fc.clone();
        let clock: Clock = Arc::new(move || c.base + Duration::from_millis(c.offset_ms.load(Ordering::SeqCst)));
        (PairingManager::new(clock), fc)
    }

    fn advance(fc: &FakeClock, d: Duration) {
        fc.offset_ms.fetch_add(d.as_millis() as u64, Ordering::SeqCst);
    }

    fn ip(n: u8) -> IpAddr {
        IpAddr::from([192, 168, 1, n])
    }

    #[test]
    fn token_pairs_once_only() {
        let (m, _) = manager();
        let s = m.current();
        assert!(m.redeem(&s.token, "Phone", ip(2), "ua").is_ok());
        assert!(m.redeem(&s.token, "Phone", ip(2), "ua").is_err(), "token must be single-use");
    }

    #[test]
    fn code_works_and_is_single_use() {
        let (m, _) = manager();
        let s = m.current();
        assert!(m.redeem(&s.code, "Phone", ip(2), "ua").is_ok());
        assert!(m.redeem(&s.code, "Phone", ip(2), "ua").is_err());
    }

    #[test]
    fn expires_after_two_minutes() {
        let (m, fc) = manager();
        let s = m.current();
        advance(&fc, Duration::from_secs(119));
        assert!(m.current().token == s.token, "still valid before expiry");
        advance(&fc, Duration::from_secs(2));
        assert_eq!(m.redeem(&s.token, "Phone", ip(2), "ua").err(), Some(PairError::Expired));
        assert_ne!(m.current().token, s.token, "a fresh session is issued after expiry");
    }

    #[test]
    fn wrong_codes_are_limited_per_session() {
        let (m, _) = manager();
        let s = m.current();
        let wrong = if s.code == "000000" { "000001" } else { "000000" };
        for i in 0..MAX_CODE_ATTEMPTS {
            assert!(m.redeem(wrong, "P", ip(10 + i), "ua").is_err());
        }
        // The right code no longer works: the session was invalidated by the guesses.
        assert!(m.redeem(&s.code, "P", ip(99), "ua").is_err());
    }

    #[test]
    fn ip_is_rate_limited_then_released() {
        let (m, fc) = manager();
        let _ = m.current();
        for _ in 0..FAIL_LIMIT {
            let _ = m.redeem("ffffffffffffffffffffffffffffffff", "P", ip(7), "ua");
        }
        let s = m.current();
        assert!(matches!(m.redeem(&s.token, "P", ip(7), "ua"), Err(PairError::RateLimited { .. })));
        advance(&fc, BLOCK_FOR + Duration::from_secs(1));
        let s = m.current();
        assert!(m.redeem(&s.token, "P", ip(7), "ua").is_ok());
    }

    #[test]
    fn pending_is_listed_and_expires() {
        let (m, fc) = manager();
        let s = m.current();
        let r = m.redeem(&s.token, "  My\u{0007} iPhone ", ip(2), "ua").unwrap();
        let list = m.pending();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "My iPhone");
        assert_eq!(list[0].verify, r.verify);
        advance(&fc, PENDING_TTL + Duration::from_secs(1));
        assert!(m.pending().is_empty());
    }

    #[test]
    fn hidden_sessions_stay_out_of_the_ui() {
        let (m, _) = manager();
        let secret = m.issue_hidden();
        let r = m.redeem(&secret, "selftest", ip(2), "ua").unwrap();
        assert!(r.internal);
        assert!(m.pending().is_empty());
        assert!(m.take_internal().is_some());
    }

    #[test]
    fn secrets_are_not_printed_by_debug() {
        let s = Secret::new("super-secret");
        assert!(!format!("{s:?}").contains("super-secret"));
    }
}
