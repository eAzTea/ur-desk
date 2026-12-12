//! Paired devices. A device is remembered (with its own profile) until the user removes it.
//! Only a SHA-256 hash of the long-lived token is stored.

use crate::storage::{LoadError, LoadStatus, Store};
use crate::util::{now_unix, random_hex, sha256_hex};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

pub const DEVICES_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub token_hash: String,
    pub created_at: u64,
    #[serde(default)]
    pub last_seen: Option<u64>,
    #[serde(default)]
    pub last_ip: Option<String>,
    /// Profile shown on this device.
    pub profile_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DevicesFile {
    schema_version: u32,
    devices: Vec<Device>,
}

pub struct DeviceStore {
    file: RwLock<DevicesFile>,
    store: Store,
}

impl DeviceStore {
    pub fn load(path: std::path::PathBuf, backup_dir: std::path::PathBuf) -> Result<(Self, LoadStatus), LoadError> {
        let store = Store::new(path, backup_dir);
        let (file, status) = store.load(DEVICES_SCHEMA_VERSION, &[], || DevicesFile {
            schema_version: DEVICES_SCHEMA_VERSION,
            devices: vec![],
        })?;
        Ok((Self { file: RwLock::new(file), store }, status))
    }

    fn persist(&self, file: &DevicesFile) {
        if let Err(e) = self.store.save(file) {
            tracing::error!(error = %e, "could not save devices");
        }
    }

    /// Creates a device and returns it together with its plain token (shown to the phone exactly once).
    pub fn add(&self, name: &str, profile_id: &str, ip: Option<String>) -> (Device, String) {
        let token = random_hex(32);
        let device = Device {
            id: format!("dev-{}", random_hex(8)),
            name: name.to_string(),
            token_hash: sha256_hex(&token),
            created_at: now_unix(),
            last_seen: None,
            last_ip: ip,
            profile_id: profile_id.to_string(),
        };
        let mut f = self.file.write();
        f.devices.push(device.clone());
        self.persist(&f);
        (device, token)
    }

    pub fn authenticate(&self, token: &str) -> Option<Device> {
        let hash = sha256_hex(token);
        self.file.read().devices.iter().find(|d| d.token_hash == hash).cloned()
    }

    pub fn get(&self, id: &str) -> Option<Device> {
        self.file.read().devices.iter().find(|d| d.id == id).cloned()
    }

    pub fn list(&self) -> Vec<Device> {
        self.file.read().devices.clone()
    }

    pub fn touch(&self, id: &str, ip: Option<String>) {
        let mut f = self.file.write();
        if let Some(d) = f.devices.iter_mut().find(|d| d.id == id) {
            d.last_seen = Some(now_unix());
            d.last_ip = ip;
            self.persist(&f);
        }
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut f = self.file.write();
        let before = f.devices.len();
        f.devices.retain(|d| d.id != id);
        let changed = f.devices.len() != before;
        if changed {
            self.persist(&f);
        }
        changed
    }

    pub fn rename(&self, id: &str, name: &str) -> bool {
        let mut f = self.file.write();
        match f.devices.iter_mut().find(|d| d.id == id) {
            Some(d) => {
                d.name = name.to_string();
                self.persist(&f);
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(dir: &std::path::Path) -> DeviceStore {
        DeviceStore::load(dir.join("devices.json"), dir.join("backups")).unwrap().0
    }

    #[test]
    fn token_authenticates_and_is_stored_hashed() {
        let d = tempfile::tempdir().unwrap();
        let s = store(d.path());
        let (dev, token) = s.add("Phone", "p1", None);
        assert_eq!(s.authenticate(&token).unwrap().id, dev.id);
        assert!(s.authenticate("wrong").is_none());
        let raw = std::fs::read_to_string(d.path().join("devices.json")).unwrap();
        assert!(!raw.contains(&token), "plain token must never be written to disk");
    }

    #[test]
    fn devices_survive_restart_and_can_be_removed() {
        let d = tempfile::tempdir().unwrap();
        let token = {
            let s = store(d.path());
            s.add("Phone", "p1", Some("192.168.1.5".into())).1
        };
        let s = store(d.path());
        let dev = s.authenticate(&token).expect("remembered after restart");
        assert_eq!(dev.profile_id, "p1");
        assert!(s.remove(&dev.id));
        assert!(s.authenticate(&token).is_none());
    }
}
