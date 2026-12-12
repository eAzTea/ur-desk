//! Network adapter discovery and ranking.

use std::net::{IpAddr, Ipv4Addr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterKind {
    Lan,
    Virtual,
    LinkLocal,
}

impl AdapterKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            AdapterKind::Lan => "lan",
            AdapterKind::Virtual => "virtual",
            AdapterKind::LinkLocal => "linkLocal",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Adapter {
    pub name: String,
    pub ip: Ipv4Addr,
    pub score: i32,
    pub kind: AdapterKind,
}

const VIRTUAL_HINTS: [&str; 11] = [
    "vethernet", "wsl", "hyper-v", "virtualbox", "vmware", "vpn", "tailscale", "zerotier", "docker", "host-only",
    "loopback",
];

pub fn score(name: &str, ip: Ipv4Addr) -> (i32, AdapterKind) {
    let lower = name.to_lowercase();
    let o = ip.octets();
    let mut score = if ip.is_link_local() {
        0
    } else if o[0] == 192 && o[1] == 168 {
        100
    } else if o[0] == 10 {
        80
    } else if o[0] == 172 && (16..=31).contains(&o[1]) {
        70
    } else {
        10
    };
    let mut kind = if ip.is_link_local() { AdapterKind::LinkLocal } else { AdapterKind::Lan };
    if VIRTUAL_HINTS.iter().any(|h| lower.contains(h)) {
        score -= 60;
        if kind == AdapterKind::Lan {
            kind = AdapterKind::Virtual;
        }
    }
    if lower.contains("wi-fi") || lower.contains("wlan") || lower.contains("wireless") {
        score += 10;
    } else if lower.contains("ethernet") {
        score += 5;
    }
    (score, kind)
}

/// Every IPv4 address of this PC, including loopback.
pub fn local_ips() -> Vec<Ipv4Addr> {
    if_addrs::get_if_addrs()
        .map(|list| {
            list.into_iter()
                .filter_map(|i| match i.ip() {
                    IpAddr::V4(v4) => Some(v4),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Candidate adapters for the phone server, best first. Loopback is never listed.
pub fn list_adapters() -> Vec<Adapter> {
    let mut v: Vec<Adapter> = if_addrs::get_if_addrs()
        .map(|list| {
            list.into_iter()
                .filter(|i| !i.is_loopback())
                .filter_map(|i| match i.ip() {
                    IpAddr::V4(ip) => {
                        let (score, kind) = score(&i.name, ip);
                        Some(Adapter { name: i.name, ip, score, kind })
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));
    v
}

/// The adapter we would pick without asking: best-ranked real LAN address.
pub fn recommended(adapters: &[Adapter]) -> Option<&Adapter> {
    adapters.first().filter(|a| a.score >= 50)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_beats_virtual_adapters() {
        let (wifi, _) = score("Wi-Fi", Ipv4Addr::new(192, 168, 1, 20));
        let (wsl, kind) = score("vEthernet (WSL)", Ipv4Addr::new(172, 24, 0, 1));
        assert!(wifi > wsl);
        assert_eq!(kind, AdapterKind::Virtual);
    }

    #[test]
    fn link_local_is_never_recommended() {
        let (s, kind) = score("Ethernet", Ipv4Addr::new(169, 254, 3, 4));
        assert_eq!(kind, AdapterKind::LinkLocal);
        assert!(s < 50);
    }
}
