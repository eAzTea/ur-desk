//! Keyboard based actions: media and volume keys, hotkeys, hold keys (push to talk), typed text and
//! one-click Windows shortcuts that are handy while streaming.

use crate::blocking;
use crate::input::{parse_combo, tap_key, type_text};
use deck_core::{param_str, Action, ActionCtx, ActionError, ActionInfo, FieldSpec, InputKind, Registry};
use futures_util::future::BoxFuture;
use parking_lot::Mutex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

type Exec = BoxFuture<'static, Result<(), ActionError>>;

fn input_blocked(detail: String) -> ActionError {
    ActionError::with_detail("inputBlocked", detail)
}

struct MediaKey {
    id: &'static str,
    category: &'static str,
    icon: &'static str,
    vk: VIRTUAL_KEY,
}

impl Action for MediaKey {
    fn id(&self) -> &'static str {
        self.id
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new(self.id, self.category, self.icon)
    }
    fn execute(&self, _ctx: ActionCtx, _params: Value, _input: InputKind) -> Exec {
        let vk = self.vk;
        blocking(move || tap_key(vk).map_err(input_blocked))
    }
}

/// A fixed key combination offered as a ready-made button.
struct Shortcut {
    id: &'static str,
    icon: &'static str,
    combo: &'static str,
}

impl Action for Shortcut {
    fn id(&self) -> &'static str {
        self.id
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new(self.id, "streamer", self.icon)
    }
    fn execute(&self, _ctx: ActionCtx, _params: Value, _input: InputKind) -> Exec {
        let combo = parse_combo(self.combo);
        blocking(move || combo.map_err(ActionError::new)?.tap().map_err(input_blocked))
    }
}

struct Hotkey;

impl Action for Hotkey {
    fn id(&self) -> &'static str {
        "key.hotkey"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("key.hotkey", "keys", "keyboard")
            .field(FieldSpec::text("combo").required().hint("ctrl+shift+m"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        parse_combo(&param_str(params, "combo")?).map(|_| ()).map_err(|e| ActionError::with_detail("invalidParams", e))
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let combo = parse_combo(&param_str(&params, "combo")?).map_err(|e| ActionError::with_detail("invalidParams", e))?;
            combo.tap().map_err(input_blocked)
        })
    }
}

/// Keys that are currently held, with a generation so the safety release only fires for the
/// press that started it.
fn held() -> &'static Mutex<HashMap<String, u64>> {
    static HELD: OnceLock<Mutex<HashMap<String, u64>>> = OnceLock::new();
    HELD.get_or_init(Default::default)
}

/// Longest time a key stays down without a release (phone lost, Wi-Fi gone).
const MAX_HOLD: Duration = Duration::from_secs(60);

struct HoldKey;

impl Action for HoldKey {
    fn id(&self) -> &'static str {
        "key.hold"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("key.hold", "keys", "mic").hold().field(FieldSpec::text("combo").required().hint("f13"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        parse_combo(&param_str(params, "combo")?).map(|_| ()).map_err(|e| ActionError::with_detail("invalidParams", e))
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, input: InputKind) -> Exec {
        Box::pin(async move {
            let text = param_str(&params, "combo")?;
            let combo = parse_combo(&text).map_err(|e| ActionError::with_detail("invalidParams", e))?;
            let key = text.to_lowercase();
            match input {
                InputKind::Down => {
                    let generation = {
                        let mut map = held().lock();
                        let g = map.get(&key).copied().unwrap_or(0) + 1;
                        map.insert(key.clone(), g);
                        g
                    };
                    let c = combo.clone();
                    tokio::task::spawn_blocking(move || c.hold())
                        .await
                        .map_err(|e| ActionError::with_detail("internal", e.to_string()))?
                        .map_err(input_blocked)?;
                    tokio::spawn(async move {
                        tokio::time::sleep(MAX_HOLD).await;
                        let still = held().lock().get(&key).copied() == Some(generation);
                        if still {
                            held().lock().remove(&key);
                            let _ = tokio::task::spawn_blocking(move || combo.release()).await;
                        }
                    });
                    Ok(())
                }
                InputKind::Up => {
                    held().lock().remove(&key);
                    tokio::task::spawn_blocking(move || combo.release())
                        .await
                        .map_err(|e| ActionError::with_detail("internal", e.to_string()))?
                        .map_err(input_blocked)
                }
                _ => blocking(move || combo.tap().map_err(input_blocked)).await,
            }
        })
    }
}

struct TypeText;

const MAX_TEXT: usize = 2000;

impl Action for TypeText {
    fn id(&self) -> &'static str {
        "key.text"
    }
    fn info(&self) -> ActionInfo {
        ActionInfo::new("key.text", "keys", "text").field(FieldSpec::multiline("text").required().hint("!discord"))
    }
    fn validate(&self, params: &Value) -> Result<(), ActionError> {
        let text = param_str(params, "text")?;
        if text.chars().count() > MAX_TEXT {
            return Err(ActionError::with_detail("invalidParams", "text is too long"));
        }
        Ok(())
    }
    fn execute(&self, _ctx: ActionCtx, params: Value, _input: InputKind) -> Exec {
        blocking(move || {
            let text = params.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            if text.is_empty() {
                return Err(ActionError::with_detail("invalidParams", "text is required"));
            }
            type_text(&text).map_err(input_blocked)
        })
    }
}

pub fn register(registry: &mut Registry) {
    let media = [
        ("media.playPause", "media", "play-pause", VK_MEDIA_PLAY_PAUSE),
        ("media.next", "media", "next", VK_MEDIA_NEXT_TRACK),
        ("media.previous", "media", "previous", VK_MEDIA_PREV_TRACK),
        ("media.stop", "media", "stop", VK_MEDIA_STOP),
        ("volume.up", "audio", "volume-up", VK_VOLUME_UP),
        ("volume.down", "audio", "volume-down", VK_VOLUME_DOWN),
        ("volume.mute", "audio", "mute", VK_VOLUME_MUTE),
    ];
    for (id, category, icon, vk) in media {
        registry.register(MediaKey { id, category, icon, vk });
    }
    let shortcuts = [
        ("win.screenshot", "camera", "win+shift+s"),
        ("win.gameBarClip", "clip", "win+alt+g"),
        ("win.gameBarRecord", "record", "win+alt+r"),
        ("win.desktop", "monitor", "win+d"),
        ("win.taskManager", "monitor", "ctrl+shift+esc"),
        ("win.emoji", "star", "win+."),
        ("win.clipboardHistory", "text", "win+v"),
    ];
    for (id, icon, combo) in shortcuts {
        registry.register(Shortcut { id, icon, combo });
    }
    registry.register(Hotkey);
    registry.register(HoldKey);
    registry.register(TypeText);
}
