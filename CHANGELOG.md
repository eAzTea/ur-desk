# Changelog

All notable changes to UR-DESK are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [0.1.0] - First release

First public version. It is a preview: the core works and is tested, but several planned
features are not built yet (see "Not yet available" in the README).

### Added
- **Desktop app** (Tauri 2, Rust) with a glass-style editor: action library with search and
  collapsible groups, live deck preview in a phone frame, button inspector, pages, nested folders,
  autosave and instant sync to connected phones. German and English UI with a live language switch.
- **Phone deck in the browser** - no app and no account. Press feedback within one frame, then
  success or error state from the PC. Folders with a back tile, swipe between pages,
  "disconnected" overlay, automatic reconnect with a full state sync.
- **Pairing and security:** QR code or URL plus 6-digit code, one-time pairing token that expires
  after 2 minutes, each new phone must be confirmed on the PC, per-device tokens that can be revoked,
  `Origin`/`Host` validation, rate-limited pairing. The phone only sends "element X pressed";
  what happens is defined only on the PC.
- **First-run guide on the phone** that explains (iPhone / Android) how to add the deck to the home screen.
- **Windows actions:** media keys, hotkeys and screenshots, show desktop, task manager, emoji panel,
  clipboard history, Game Bar clip/recording, launch and close apps, open files, folders and URLs,
  soundboard (WAV), and streamer helpers.
- **OBS Studio control** (obs-websocket 5): scenes, sources, audio mute, filters, stream, recording,
  virtual camera, replay buffer, studio mode and hotkeys - 27 actions with live pickers for scenes,
  sources and filters, a connection dialog and a test button.
- **Info dialog** with the version, a manual update check against GitHub releases, and shortcuts to
  the log and data folders.
- **Windows installer** (NSIS, per-user, no admin rights needed) and a portable `.exe`.
- Daily rolling log files in `%APPDATA%\UR-DESK\logs` (7 days kept).

### Known limitations
- Plain HTTP on the local network: use it on trusted networks only.
- Updates are not installed automatically; the app only tells you when a newer release exists.
- Tested with Edge-based phone emulation, not yet on a real iPhone or Android device.
- The OBS password is stored in plain text in the local config.
- Not yet available: per-app and master volume, slider tiles, macros, profile import/export,
  tray icon, autostart, button state feedback.

[0.1.0]: https://github.com/eAzTea/ur-desk/releases/tag/v0.1.0
