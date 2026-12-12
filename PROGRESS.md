# PROGRESS

Working name: **UR-DESK** (change it only in `brand.json`, then `npm run brand`).

## Done
- Phase 1 (vertical slice): Rust core (`deck-protocol`, `deck-core`, `deck-windows`, `deck-server`), Tauri 2 desktop app,
  embedded HTTP + WebSocket server, QR/code pairing with confirmation on the PC, per-device tokens, Origin/Host checks,
  rate-limited pairing, play/pause media key, built-in self-test.
- Desktop UI from the user's design (`apps/desktop/ui`, vanilla JS, green): hero scene, QR lanyard, animated dive into the editor
  once a phone connects, editor (grid, drag, appearance, live sync), glass look for buttons.
- Phone web app (`apps/mobile`, React, green glass tiles, logo).
- OBS Studio control (`crates/deck-obs`, obs-websocket 5, tested against a mock server): scenes (switch/next/previous),
  show/hide/toggle sources, mute, filters, stream, record (+pause), virtual cam, replay buffer, studio mode, hotkeys.
  Editor has an "OBS Studio" palette group, name pickers filled live from OBS and a connection dialog (`apps/desktop/ui/obs.js`).
- Logo `apps/desktop/logo.svg` -> all icons via `npm run icons` (`scripts/make-icons.mjs`).

- Folders as real grid tiles (own page, back tile at top right, double-click enters/leaves in the editor, "← Zurück" in the top bar),
  pages, phone navigation (stack in `Deck.tsx`).
- Action catalog + editor forms + "Test" button; Windows actions (apps, files/folders/URLs, hotkeys, push-to-talk, text snippets,
  Game Bar clip/record/screenshot, soundboard WAV, lock, Spotify link/media keys).
- Pointer-event drag and drop in the editor (tile move/swap, palette -> cell); verified live with real mouse input.
- Server follows the PC's IP automatically; phones must pair again after an IP change.
- Playwright e2e (`e2e/`, runs against the real `deck-server --features e2e`): folder -> subfolder -> back -> back passes in
  Chromium (Edge) with a Pixel 7 viewport. Run: `cd e2e; $env:E2E_CHANNEL="msedge"; npx playwright test`.
- DE/EN language toggle (hero + editor, stored in localStorage `ur-desk.lang`); hero "Sign in" descender clip fixed.
- Half-filled buttons can be saved: action parameters are validated when a button is pressed (`resolve_action` -> `invalidParams`),
  not when the layout is saved. The editor shows the real save error next to the status.
- OBS tested against a real OBS 31.1.2 (55 checks via a fake phone, all scene/source/mute/filter/record/virtual-cam/studio/hotkey
  actions pass). Not tested: stream start, replay buffer (not enabled in that OBS). OBS itself crashed twice in its Qt layer
  (`Qt6Widgets.dll`) while studio mode was toggled over WebSocket; not caused by UR-DESK.
- Release build opens no console window (`#![windows_subsystem = "windows"]`, PE subsystem verified = GUI; helper processes use `CREATE_NO_WINDOW`).
- Phone: after the first pairing a "add to home screen" guide appears once (iOS Safari / Android Chrome steps, de/en by phone language,
  skipped when already running standalone; `HomeScreenGuide.tsx`, seen flag `urdesk.guideSeen`). e2e: `guide.spec.ts`.
- Editor sidebar reorganised: search pinned at the top (glass style), collapsible category groups with counts (state saved in
  localStorage `urdesk.palOpen`), OBS connection status pinned at the bottom.

- Editor form fields for the selected button (icons, colours); German/English toggle for editor and hero.
- About dialog (`ui/about.js`, `src-tauri/src/about.rs`): version, repository link, log/data folder shortcuts
  (`open_folder`), manual update check against `https://api.github.com/repos/eAzTea/ur-desk/releases/latest`
  (install nothing, link to the download page). `ureq` 3 as the only new dependency.
- NSIS installer config (`targets: ["nsis"]`, per-user, de/en) - `npx tauri build` produces
  `target\release\ur-desk.exe` and `target\release\bundle\nsis\UR-DESK_0.1.0_x64-setup.exe`;
  silent install/uninstall verified, installed app opens without a console, user data survives uninstall.
- `README.md` (English, with screenshots in `docs/img`), `CHANGELOG.md`, `LICENSE` (MIT), `docs/MANUAL_TESTS.md`.

## Open
- Audio (master + per application, mic mute, sliders, two-way state), macros.
- OBS: live state on buttons (e.g. lit while muted/recording).
- Import/export with a confirmation list, tray, autostart, DPAPI for the OBS password.
- Publishing the repo (merge with `origin/main`, push) and the GitHub release with assets.
- More e2e (pairing, unpaired press rejected, ack/error, offline overlay).
- Auto-dive when the app starts with a phone already connected (open question).
- Portrait phone tiles are tall and narrow in a 4x3 grid (landscape is fine).
- Network address cannot be chosen in the UI yet (`set_network` command exists, no UI); the server auto-picks
  and follows the PC's IP. Firewall helpers (`get_firewall`, `add_firewall_rule`) also have no UI yet.

## Decisions
- Rust backend; the phone only sends "element X pressed". Actions and parameters live only on the PC.
- Plain HTTP on the LAN (trusted networks only). A changed IP requires pairing again.
- Tauri `dragDropEnabled: false`; HTML5 `dragstart` still did not fire in WebView2, so the editor uses pointer events (`dragSource`).
- Do not use the CSS class `.nav` in the editor: the hero page defines a global `.nav` (absolute). Folder tiles use `navtile`.

## Known limits
- Real iPhone / Android not tested by me; Playwright WebKit is not Safari on iOS.
- Simulated input does not reach programs running as administrator.
- Spotify cannot autoplay a playlist (the link opens, play via media key); `sound.play` is WAV only and plays on the PC;
  Game Bar actions need Xbox Game Bar; plain HTTP on the LAN can be sniffed.
- Playwright browser download fails here: only installed Edge is used for e2e; WebKit not installed.
- The OBS password is stored in plain text in the local config file.
- Updates are manual: the About dialog only checks the GitHub releases API. No signed Tauri updater
  (would need keys plus a `latest.json`), and the updater was only tested against a 404 (no release yet).
- Installer/update check verified on one Windows 11 machine only, not on a clean PC. Files are not code-signed
  (SmartScreen warning).
- No shutdown/sleep actions yet; only `system.lock` exists.
