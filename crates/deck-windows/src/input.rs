//! Keyboard input through SendInput.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY,
};

fn key_event(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    }
}

/// Presses and releases a key. Fails if Windows blocks the injection (for example UIPI when the
/// foreground program runs elevated).
pub fn tap_key(vk: VIRTUAL_KEY) -> Result<(), String> {
    let events = [key_event(vk, KEYBD_EVENT_FLAGS(0)), key_event(vk, KEYEVENTF_KEYUP)];
    let sent = unsafe { SendInput(&events, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize == events.len() {
        Ok(())
    } else {
        Err(format!("SendInput injected {sent} of {} events", events.len()))
    }
}
