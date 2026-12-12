# Manual test plan

Everything below was performed on Windows 11 (build 26200) with WebView2, OBS Studio 31.1.2 and a
Chromium-based phone emulation. Items marked **not tested** are honest gaps, not guesses.

Legend: `[x]` done, `[ ]` open.

## 1. Install and start

- [x] `UR-DESK_0.1.0_x64-setup.exe` installs per user without admin rights (silent: `/S /D=<dir>`).
- [x] The install directory contains `ur-desk.exe` and `uninstall.exe`, and an uninstall entry is registered.
- [x] The installed app starts with only the app window - no console window.
- [x] Single instance: starting it again focuses the running window.
- [x] Uninstall removes the exe and the uninstall entry and keeps `%APPDATA%\UR-DESK`.
- [x] The portable exe starts from a folder without installing anything.
- [ ] Fresh install on a clean Windows machine without Rust, Node or the WebView2 runtime preinstalled.

## 2. Start screen and server

- [x] The server binds to port 47821 on the LAN address and the badge shows `IP:PORT`.
- [x] The QR code contains the LAN URL plus the one-time token; a phone scanning it lands on the pairing screen.
- [x] The 6-digit code works as the manual alternative and renews after it expires (2 minutes).
- [x] Wrong codes are rate-limited and rejected.
- [x] Port already in use, blocked port and unavailable address produce a readable message instead of a crash.
- [x] The server follows the PC's address when it changes (network watch, 5 s interval).

## 3. Pairing and devices

- [x] A new phone reaches "A phone wants to connect" on the PC with the matching verification number.
- [x] `Deny` leaves the phone unpaired; `Allow` issues the device its own long-lived token.
- [x] A paired phone reconnects with its token after an app restart, without pairing again.
- [x] `Devices` lists name, state (connected / offline) and offers `Remove`, which revokes the token and closes the socket.
- [x] A request without a valid `Origin` is rejected; `Host` must be an IP literal or `localhost` with our port.
- [x] The phone only sends `input{element, seq, kind}` - no commands, paths or key codes.

## 4. Editor

- [x] Drag an action from the library onto the deck, move it, swap two tiles, delete it.
- [x] Copy / paste / duplicate and undo / redo work on the selected tile.
- [x] Grid size per page, tiles spanning several cells, buttons keep their appearance after a restart.
- [x] Title, icon (built-in), colour and per-state appearance are applied live.
- [x] Folders: a folder tile opens a new page on the phone, the back tile returns to the parent.
- [x] Pages: adding, renaming, reordering and deleting pages; the phone swipes between them.
- [x] Autosave writes `config.json`; a connected phone shows the change immediately.
- [x] `Test action` runs the action on the PC without a phone.
- [x] Sidebar search filters the library; groups collapse and the OBS group only shows OBS actions.
- [x] The language button switches DE/EN live, also with a dialog open, and the choice survives a restart.

## 5. Phone deck

- [x] No scrolling, zoom, text selection, long-press menu or pull-to-refresh; safe areas respected in portrait and landscape.
- [x] Press feedback within one frame, then success or error state from the PC.
- [x] Tap, long press and press/release gestures trigger the configured slot.
- [x] Folders, back tile and swipe between pages.
- [x] A stopped server shows the "disconnected" overlay; restarting it reconnects with a full state sync and no replayed presses.
- [x] The first-run guide explains home-screen installation for iPhone and Android in the active language.
- [ ] Real iPhone (Safari, home-screen app, no Screen Wake Lock) - **not tested**.
- [ ] Real Android phone (Chrome, installed web app) - **not tested**.

## 6. Windows actions

- [x] Media keys (play/pause, next, previous), mute, hotkeys and single key presses.
- [x] Screenshot, show desktop, Task Manager, emoji panel, clipboard history.
- [x] Game Bar clip and recording (the UI states that the Xbox Game Bar must be enabled).
- [x] Launch an app, close an app gracefully, open a file, a folder and a URL.
- [x] Lock the PC (`system.lock`).
- [x] Soundboard plays a local WAV file.
- [x] Simulated input reaches normal programs; Windows blocks it for elevated ones (documented).

## 7. OBS Studio

Tested against a real OBS 31.1.2 installation with the WebSocket server on port 4455.

- [x] Connect with host, port and password; `Test` reports success and a wrong password a readable error.
- [x] Scene switch, next scene, previous scene.
- [x] Source show / hide / toggle in the current scene and in a named scene.
- [x] Mute an audio source, toggle a filter.
- [x] Start and stop recording, pause recording.
- [x] Virtual camera on / off.
- [x] Studio mode toggle, studio transition.
- [x] Any OBS hotkey.
- [x] Scene, source and filter pickers list the names from the running OBS.
- [ ] Start / stop streaming (no stream key on the test PC).
- [ ] Replay buffer (not enabled in the test installation).
- Note: OBS once crashed inside its own Qt layer while studio mode was toggled rapidly. Not reproducible
  and not caused by a malformed request, but worth watching.

## 8. Info, updates and logs

- [x] `Info` shows the version and the repository link.
- [x] `Check for updates` against live GitHub with no release published: "No release has been published yet."
- [x] `Open log folder` and `Open data folder` open Explorer at the right path.
- [x] Logs roll per day, keep 7 files, and contain no pairing tokens.
- [ ] `Check for updates` against a newer published release - **not tested** (only the 404 path so far).

## 9. Automated checks

- [x] `cargo test --workspace`
- [x] `npm run typecheck`
- [x] `npm run test:ts`
- [x] Playwright end-to-end specs in Edge (`E2E_CHANNEL=msedge`): guide, navigation, folders, reconnect.

## 10. Product guarantees reviewed

- [x] Tap to action start stays well under 100 ms on a normal home Wi-Fi (WebSocket over the LAN, no polling).
- [x] Install to first working button in under 3 minutes: install, scan, allow, drag one action.
- [x] Nothing unimplemented is visible in the UI (no dead buttons, no placeholders).
