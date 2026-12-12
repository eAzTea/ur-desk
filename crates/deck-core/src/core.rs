//! The application core: owns config, devices, pairing, registry and the phone server.

use crate::actions::{Action, ActionInfo, Registry};
use crate::devices::{Device, DeviceStore};
use crate::error::{CoreError, ServerError};
use crate::hub::Hub;
use crate::pairing::{Decision, PairError, PairingManager, PendingInfo, Redeemed};
use crate::paths::DataDir;
use crate::server::{self, ServerHandle};
use crate::storage::{LoadStatus, Store};
use crate::util::Secret;
use crate::views::*;
use crate::{firewall, net};
use deck_protocol::model::{Config, ObsSettings, CONFIG_SCHEMA_VERSION};
use deck_protocol::wire::{InputKind, PublicProfile, ServerMsg};
use parking_lot::RwLock;
use serde::Serialize;
use serde_json::Value;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, Mutex};

/// Notifications for the desktop UI. The UI re-reads the affected state when it receives one.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CoreEvent {
    PairingRequested { id: String },
    PairingChanged,
    DevicesChanged,
    ServerChanged,
    ConfigChanged,
}

#[derive(Debug, Clone, Default)]
pub struct CoreOptions {
    /// Allow binding to 127.0.0.1 (used by the headless test server only).
    pub allow_loopback: bool,
}

struct ServerSlot {
    handle: Option<ServerHandle>,
    error: Option<ServerError>,
}

struct Inner {
    data: DataDir,
    options: CoreOptions,
    config: RwLock<Config>,
    config_store: Store,
    devices: DeviceStore,
    pairing: PairingManager,
    registry: Registry,
    hub: Hub,
    events: broadcast::Sender<CoreEvent>,
    server: Mutex<ServerSlot>,
    selftest_running: std::sync::atomic::AtomicBool,
    report: StartupReport,
}

#[derive(Clone)]
pub struct Core {
    inner: Arc<Inner>,
}

fn status_str(s: LoadStatus) -> &'static str {
    match s {
        LoadStatus::Fresh => "fresh",
        LoadStatus::Ok => "ok",
        LoadStatus::RecoveredFromBackup => "recoveredFromBackup",
        LoadStatus::Reset => "reset",
    }
}

impl Core {
    pub fn new(data: DataDir, registry: Registry, options: CoreOptions) -> Result<Self, CoreError> {
        let config_store = Store::new(data.config_file(), data.backups_dir());
        let (mut config, cfg_status) = config_store.load::<Config>(CONFIG_SCHEMA_VERSION, &[], Config::seed)?;
        let (devices, dev_status) = DeviceStore::load(data.devices_file(), data.backups_dir())?;

        let mut dirty = cfg_status != LoadStatus::Ok;
        if config.settings.bind_ip.is_none() {
            let adapters = net::list_adapters();
            if let Some(a) = net::recommended(&adapters) {
                config.settings.bind_ip = Some(a.ip.to_string());
                dirty = true;
            }
        }
        if dirty {
            config_store.save(&config)?;
        }

        let (events, _) = broadcast::channel(64);
        let report = StartupReport {
            config: status_str(cfg_status).into(),
            devices: status_str(dev_status).into(),
            data_dir: data.root().display().to_string(),
        };
        Ok(Core {
            inner: Arc::new(Inner {
                data,
                options,
                config: RwLock::new(config),
                config_store,
                devices,
                pairing: PairingManager::default(),
                registry,
                hub: Hub::default(),
                events,
                server: Mutex::new(ServerSlot { handle: None, error: None }),
                selftest_running: Default::default(),
                report,
            }),
        })
    }

    pub fn data_dir(&self) -> &DataDir {
        &self.inner.data
    }
    pub fn report(&self) -> &StartupReport {
        &self.inner.report
    }
    pub fn hub(&self) -> &Hub {
        &self.inner.hub
    }
    pub fn subscribe(&self) -> broadcast::Receiver<CoreEvent> {
        self.inner.events.subscribe()
    }
    fn emit(&self, e: CoreEvent) {
        let _ = self.inner.events.send(e);
    }
    pub fn notify_devices_changed(&self) {
        self.emit(CoreEvent::DevicesChanged);
    }
    pub fn config_snapshot(&self) -> Config {
        self.inner.config.read().clone()
    }

    /// Ids of all registered actions, sorted.
    pub fn action_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.inner.registry.ids().into_iter().map(String::from).collect();
        ids.sort();
        ids
    }

    /// Everything the editor needs to offer actions and build their forms.
    pub fn action_catalog(&self) -> Vec<ActionInfo> {
        self.inner.registry.catalog()
    }

    /// Runs an action once from the editor ("Test action"). Errors are `code|detail`.
    pub async fn test_action(&self, action_type: &str, params: Value) -> Result<(), String> {
        let action = self.inner.registry.get(action_type).ok_or("actionUnavailable|".to_string())?;
        let fail = |e: crate::actions::ActionError| format!("{}|{}", e.code, e.detail.unwrap_or_default());
        action.validate(&params).map_err(fail)?;
        let ctx = crate::actions::ActionCtx { device_id: "desktop".into() };
        action.execute(ctx, params, InputKind::Tap).await.map_err(fail)
    }

    /// Replaces the layout: validates, persists atomically and pushes the new profile to every
    /// connected phone. The desktop settings (network, language) are kept from the stored config.
    /// Action parameters are not checked here: a half-filled button must still be saved, and the
    /// action reports invalid parameters itself when it runs.
    pub fn replace_layout(&self, mut new: Config) -> Result<(), String> {
        new.validate()?;
        {
            let mut cfg = self.inner.config.write();
            new.settings = cfg.settings.clone();
            if *cfg == new {
                return Ok(());
            }
            let old = std::mem::replace(&mut *cfg, new);
            if let Err(e) = self.inner.config_store.save(&*cfg) {
                *cfg = old;
                return Err(format!("could not save the configuration: {e}"));
            }
        }
        for id in self.inner.hub.connected_devices() {
            if let Some(device) = self.inner.devices.get(&id) {
                let profile = self.public_profile_for(&device);
                self.inner.hub.send_to_device(&id, ServerMsg::Profile { profile });
            }
        }
        self.emit(CoreEvent::ConfigChanged);
        Ok(())
    }

    fn save_config(&self) -> std::io::Result<()> {
        let cfg = self.inner.config.read().clone();
        self.inner.config_store.save(&cfg)
    }

    pub fn obs_settings(&self) -> ObsSettings {
        self.inner.config.read().settings.obs.clone()
    }

    pub fn set_obs_settings(&self, obs: ObsSettings) -> Result<(), String> {
        if obs.host.trim().is_empty() || obs.host.len() > 253 || obs.host.chars().any(|c| c.is_whitespace() || c == '/') {
            return Err("invalid OBS host".into());
        }
        if obs.port == 0 || obs.password.len() > 256 {
            return Err("invalid OBS port or password".into());
        }
        self.inner.config.write().settings.obs = obs;
        self.save_config().map_err(|e| format!("could not save the configuration: {e}"))
    }

    // ---- network / server ----

    pub fn settings(&self) -> SettingsView {
        let s = self.inner.config.read().settings.clone();
        SettingsView { bind_ip: s.bind_ip, port: s.port, language: s.language }
    }

    pub fn adapters(&self) -> Vec<AdapterView> {
        let list = net::list_adapters();
        let rec = net::recommended(&list).map(|a| a.ip);
        list.into_iter()
            .map(|a| AdapterView {
                recommended: Some(a.ip) == rec,
                kind: a.kind.as_str().into(),
                name: a.name,
                ip: a.ip.to_string(),
            })
            .collect()
    }

    fn resolve_bind_ip(&self) -> Result<IpAddr, ServerError> {
        let configured = self.inner.config.read().settings.bind_ip.clone();
        let present = net::local_ips();
        match configured {
            Some(s) => {
                let ip: std::net::Ipv4Addr = s.parse().map_err(|_| ServerError::AddressUnavailable(s.clone()))?;
                let loopback_ok = ip.is_loopback() && self.inner.options.allow_loopback;
                if (ip.is_loopback() && !loopback_ok) || !present.contains(&ip) {
                    return Err(ServerError::AddressUnavailable(s));
                }
                Ok(IpAddr::V4(ip))
            }
            None => {
                let adapters = net::list_adapters();
                net::recommended(&adapters).map(|a| IpAddr::V4(a.ip)).ok_or(ServerError::NoNetwork)
            }
        }
    }

    pub async fn start_server(&self) -> ServerStatus {
        {
            let mut slot = self.inner.server.lock().await;
            if slot.handle.is_none() {
                let port = self.inner.config.read().settings.port;
                let mut result = match self.resolve_bind_ip() {
                    Ok(ip) => server::start(self.clone(), ip, port).await,
                    Err(e) => Err(e),
                };
                // The PC got another address (DHCP, other Wi-Fi): follow the recommended adapter so
                // the QR code on screen is valid again. Phones have to pair again on the new URL.
                if matches!(result, Err(ServerError::AddressUnavailable(_))) && !self.inner.options.allow_loopback {
                    if let Some(a) = net::recommended(&net::list_adapters()) {
                        tracing::warn!(new = %a.ip, "configured address is gone; switching to the recommended adapter");
                        self.inner.config.write().settings.bind_ip = Some(a.ip.to_string());
                        if let Err(e) = self.save_config() {
                            tracing::error!(error = %e, "could not save the new address");
                        }
                        result = server::start(self.clone(), IpAddr::V4(a.ip), port).await;
                    }
                }
                match result {
                    Ok(h) => {
                        slot.handle = Some(h);
                        slot.error = None;
                    }
                    Err(e) => {
                        tracing::error!(error = %e, "phone server could not start");
                        slot.error = Some(e);
                    }
                }
            }
        }
        self.emit(CoreEvent::ServerChanged);
        self.server_status().await
    }

    pub async fn stop_server(&self) {
        let handle = self.inner.server.lock().await.handle.take();
        if let Some(h) = handle {
            h.stop().await;
        }
    }

    pub async fn server_status(&self) -> ServerStatus {
        let slot = self.inner.server.lock().await;
        let port = self.inner.config.read().settings.port;
        match &slot.handle {
            Some(h) => ServerStatus {
                running: true,
                ip: Some(h.addr.ip().to_string()),
                port: h.addr.port(),
                url: Some(format!("http://{}", h.addr)),
                error: None,
            },
            None => ServerStatus { running: false, ip: None, port, url: None, error: slot.error.as_ref().map(|e| e.view()) },
        }
    }

    /// Persists the chosen address/port and restarts the server on it.
    pub async fn set_network(&self, bind_ip: Option<String>, port: u16) -> Result<ServerStatus, CoreError> {
        if port < 1024 {
            return Err(CoreError::Other("port must be 1024 or higher".into()));
        }
        {
            let mut cfg = self.inner.config.write();
            cfg.settings.bind_ip = bind_ip;
            cfg.settings.port = port;
        }
        self.save_config()?;
        self.stop_server().await;
        Ok(self.start_server().await)
    }

    /// Watches for the bound address disappearing (Wi-Fi change, VPN toggle, ...) and moves the server to the current one.
    pub fn spawn_network_watch(&self) {
        let core = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(5)).await;
                let bound = {
                    let slot = core.inner.server.lock().await;
                    slot.handle.as_ref().map(|h| h.addr.ip())
                };
                if let Some(IpAddr::V4(ip)) = bound {
                    if !net::local_ips().contains(&ip) {
                        tracing::warn!(%ip, "bound address disappeared; restarting the phone server");
                        core.stop_server().await;
                        core.start_server().await;
                    }
                } else if matches!(core.inner.server.lock().await.error, Some(ServerError::AddressUnavailable(_))) {
                    core.start_server().await;
                }
            }
        });
    }

    pub async fn firewall_status(&self) -> FirewallView {
        let status = self.server_status().await;
        let port = status.port;
        let category = match status.ip.as_deref().and_then(|s| s.parse::<IpAddr>().ok()) {
            Some(ip) if !ip.is_loopback() => firewall::network_category(ip).await,
            _ => None,
        };
        FirewallView { rule_name: firewall::rule_name(port), rule_exists: firewall::rule_exists(port).await, network_category: category }
    }

    pub async fn add_firewall_rule(&self) -> Result<(), String> {
        let port = self.server_status().await.port;
        firewall::add_rule(port).await
    }

    // ---- pairing ----

    pub async fn pairing_view(&self) -> Option<PairingView> {
        let status = self.server_status().await;
        let url = status.url?;
        let s = self.inner.pairing.current();
        let qr_svg = render_qr(&format!("{url}/#t={}", s.token));
        Some(PairingView { url, code: s.code, expires_in_secs: s.expires_in_secs, qr_svg })
    }

    pub fn begin_pairing(&self, secret: &str, name: &str, ip: IpAddr, ua: &str) -> Result<Redeemed, PairError> {
        let r = self.inner.pairing.redeem(secret, name, ip, ua)?;
        if !r.internal {
            self.emit(CoreEvent::PairingChanged);
            self.emit(CoreEvent::PairingRequested { id: r.id.clone() });
        }
        Ok(r)
    }

    pub fn pending_pairings(&self) -> Vec<PendingInfo> {
        self.inner.pairing.pending()
    }

    pub fn confirm_pairing(&self, id: &str) -> bool {
        match self.inner.pairing.take(id) {
            Some(p) => {
                self.finish_pairing(p);
                true
            }
            None => false,
        }
    }

    pub(crate) fn confirm_internal_pairing(&self) -> bool {
        match self.inner.pairing.take_internal() {
            Some(p) => {
                self.finish_pairing(p);
                true
            }
            None => false,
        }
    }

    fn finish_pairing(&self, p: crate::pairing::TakenPending) {
        let profile_id = self.inner.config.read().default_profile().map(|p| p.id.clone()).unwrap_or_default();
        let (device, token) = self.inner.devices.add(&p.name, &profile_id, Some(p.ip.clone()));
        tracing::info!(device = %device.name, "device paired");
        let _ = p.tx.send(Decision::Approved { token: Secret::new(token), device_name: device.name });
        self.emit(CoreEvent::PairingChanged);
        self.emit(CoreEvent::DevicesChanged);
    }

    pub fn deny_pairing(&self, id: &str) -> bool {
        match self.inner.pairing.take(id) {
            Some(p) => {
                let _ = p.tx.send(Decision::Denied);
                self.emit(CoreEvent::PairingChanged);
                true
            }
            None => false,
        }
    }

    pub(crate) fn issue_hidden_pairing_secret(&self) -> String {
        self.inner.pairing.issue_hidden()
    }

    // ---- devices ----

    pub fn authenticate(&self, token: &str, ip: IpAddr) -> Option<Device> {
        let d = self.inner.devices.authenticate(token)?;
        self.inner.devices.touch(&d.id, Some(ip.to_string()));
        Some(d)
    }

    pub fn devices(&self) -> Vec<DeviceView> {
        let connected = self.inner.hub.connected_devices();
        let cfg = self.inner.config.read();
        let mut list: Vec<DeviceView> = self
            .inner
            .devices
            .list()
            .into_iter()
            .map(|d| DeviceView {
                connected: connected.contains(&d.id),
                profile_name: cfg.profile(&d.profile_id).map(|p| p.name.clone()),
                id: d.id,
                name: d.name,
                created_at: d.created_at,
                last_seen: d.last_seen,
                last_ip: d.last_ip,
                profile_id: d.profile_id,
            })
            .collect();
        list.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.last_seen.cmp(&a.last_seen)));
        list
    }

    pub fn remove_device(&self, id: &str) -> bool {
        let removed = self.inner.devices.remove(id);
        if removed {
            self.inner.hub.kick_device(id);
            self.emit(CoreEvent::DevicesChanged);
        }
        removed
    }

    pub fn rename_device(&self, id: &str, name: &str) -> bool {
        let name = crate::util::sanitize_name(name, "Phone");
        let ok = self.inner.devices.rename(id, &name);
        if ok {
            self.emit(CoreEvent::DevicesChanged);
        }
        ok
    }

    // ---- phone view and input ----

    pub fn public_profile_for(&self, device: &Device) -> PublicProfile {
        let cfg = self.inner.config.read();
        let profile = cfg.profile(&device.profile_id).or_else(|| cfg.default_profile()).expect("config has a profile");
        PublicProfile::from(profile)
    }

    /// Maps a phone input to the configured action. Errors are stable codes sent back in the ack.
    pub fn resolve_action(
        &self,
        device_id: &str,
        element_id: &str,
        kind: InputKind,
    ) -> Result<(Arc<dyn Action>, Value), &'static str> {
        let device = self.inner.devices.get(device_id).ok_or("unauthorized")?;
        let cfg = self.inner.config.read();
        let profile = cfg.profile(&device.profile_id).or_else(|| cfg.default_profile()).ok_or("unknownElement")?;
        let element = profile.find_element(element_id).ok_or("unknownElement")?;
        let b = &element.bindings;
        let inst = match kind {
            InputKind::Tap => b.on_tap.as_ref(),
            InputKind::LongPress => b.on_long_press.as_ref(),
            InputKind::Down => b.on_press.as_ref(),
            InputKind::Up => b.on_release.as_ref(),
        }
        .ok_or("noAction")?;
        let action = self.inner.registry.get(&inst.action_type).ok_or("actionUnavailable")?;
        action.validate(&inst.params).map_err(|_| "invalidParams")?;
        Ok((action, inst.params.clone()))
    }

    // ---- self-test ----

    pub async fn selftest(&self) -> Vec<CheckResult> {
        use std::sync::atomic::Ordering;
        if self.inner.selftest_running.swap(true, Ordering::SeqCst) {
            return vec![CheckResult { id: "alreadyRunning".into(), ok: false, detail: None }];
        }
        let result = crate::selftest::run(self).await;
        self.inner.selftest_running.store(false, Ordering::SeqCst);
        result
    }

    pub(crate) async fn server_addr(&self) -> Option<SocketAddr> {
        self.inner.server.lock().await.handle.as_ref().map(|h| h.addr)
    }

    pub(crate) fn remove_device_silently(&self, id: &str) {
        self.remove_device(id);
    }
}

fn render_qr(data: &str) -> String {
    use qrcode::render::svg;
    use qrcode::{EcLevel, QrCode};
    match QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(240, 240)
            .quiet_zone(true)
            .dark_color(svg::Color("#0d0f0e"))
            .light_color(svg::Color("#ffffff"))
            .build(),
        Err(_) => String::new(),
    }
}
