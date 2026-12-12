/*
 * Backend bridge for the desktop window. Every call is forwarded to a Tauri command that wraps the
 * matching `deck_core::Core` method (apps/desktop/src-tauri/src/main.rs). The UI only works inside the
 * app shell (`withGlobalTauri: true`); in a plain browser every call rejects and the UI shows
 * "backend not reachable".
 *
 * Payloads use the camelCase shapes of `crates/deck-core/src/views.rs` and
 * `crates/deck-protocol/src/model.rs`.
 */
(function () {
  'use strict';
  const UR = (window.UR = window.UR || {});

  const tauri = window.__TAURI__;
  const invoke = tauri && tauri.core && tauri.core.invoke;
  const listen = tauri && tauri.event && tauri.event.listen;
  const listeners = new Set();
  const emit = (e) => listeners.forEach((cb) => cb(e || { kind: 'changed' }));
  const call = (cmd, args) => (invoke ? invoke(cmd, args) : Promise.reject(new Error('no backend')));

  UR.bridge = {
    serverStatus: () => call('server_status'), // ServerStatus
    pairingView: () => call('pairing_view'), // PairingView | null
    devices: () => call('devices'), // DeviceView[]
    pendingPairings: () => call('pending_pairings'), // { id, name, verify, ... }[]
    confirmPairing: (id) => call('confirm_pairing', { id }), // boolean
    denyPairing: (id) => call('deny_pairing', { id }), // boolean
    removeDevice: (id) => call('remove_device', { id }), // boolean
    getConfig: () => call('config_get'), // Config
    saveConfig: (config) => call('config_save', { config }), // validates, persists, pushes to phones
    actionIds: () => call('action_ids'), // string[]
    actionCatalog: () => call('action_catalog'), // ActionInfo[] (id, category, icon, hold, fields[])
    testAction: (actionType, params) => call('action_test', { actionType, params }), // rejects with "code|detail"
    sourceList: (source) => call('source_list', { source }), // { label, value }[]
    pickPath: (what) => call('pick_path', { what }), // string | null
    // OBS Studio (obs-websocket 5). Rejections are strings like "obsAuth: OBS needs a password".
    obsGetSettings: () => call('obs_get_settings'), // { host, port, hasPassword }
    obsSaveSettings: (host, port, password) => call('obs_save_settings', { host, port, password }), // password: null keeps it
    obsInfo: () => call('obs_info'), // { obsVersion, websocketVersion, currentScene }
    obsScenes: () => call('obs_scenes'), // { current, scenes: string[] }
    obsSceneItems: (scene) => call('obs_scene_items', { scene: scene || null }), // { id, name, enabled }[]; no scene = live scene
    obsInputs: () => call('obs_inputs'), // string[]
    obsFilters: (source) => call('obs_filters', { source }), // { name, enabled }[]
    obsHotkeys: () => call('obs_hotkeys'), // string[]
    appInfo: () => call('app_info'), // { version, dataDir, logsDir, repo }
    checkUpdate: () => call('check_update'), // { current, latest, available, url, notes }; read-only, installs nothing
    openFolder: (which) => call('open_folder', { which }), // 'logs' | 'data' | 'releases'
    onEvent(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };

  if (listen) listen('core-event', (e) => emit(e.payload));
})();
