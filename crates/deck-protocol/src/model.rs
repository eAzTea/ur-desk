//! Persisted data model. Everything the PC stores about layouts lives here.
//! Actions (and their parameters) never leave the PC; see `wire::PublicProfile`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CONFIG_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_PORT: u16 = 47821;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub schema_version: u32,
    #[serde(default)]
    pub settings: Settings,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// IP address the phone server binds to. `None` = pick automatically.
    #[serde(default)]
    pub bind_ip: Option<String>,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub obs: ObsSettings,
}

fn default_port() -> u16 {
    DEFAULT_PORT
}
fn default_language() -> String {
    "auto".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self { bind_ip: None, port: DEFAULT_PORT, language: default_language(), obs: ObsSettings::default() }
    }
}

pub const OBS_DEFAULT_PORT: u16 = 4455;

/// Connection to the obs-websocket server of OBS Studio (v28+, protocol v5). Stays on this PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsSettings {
    #[serde(default = "obs_default_host")]
    pub host: String,
    #[serde(default = "obs_default_port")]
    pub port: u16,
    #[serde(default)]
    pub password: String,
}

fn obs_default_host() -> String {
    "127.0.0.1".into()
}
fn obs_default_port() -> u16 {
    OBS_DEFAULT_PORT
}

impl Default for ObsSettings {
    fn default() -> Self {
        Self { host: obs_default_host(), port: OBS_DEFAULT_PORT, password: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub root_folder: String,
    pub folders: Vec<Folder>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub id: String,
    pub cols: u8,
    pub rows: u8,
    pub elements: Vec<Element>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementKind {
    Button,
    /// Opens another folder of the same profile (`Element::target`). Handled by the phone alone.
    Folder,
    /// Returns to the previous folder. Handled by the phone alone.
    Back,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    pub id: String,
    pub col: u8,
    pub row: u8,
    #[serde(default = "one")]
    pub col_span: u8,
    #[serde(default = "one")]
    pub row_span: u8,
    pub kind: ElementKind,
    /// Folder id, only for `ElementKind::Folder`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default)]
    pub bindings: Bindings,
}

fn one() -> u8 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    #[serde(default)]
    pub title: String,
    /// Name of a built-in icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Background color as `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Bindings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_tap: Option<ActionInstance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_long_press: Option<ActionInstance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_press: Option<ActionInstance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_release: Option<ActionInstance>,
}

/// A configured action. `type` selects an entry of the action registry, `params` is validated by it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionInstance {
    #[serde(rename = "type")]
    pub action_type: String,
    #[serde(default)]
    pub params: Value,
}

impl Config {
    /// First-run configuration: one profile with a single media play/pause button.
    pub fn seed() -> Self {
        let button = Element {
            id: "el-play-pause".into(),
            col: 0,
            row: 0,
            col_span: 1,
            row_span: 1,
            kind: ElementKind::Button,
            target: None,
            appearance: Appearance {
                title: "Play / Pause".into(),
                icon: Some("play-pause".into()),
                color: Some("#1a7a55".into()),
            },
            bindings: Bindings {
                on_tap: Some(ActionInstance {
                    action_type: "media.playPause".into(),
                    params: Value::Object(Default::default()),
                }),
                ..Default::default()
            },
        };
        Config {
            schema_version: CONFIG_SCHEMA_VERSION,
            settings: Settings::default(),
            profiles: vec![Profile {
                id: "profile-default".into(),
                name: "Default".into(),
                root_folder: "folder-root".into(),
                folders: vec![Folder {
                    id: "folder-root".into(),
                    name: "Home".into(),
                    pages: vec![Page { id: "page-1".into(), cols: 4, rows: 3, elements: vec![button] }],
                }],
            }],
        }
    }

    pub fn profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn default_profile(&self) -> Option<&Profile> {
        self.profiles.first()
    }

    /// Checks everything the PC and the phones rely on. The editor sends whole configs, so a
    /// broken one must never reach disk or a phone.
    pub fn validate(&self) -> Result<(), String> {
        use std::collections::HashSet;
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(format!("unsupported schemaVersion {}", self.schema_version));
        }
        if self.profiles.is_empty() || self.profiles.len() > MAX_PROFILES {
            return Err("a config needs between 1 and 32 profiles".into());
        }
        let mut seen_profiles = HashSet::new();
        for p in &self.profiles {
            check_id(&p.id, "profile")?;
            check_name(&p.name, "profile name")?;
            if !seen_profiles.insert(&p.id) {
                return Err(format!("duplicate profile id {}", p.id));
            }
            if p.folders.is_empty() || p.folders.len() > MAX_FOLDERS {
                return Err("a profile needs between 1 and 64 folders".into());
            }
            let mut seen_folders = HashSet::new();
            let mut seen_elements = HashSet::new();
            for f in &p.folders {
                check_id(&f.id, "folder")?;
                check_name(&f.name, "folder name")?;
                if !seen_folders.insert(&f.id) {
                    return Err(format!("duplicate folder id {}", f.id));
                }
                if f.pages.is_empty() || f.pages.len() > MAX_PAGES {
                    return Err("a folder needs between 1 and 32 pages".into());
                }
                let mut seen_pages = HashSet::new();
                for pg in &f.pages {
                    check_id(&pg.id, "page")?;
                    if !seen_pages.insert(&pg.id) {
                        return Err(format!("duplicate page id {}", pg.id));
                    }
                    if !(1..=MAX_GRID).contains(&pg.cols) || !(1..=MAX_GRID).contains(&pg.rows) {
                        return Err(format!("page {} must have 1..={MAX_GRID} columns and rows", pg.id));
                    }
                    for (i, e) in pg.elements.iter().enumerate() {
                        check_id(&e.id, "element")?;
                        if !seen_elements.insert(&e.id) {
                            return Err(format!("duplicate element id {}", e.id));
                        }
                        if e.col_span == 0 || e.row_span == 0 {
                            return Err(format!("element {} has an empty size", e.id));
                        }
                        if u16::from(e.col) + u16::from(e.col_span) > u16::from(pg.cols)
                            || u16::from(e.row) + u16::from(e.row_span) > u16::from(pg.rows)
                        {
                            return Err(format!("element {} is outside of its page", e.id));
                        }
                        for o in &pg.elements[..i] {
                            let apart = e.col >= o.col + o.col_span
                                || o.col >= e.col + e.col_span
                                || e.row >= o.row + o.row_span
                                || o.row >= e.row + e.row_span;
                            if !apart {
                                return Err(format!("elements {} and {} overlap", o.id, e.id));
                            }
                        }
                        if e.appearance.title.chars().count() > MAX_NAME {
                            return Err(format!("title of {} is too long", e.id));
                        }
                        match (e.kind, &e.target) {
                            (ElementKind::Folder, Some(t)) if p.folders.iter().any(|x| &x.id == t) => {}
                            (ElementKind::Folder, _) => {
                                return Err(format!("folder button {} points to a folder that does not exist", e.id));
                            }
                            (_, Some(_)) => return Err(format!("only folder buttons can have a target ({})", e.id)),
                            _ => {}
                        }
                        if let Some(c) = &e.appearance.color {
                            let ok = c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|ch| ch.is_ascii_hexdigit());
                            if !ok {
                                return Err(format!("color of {} must look like #rrggbb", e.id));
                            }
                        }
                        if let Some(icon) = &e.appearance.icon {
                            if !ICON_NAMES.contains(&icon.as_str()) {
                                return Err(format!("unknown icon {icon}"));
                            }
                        }
                    }
                }
            }
            if !seen_folders.contains(&p.root_folder) {
                return Err(format!("root folder {} of profile {} does not exist", p.root_folder, p.id));
            }
        }
        Ok(())
    }
}

pub const MAX_NAME: usize = 40;
const MAX_PROFILES: usize = 32;
const MAX_FOLDERS: usize = 64;
const MAX_PAGES: usize = 32;
const MAX_GRID: u8 = 12;

/// Built-in icons. The phone UI (`packages/ui`) and the editor must know the same names.
pub const ICON_NAMES: &[&str] = &[
    "play-pause", "play", "pause", "next", "previous", "volume-up", "volume-down", "mute", "star", "folder", "back", "app",
    "globe", "keyboard", "lock", "terminal", "music", "record", "scene", "stream", "mic", "bolt", "stop", "file", "close",
    "camera", "chat", "clip", "power", "monitor", "text", "eye", "eye-off", "mic-off", "broadcast", "replay",
];

fn check_id(id: &str, what: &str) -> Result<(), String> {
    let ok = !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(format!("invalid {what} id"))
    }
}

fn check_name(name: &str, what: &str) -> Result<(), String> {
    if name.trim().is_empty() || name.chars().count() > MAX_NAME {
        Err(format!("{what} must have 1..={MAX_NAME} characters"))
    } else {
        Ok(())
    }
}

impl Profile {
    pub fn find_element(&self, element_id: &str) -> Option<&Element> {
        self.folders
            .iter()
            .flat_map(|f| f.pages.iter())
            .flat_map(|p| p.elements.iter())
            .find(|e| e.id == element_id)
    }
}
