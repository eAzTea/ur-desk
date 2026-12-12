# PROGRESS

Working name: **UR-DESK** (change it only in `brand.json`, then `npm run brand`).

## Done
- Phase 1 (vertical slice): Rust core (`deck-protocol`, `deck-core`, `deck-windows`, `deck-server`), Tauri 2 desktop app,
  embedded HTTP + WebSocket server, QR/code pairing with confirmation on the PC, per-device tokens, Origin/Host checks,
  rate-limited pairing, play/pause media key, built-in self-test.
- Desktop UI from the user's design (`apps/desktop/ui`, vanilla JS, green): hero scene, QR lanyard, animated dive into the editor
  once a phone connects, editor (grid, drag, appearance, live sync), glass look for buttons.
- Phone web app (`apps/mobile`, React, green glass tiles, logo).
- Logo `apps/desktop/logo.svg` -> all icons via `npm run icons` (`scripts/make-icons.mjs`).

## Open
- Folders on the grid, back tile, phone navigation, pages with swipe.
- Action catalog with editor forms; Windows actions (apps, files/folders/URLs, hotkeys, commands, lock).
- Macros, Audio (master + per application, sliders), OBS (obs-websocket 5), import/export, tray, autostart, installer.
- Playwright suite (`npm run e2e`), manual test checklist.

## Decisions
- Rust backend; the phone only sends "element X pressed". Actions and parameters live only on the PC.
- Plain HTTP on the LAN (trusted networks only). A changed IP requires pairing again.
- Tauri `dragDropEnabled: false`, otherwise WebView2 blocks HTML5 drag and drop in the editor.

## Known limits
- Real iPhone / Android not tested by me; Playwright WebKit is not Safari on iOS.
- Simulated input does not reach programs running as administrator.
