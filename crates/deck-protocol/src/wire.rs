//! Messages exchanged over the phone WebSocket. The phone only ever names an element and a gesture;
//! what happens is decided by the PC.

use crate::model::{Appearance, Element, ElementKind, Profile};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum ClientMsg {
    /// Authenticate with a device token obtained through pairing.
    Hello { v: u32, token: String },
    /// Start pairing with the one-time QR token or the 6-digit code.
    PairRequest { v: u32, secret: String, name: String },
    Ping { n: u64 },
    Input { element: String, seq: u64, kind: InputKind },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InputKind {
    Tap,
    LongPress,
    Down,
    Up,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum ServerMsg {
    Welcome { v: u32, device_id: String, device_name: String, brand: String, profile: PublicProfile },
    /// Pairing request accepted; waiting for confirmation on the PC. `verify` is shown on both screens.
    PairPending { verify: String },
    Paired { token: String, device_name: String },
    PairDenied { code: String },
    Pong { n: u64 },
    Ack {
        seq: u64,
        status: AckStatus,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        latency_us: Option<u64>,
    },
    Error { code: String },
    Revoked,
    /// The layout changed on the PC; replaces the profile shown on the phone.
    Profile { profile: PublicProfile },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AckStatus {
    Started,
    Ok,
    Error,
}

/// What a phone is allowed to know about a profile: appearance and which gestures do something.
/// Never the actions themselves (paths, commands, URLs, key codes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicProfile {
    pub id: String,
    pub name: String,
    pub root_folder: String,
    pub folders: Vec<PublicFolder>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicFolder {
    pub id: String,
    pub name: String,
    pub pages: Vec<PublicPage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicPage {
    pub id: String,
    pub cols: u8,
    pub rows: u8,
    pub elements: Vec<PublicElement>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicElement {
    pub id: String,
    pub col: u8,
    pub row: u8,
    pub col_span: u8,
    pub row_span: u8,
    pub kind: ElementKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub appearance: Appearance,
    pub on: Gestures,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Gestures {
    pub tap: bool,
    pub long_press: bool,
    pub down: bool,
    pub up: bool,
}

impl From<&Element> for PublicElement {
    fn from(e: &Element) -> Self {
        PublicElement {
            id: e.id.clone(),
            col: e.col,
            row: e.row,
            col_span: e.col_span,
            row_span: e.row_span,
            kind: e.kind,
            target: e.target.clone(),
            appearance: e.appearance.clone(),
            on: Gestures {
                tap: e.bindings.on_tap.is_some(),
                long_press: e.bindings.on_long_press.is_some(),
                down: e.bindings.on_press.is_some(),
                up: e.bindings.on_release.is_some(),
            },
        }
    }
}

impl From<&Profile> for PublicProfile {
    fn from(p: &Profile) -> Self {
        PublicProfile {
            id: p.id.clone(),
            name: p.name.clone(),
            root_folder: p.root_folder.clone(),
            folders: p
                .folders
                .iter()
                .map(|f| PublicFolder {
                    id: f.id.clone(),
                    name: f.name.clone(),
                    pages: f
                        .pages
                        .iter()
                        .map(|pg| PublicPage {
                            id: pg.id.clone(),
                            cols: pg.cols,
                            rows: pg.rows,
                            elements: pg.elements.iter().map(PublicElement::from).collect(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}
