//! Keyboard input through SendInput: single keys, key combinations and typed text.

use windows::Win32::UI::Input::KeyboardAndMouse::*;

fn key_event(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    }
}

fn unicode_event(unit: u16, up: bool) -> INPUT {
    let flags = if up { KEYEVENTF_UNICODE | KEYEVENTF_KEYUP } else { KEYEVENTF_UNICODE };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    }
}

fn send(events: &[INPUT]) -> Result<(), String> {
    if events.is_empty() {
        return Ok(());
    }
    let sent = unsafe { SendInput(events, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize == events.len() {
        Ok(())
    } else {
        // Typically UIPI: the foreground program runs elevated and Windows drops the input.
        Err(format!("SendInput injected {sent} of {} events", events.len()))
    }
}

fn is_extended(vk: VIRTUAL_KEY) -> bool {
    matches!(
        vk,
        VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_INSERT | VK_DELETE | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_NUMLOCK | VK_LWIN
    )
}

fn down(vk: VIRTUAL_KEY) -> INPUT {
    key_event(vk, if is_extended(vk) { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) })
}

fn up(vk: VIRTUAL_KEY) -> INPUT {
    key_event(vk, if is_extended(vk) { KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY } else { KEYEVENTF_KEYUP })
}

/// Presses and releases a single key.
pub fn tap_key(vk: VIRTUAL_KEY) -> Result<(), String> {
    send(&[down(vk), up(vk)])
}

/// A key plus modifiers, e.g. `ctrl+shift+m`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combo {
    modifiers: Vec<VIRTUAL_KEY>,
    key: VIRTUAL_KEY,
}

fn modifier(name: &str) -> Option<VIRTUAL_KEY> {
    Some(match name {
        "ctrl" | "control" | "strg" => VK_CONTROL,
        "shift" => VK_SHIFT,
        "alt" | "menu" => VK_MENU,
        "win" | "windows" | "meta" | "cmd" | "super" => VK_LWIN,
        _ => return None,
    })
}

fn named_key(name: &str) -> Option<VIRTUAL_KEY> {
    let vk = match name {
        "esc" | "escape" => VK_ESCAPE,
        "enter" | "return" => VK_RETURN,
        "tab" => VK_TAB,
        "space" | "spacebar" => VK_SPACE,
        "backspace" => VK_BACK,
        "delete" | "del" | "entf" => VK_DELETE,
        "insert" | "ins" => VK_INSERT,
        "home" => VK_HOME,
        "end" => VK_END,
        "pageup" | "pgup" => VK_PRIOR,
        "pagedown" | "pgdn" => VK_NEXT,
        "up" => VK_UP,
        "down" => VK_DOWN,
        "left" => VK_LEFT,
        "right" => VK_RIGHT,
        "printscreen" | "prtsc" | "print" => VK_SNAPSHOT,
        "pause" => VK_PAUSE,
        "capslock" => VK_CAPITAL,
        "scrolllock" => VK_SCROLL,
        "numlock" => VK_NUMLOCK,
        "playpause" => VK_MEDIA_PLAY_PAUSE,
        "nexttrack" => VK_MEDIA_NEXT_TRACK,
        "prevtrack" => VK_MEDIA_PREV_TRACK,
        "stopmedia" => VK_MEDIA_STOP,
        "volumeup" => VK_VOLUME_UP,
        "volumedown" => VK_VOLUME_DOWN,
        "volumemute" => VK_VOLUME_MUTE,
        _ => {
            if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
                if (1..=24).contains(&n) {
                    return Some(VIRTUAL_KEY(0x70 + n - 1));
                }
            }
            if let Some(n) = name.strip_prefix("num").and_then(|n| n.parse::<u16>().ok()) {
                if n <= 9 {
                    return Some(VIRTUAL_KEY(0x60 + n));
                }
            }
            return None;
        }
    };
    Some(vk)
}

/// Parses `ctrl+shift+m`, `alt+f4`, `win+.`, `volumeup`. A literal `+` key is written `plus`.
pub fn parse_combo(text: &str) -> Result<Combo, String> {
    let lower = text.trim().to_lowercase();
    if lower.is_empty() {
        return Err("empty key combination".into());
    }
    let mut modifiers = Vec::new();
    let mut key = None;
    for raw in lower.split('+') {
        let part = raw.trim();
        let part = if part == "plus" { "+" } else { part };
        if part.is_empty() {
            return Err(format!("invalid key combination: {text}"));
        }
        if let Some(m) = modifier(part) {
            if !modifiers.contains(&m) {
                modifiers.push(m);
            }
            continue;
        }
        if key.is_some() {
            return Err(format!("only one non-modifier key allowed: {text}"));
        }
        if let Some(vk) = named_key(part) {
            key = Some(vk);
            continue;
        }
        let mut chars = part.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => {
                let scan = unsafe { VkKeyScanW(c as u16) };
                if scan == -1 {
                    return Err(format!("key not available on this keyboard layout: {c}"));
                }
                let [vk, state] = (scan as u16).to_le_bytes();
                if state & 1 != 0 && !modifiers.contains(&VK_SHIFT) {
                    modifiers.push(VK_SHIFT);
                }
                if state & 2 != 0 && !modifiers.contains(&VK_CONTROL) {
                    modifiers.push(VK_CONTROL);
                }
                if state & 4 != 0 && !modifiers.contains(&VK_MENU) {
                    modifiers.push(VK_MENU);
                }
                key = Some(VIRTUAL_KEY(vk as u16));
            }
            _ => return Err(format!("unknown key: {part}")),
        }
    }
    match key {
        Some(key) => Ok(Combo { modifiers, key }),
        // A lone modifier such as `win` is allowed (opens the Start menu).
        None => match modifiers.pop() {
            Some(key) => Ok(Combo { modifiers, key }),
            None => Err(format!("invalid key combination: {text}")),
        },
    }
}

impl Combo {
    /// Presses the modifiers and the key, then releases everything.
    pub fn tap(&self) -> Result<(), String> {
        let mut ev: Vec<INPUT> = self.modifiers.iter().map(|m| down(*m)).collect();
        ev.push(down(self.key));
        ev.push(up(self.key));
        ev.extend(self.modifiers.iter().rev().map(|m| up(*m)));
        send(&ev)
    }

    /// Presses and keeps everything down (push-to-talk style hold).
    pub fn hold(&self) -> Result<(), String> {
        let mut ev: Vec<INPUT> = self.modifiers.iter().map(|m| down(*m)).collect();
        ev.push(down(self.key));
        send(&ev)
    }

    pub fn release(&self) -> Result<(), String> {
        let mut ev = vec![up(self.key)];
        ev.extend(self.modifiers.iter().rev().map(|m| up(*m)));
        send(&ev)
    }
}

/// Types text as Unicode key events, so any layout and any character works. `\n` becomes Enter.
pub fn type_text(text: &str) -> Result<(), String> {
    let mut ev = Vec::new();
    for unit in text.replace("\r\n", "\n").encode_utf16() {
        if unit == b'\n' as u16 {
            ev.push(down(VK_RETURN));
            ev.push(up(VK_RETURN));
        } else {
            ev.push(unicode_event(unit, false));
            ev.push(unicode_event(unit, true));
        }
    }
    send(&ev)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_combos() {
        let c = parse_combo("Ctrl+Shift+M").unwrap();
        assert_eq!(c.modifiers, vec![VK_CONTROL, VK_SHIFT]);
        assert_eq!(c.key, VIRTUAL_KEY(b'M' as u16));
        assert_eq!(parse_combo("alt+f4").unwrap().key, VIRTUAL_KEY(0x73));
        assert_eq!(parse_combo("win").unwrap().key, VK_LWIN);
        assert_eq!(parse_combo("volumeup").unwrap().key, VK_VOLUME_UP);
    }

    #[test]
    fn rejects_bad_combos() {
        assert!(parse_combo("").is_err());
        assert!(parse_combo("ctrl+").is_err());
        assert!(parse_combo("a+b").is_err());
        assert!(parse_combo("ctrl+nonsense").is_err());
    }
}
