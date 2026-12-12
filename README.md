<div align="center">

<img src="apps/desktop/ui/logo.svg" alt="UR-DESK logo" width="96" height="96">

# UR-DESK

**A local, browser-based macro deck for Windows.**
Configure buttons on your PC, press them from any phone or tablet on the same Wi-Fi.
No mobile app, no cloud, no account.

[![Release](https://img.shields.io/github/v/release/eAzTea/ur-desk?include_prereleases&label=release)](https://github.com/eAzTea/ur-desk/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%2F11-blue)

<img src="docs/img/hero.png" alt="UR-DESK start screen with the pairing badge" width="760">

</div>

> **Status: preview (v0.1.0).** The core works and is tested, but some planned features are not built yet.
> See [Not yet available](#not-yet-available) and [Known limitations](#known-limitations) before you rely on it.

## Contents

- [Features](#features)
- [Screenshots](#screenshots)
- [Install](#install)
- [Connect a phone](#connect-a-phone)
- [Add the deck to your home screen](#add-the-deck-to-your-home-screen)
- [OBS Studio setup](#obs-studio-setup)
- [Security](#security)
- [Updates and logs](#updates-and-logs)
- [Troubleshooting](#troubleshooting)
- [Known limitations](#known-limitations)
- [Build from source](#build-from-source)
- [Project structure](#project-structure)
- [License](#license)

## Features

- **Phone deck in the browser.** Scan a QR code and press buttons. Press feedback within one frame, then a
  success or error state that comes back from the PC. Folders with a back tile, swipe between pages, tap and
  long press, automatic reconnect with a full state sync (old presses are never replayed).
- **Desktop editor.** Action library with search and collapsible groups, a live preview in a phone frame,
  an inspector for title, icon and colour, several pages per folder, nested folders, autosave and instant sync
  to every connected phone. German and English UI, switchable live.
- **Windows actions.** Media keys, hotkeys, screenshots, show desktop, Task Manager, emoji panel, clipboard
  history, Game Bar clip and recording, launch and close apps, open files, folders and URLs, soundboard (WAV).
- **OBS Studio control (obs-websocket 5).** 27 actions: switch / next / previous scene, show / hide / toggle a
  source, mute audio sources, toggle filters, start / stop stream and recording (with pause), virtual camera,
  replay buffer, studio mode and transition, and any OBS hotkey. Scenes, sources and filters are picked from
  the running OBS.
- **Private by design.** Everything stays on your network. The phone can only say "button X was pressed";
  what happens is defined only on the PC.
- **First-run help on the phone** that explains how to add the deck to the home screen (iPhone and Android).
- **Small and fast.** A Rust backend, a 14 MB executable, and an embedded server that serves the phone page.

## Screenshots

| Editor | OBS actions |
| --- | --- |
| <img src="docs/img/editor.png" alt="Editor with the live deck preview"> | <img src="docs/img/editor-obs.png" alt="Searching the action library for OBS scenes"> |

<p align="center"><img src="docs/img/editor-inspector.png" alt="Inspector with icon and colour pickers" width="640"></p>

**On the phone**

| First pairing | Home-screen guide |
| --- | --- |
| <img src="docs/img/phone-pair.png" alt="Pairing screen on the phone" width="260"> | <img src="docs/img/phone-guide.png" alt="Add to home screen guide" width="260"> |

<p align="center">
<img src="docs/img/phone-deck.png" alt="The deck in landscape" width="420">
<img src="docs/img/phone-folder.png" alt="A folder with a back tile" width="420">
</p>

> The OBS and button layouts above are an example profile. Everything is yours to change.

## Install

Download the latest build from the [Releases page](https://github.com/eAzTea/ur-desk/releases/latest):

| File | What it is |
| --- | --- |
| `UR-DESK_<version>_x64-setup.exe` | Installer. Per-user, no administrator rights, Start-menu entry and uninstaller. |
| `UR-DESK-<version>-portable-x64.exe` | The same app as a single file. Start it from anywhere, nothing is installed. |
| `SHA256SUMS.txt` | Checksums to verify your download. |

Requirements: Windows 10 or 11 (64-bit) with the Microsoft Edge WebView2 runtime (already part of Windows 11
and current Windows 10 builds). Your phone and PC must be on the same network.

Verify the download (PowerShell):

```powershell
Get-FileHash .\UR-DESK_0.1.0_x64-setup.exe -Algorithm SHA256
```

> **Windows SmartScreen:** the files are not code-signed yet, so Windows may show "Windows protected your PC".
> Choose *More info* > *Run anyway* if the checksum matches.

Your data (profiles, devices, logs) lives in `%APPDATA%\UR-DESK`. Uninstalling does not delete it.

## Connect a phone

1. Start UR-DESK. The start screen shows a badge with a **QR code**, the address and a **6-digit code**.
2. Open the camera on your phone and scan the QR code (or open the address in the phone browser and type the code).
3. The phone shows a number and waits. UR-DESK shows "A phone wants to connect" with the same number:
   check that both numbers match, then press **Allow**. You only do this once per phone.
4. The editor opens and the buttons you design appear on the phone immediately.

The pairing code expires after two minutes and renews automatically. Paired phones are listed under
**devices**, where you can remove them at any time.

## Add the deck to your home screen

Right after the first pairing, the phone shows a short guide in your language. In short:

- **iPhone / iPad (Safari):** Share button > *Add to Home Screen* > *Add*. The home-screen app has its own
  storage, so pair once more with the 6-digit code.
- **Android (Chrome):** menu (three dots) > *Add to Home screen* / *Install app*.

Tip: set the phone's auto-lock to "Never" while you use the deck. Browsers only keep the screen awake over
HTTPS, which a local network does not offer.

## OBS Studio setup

1. In OBS: **Tools > WebSocket Server Settings** > enable the server, port `4455`, and set a password.
2. In UR-DESK's editor click **OBS not connected** (bottom of the left sidebar), enter host `127.0.0.1`,
   the port and the password, and press **Test**.
3. Drag any action from the **OBS Studio** group onto the deck. Scene, source and filter fields offer the
   names found in your OBS; you can also type them.

The OBS password is stored in plain text in the local config for now (see [Known limitations](#known-limitations)).

## Security

- The phone sends only "element X pressed / released". It never sends commands, paths or key codes.
- A new device needs a one-time token (valid two minutes) and must be confirmed on the PC. It then gets its own
  long-lived token that you can revoke.
- `Origin` and `Host` headers are validated, which protects against malicious web pages and DNS rebinding.
  Pairing attempts are rate-limited.
- The editor is part of the desktop app and is never reachable from the network.
- **The connection is plain HTTP on your local network.** Someone on the same network could sniff it.
  UR-DESK is meant for trusted networks (your home Wi-Fi), not for public or guest networks.
- Custom commands run as program plus argument list, without a shell.

## Updates and logs

- **Info > Check for updates** asks the GitHub releases API whether a newer version exists and links to the
  download page. Nothing is downloaded or installed automatically: download the new installer (or portable
  file) and run it. Your profiles and devices are kept.
- **Info** also opens the log folder and the data folder. Logs are in `%APPDATA%\UR-DESK\logs`
  (one file per day, the last 7 are kept). They contain no pairing tokens.
- See the [changelog](CHANGELOG.md) for what changed in each release.

## Troubleshooting

| Problem | What to do |
| --- | --- |
| The phone cannot open the address | Phone and PC must be on the same Wi-Fi. Guest networks and "client isolation" block the connection. |
| Windows Firewall blocks it | Allow UR-DESK for **private** networks when Windows asks. If you already dismissed the prompt, add a rule for TCP port 47821 (private profile) in Windows Defender Firewall, or disable the blocking rule for UR-DESK. |
| Several network adapters (VPN, Hyper-V, WSL) | The app picks a LAN address and follows the PC when it changes. If a VPN captures the route, turn it off while pairing. |
| Port 47821 is already in use | Close the other program. The start screen shows the reason. |
| Buttons do nothing in an admin program | Windows blocks simulated input into programs that run as administrator. Run UR-DESK as administrator too. |
| OBS: "not connected" | Check that OBS is running, the WebSocket server is enabled, and the port and password match. |

## Known limitations

- Plain HTTP on the local network (see [Security](#security)).
- Tested with Edge-based phone emulation and the Rust test suite. **Not yet tested on a real iPhone or Android phone.**
- OBS support was tested against OBS 31.1.2 on a real installation (connection, scenes, sources, audio, filters,
  recording, virtual camera, studio mode, hotkeys). Starting a stream and the replay buffer were not tested.
- The OBS password is stored in plain text in `config.json`.
- Buttons do not show OBS state (for example "currently muted") yet.
- Spotify cannot be told to autoplay; the soundboard plays WAV files only; the Game Bar actions need the Xbox Game Bar.
- The installer and the update check were tested on one Windows 11 machine, not on a clean PC.
- Updates are manual (see [Updates and logs](#updates-and-logs)). The files are not code-signed.

### Not yet available

These are planned but not in the app, so they are not shown in the UI: master and per-application volume,
slider tiles, a macro editor, profile import/export with a confirmation list, tray icon, autostart, and encrypted
storage for the OBS password.

## Build from source

Requirements: [Rust](https://rustup.rs/) (stable), [Node.js](https://nodejs.org/) 22, and the WebView2 runtime.

```powershell
git clone https://github.com/eAzTea/ur-desk.git
cd ur-desk
npm install

npm run dev            # run the desktop app in development mode
npm run build          # release build + NSIS installer (target\release\bundle\nsis)

cargo test --workspace # Rust tests
npm run typecheck      # TypeScript (strict)
npm run test:ts        # unit tests of the shared protocol and the phone app
```

The end-to-end tests drive the real server with a browser (Playwright). Build the test server first:

```powershell
cargo build -p deck-server --features e2e
cd e2e
npx playwright test    # set E2E_CHANNEL=msedge to use the installed Edge
```

The product name lives in [`brand.json`](brand.json).

## Project structure

```
apps/desktop      Tauri 2 shell and the editor UI (vanilla JS, no build step)
apps/mobile       Phone web app (React, TypeScript, Vite), embedded into the executable
crates/deck-core      Config, pairing, devices, sessions, server and action dispatch
crates/deck-protocol  Versioned data model and wire protocol
crates/deck-server    Standalone test harness for the end-to-end tests
crates/deck-windows   Windows actions (keys, launch/close, system helpers)
crates/deck-obs       OBS Studio client (obs-websocket 5) and its 27 actions
packages/protocol     TypeScript types and runtime validation shared with the phone
packages/ui           Shared phone UI components and icons
e2e               Playwright end-to-end tests
```

Every action type is registered with an id, a parameter schema, an editor form and an execute function, so new
actions do not require changes to the core.

## License

[MIT](LICENSE). "UR-DESK" is an independent project and is not affiliated with any hardware vendor.
