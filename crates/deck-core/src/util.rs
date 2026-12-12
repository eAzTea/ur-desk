use std::fmt;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;

/// A string that must never end up in logs.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(s: impl Into<String>) -> Self {
        Secret(s.into())
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
    pub fn matches(&self, other: &str) -> bool {
        self.0.as_bytes().ct_eq(other.as_bytes()).into()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([redacted])")
    }
}

/// Injectable monotonic clock so expiry logic can be tested without sleeping.
pub type Clock = Arc<dyn Fn() -> Instant + Send + Sync>;

pub fn system_clock() -> Clock {
    Arc::new(Instant::now)
}

pub fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn now_unix_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

fn fill(buf: &mut [u8]) {
    getrandom::fill(buf).expect("operating system random number generator failed");
}

/// Random hex string from `bytes` bytes of OS entropy.
pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    fill(&mut buf);
    hex::encode(buf)
}

/// Uniformly distributed number in `0..max` (rejection sampling, no modulo bias).
pub fn random_below(max: u32) -> u32 {
    assert!(max > 0);
    let limit = u32::MAX - (u32::MAX % max);
    loop {
        let mut b = [0u8; 4];
        fill(&mut b);
        let v = u32::from_le_bytes(b);
        if v < limit {
            return v % max;
        }
    }
}

pub fn random_digits(n: usize) -> String {
    (0..n).map(|_| char::from(b'0' + random_below(10) as u8)).collect()
}

pub fn sha256_hex(input: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(input.as_bytes()))
}

/// Human-supplied device names: trimmed, control characters removed, limited length.
pub fn sanitize_name(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw.chars().filter(|c| !c.is_control()).collect();
    let cleaned: String = cleaned.trim().chars().take(40).collect();
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}
