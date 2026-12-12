//! Serializable view types handed to the desktop UI.

use crate::error::ErrorView;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub running: bool,
    pub ip: Option<String>,
    pub port: u16,
    pub url: Option<String>,
    pub error: Option<ErrorView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdapterView {
    pub name: String,
    pub ip: String,
    pub recommended: bool,
    /// `lan`, `virtual` or `linkLocal`
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingView {
    pub url: String,
    pub code: String,
    pub expires_in_secs: u64,
    pub qr_svg: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub id: String,
    pub name: String,
    pub created_at: u64,
    pub last_seen: Option<u64>,
    pub last_ip: Option<String>,
    pub connected: bool,
    pub profile_id: String,
    pub profile_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub bind_ip: Option<String>,
    pub port: u16,
    pub language: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub id: String,
    pub ok: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FirewallView {
    pub rule_name: String,
    pub rule_exists: bool,
    /// `Private`, `Public`, `DomainAuthenticated` or `None` when unknown.
    pub network_category: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupReport {
    /// `fresh`, `ok`, `recoveredFromBackup` or `reset`
    pub config: String,
    pub devices: String,
    pub data_dir: String,
}
