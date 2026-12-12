/*
 * Button editor ("Stream Deck" layout editor). Edits the persisted `Config`
 * (crates/deck-protocol/src/model.rs) through the bridge: profiles > folders > pages > button elements.
 */
(function () {
  'use strict';
  const UR = (window.UR = window.UR || {});
  const B = UR.bridge;

  UR.addStrings(
    {
      back: '← studio', profile: 'Profile', folder: 'Folder', page: 'Page', addPage: 'Add page', actions: 'Actions',
      palHint: 'Drag an action onto a button, or click it to assign it to the selected button.',
      noActions: 'No actions are registered by the backend.', title: 'Title', icon: 'Icon', color: 'Color', size: 'Size',
      cols: 'Columns', rows: 'Rows', colSpan: 'Width', rowSpan: 'Height', delete: 'Delete button',
      onTap: 'Tap', onLongPress: 'Long press', onPress: 'Press down', onRelease: 'Release', noAction: '— no action —',
      params: 'Parameters (JSON)', badJson: 'Not valid JSON — not saved.', saved: 'Saved', saving: 'Saving…', saveFailed: 'Save failed',
      newButton: 'Button', grid: 'Page grid', profileName: 'Profile name', folderName: 'Folder name',
      deleteFolder: 'Delete folder', deletePage: 'Delete page', deleteProfile: 'Delete profile', gridTooSmall: 'Buttons are in the way of that size.',
      noSpace: 'No room for that.', devs0: 'no phone', devs: '{n} connected', loadFailed: 'The configuration could not be loaded.',
      pageN: 'Page {n}', folderN: 'Folder {n}', profileN: 'Profile {n}', noActionWarn: 'no action', unknownAction: '{id} (not available)',
      'act.media.playPause': 'Play / Pause', 'act.media.next': 'Next track', 'act.media.previous': 'Previous track', 'act.media.mute': 'Mute',
    },
    {
      back: '← Studio', profile: 'Profil', folder: 'Ordner', page: 'Seite', addPage: 'Seite hinzufügen', actions: 'Aktionen',
      palHint: 'Ziehe eine Aktion auf einen Button oder klicke sie an, um sie dem gewählten Button zuzuweisen.',
      noActions: 'Das Backend hat keine Aktionen registriert.', title: 'Titel', icon: 'Symbol', color: 'Farbe', size: 'Größe',
      cols: 'Spalten', rows: 'Zeilen', colSpan: 'Breite', rowSpan: 'Höhe', delete: 'Button löschen',
      onTap: 'Tippen', onLongPress: 'Lang drücken', onPress: 'Drücken', onRelease: 'Loslassen', noAction: '— keine Aktion —',
      params: 'Parameter (JSON)', badJson: 'Kein gültiges JSON – wird nicht gespeichert.', saved: 'Gespeichert', saving: 'Speichere…', saveFailed: 'Speichern fehlgeschlagen',
      newButton: 'Button', grid: 'Seitenraster', profileName: 'Profilname', folderName: 'Ordnername',
      deleteFolder: 'Ordner löschen', deletePage: 'Seite löschen', deleteProfile: 'Profil löschen', gridTooSmall: 'Buttons stehen dieser Größe im Weg.',
      noSpace: 'Dafür ist kein Platz.', devs0: 'kein Handy', devs: '{n} verbunden', loadFailed: 'Die Konfiguration konnte nicht geladen werden.',
      pageN: 'Seite {n}', folderN: 'Ordner {n}', profileN: 'Profil {n}', noActionWarn: 'keine Aktion', unknownAction: '{id} (nicht verfügbar)',
      'act.media.playPause': 'Play / Pause', 'act.media.next': 'Nächster Titel', 'act.media.previous': 'Vorheriger Titel', 'act.media.mute': 'Stumm',
    }
  );

  UR.addStrings(
    {
      'cat.streamer': 'Streaming', 'cat.media': 'Media', 'cat.audio': 'Audio', 'cat.apps': 'Apps', 'cat.files': 'Files & links',
      'cat.keys': 'Keyboard', 'cat.system': 'System', 'cat.nav': 'Navigation', 'cat.other': 'Other',
      'act.nav.folder': 'Folder', 'act.nav.back': 'Back',
      'act.media.stop': 'Stop', 'act.volume.up': 'Volume up', 'act.volume.down': 'Volume down', 'act.volume.mute': 'Mute',
      'act.spotify.open': 'Open Spotify link', 'act.app.launch': 'Launch app', 'act.app.close': 'Close app',
      'act.open.url': 'Open link', 'act.open.path': 'Open folder or file', 'act.key.hotkey': 'Hotkey', 'act.key.hold': 'Hold key (push to talk)',
      'act.key.text': 'Type text', 'act.cmd.run': 'Run program', 'act.system.lock': 'Lock PC', 'act.sound.play': 'Play sound (soundboard)',
      'act.win.screenshot': 'Screenshot', 'act.win.gameBarClip': 'Save clip (Game Bar)', 'act.win.gameBarRecord': 'Game Bar recording',
      'act.win.desktop': 'Show desktop', 'act.win.taskManager': 'Task Manager', 'act.win.emoji': 'Emoji panel', 'act.win.clipboardHistory': 'Clipboard history',
      'fld.path': 'Path', 'fld.args': 'Arguments', 'fld.process': 'Process name', 'fld.force': 'Force close', 'fld.url': 'Link', 'fld.place': 'Place',
      'fld.program': 'Program', 'fld.cwd': 'Working folder', 'fld.hidden': 'Hide window', 'fld.combo': 'Key(s)', 'fld.text': 'Text', 'fld.link': 'Spotify link',
      'opt.custom': 'Custom path', 'opt.downloads': 'Downloads', 'opt.documents': 'Documents', 'opt.desktop': 'Desktop', 'opt.pictures': 'Pictures',
      'opt.videos': 'Videos', 'opt.music': 'Music', 'opt.thisPc': 'This PC', 'opt.recycleBin': 'Recycle bin',
      'hint.key.hold': 'The key stays down while you hold the button and is released when you let go. A rarely used key such as F13 works well for push to talk.',
      'hint.key.hotkey': 'Simulated keys do not reach programs that run as administrator, and some games ignore them.',
      'hint.spotify.open': 'Opens the playlist, album or track in Spotify. Spotify cannot be told to start playing by itself, so press play once; then use Play/Pause, Next and Volume buttons.',
      'hint.app.close': 'Closes the program like the X button. With "Force close" it is ended immediately and unsaved work is lost.',
      'hint.sound.play': 'Plays a .wav file on this PC. To reach your stream, route PC audio into OBS (for example Desktop Audio).',
      'hint.win.gameBarClip': 'Needs Xbox Game Bar and background recording enabled in Windows.',
      'hint.win.gameBarRecord': 'Needs Xbox Game Bar enabled in Windows.',
      'hint.cmd.run': 'Runs the program directly without a shell. Put each argument on its own line.',
      browse: 'Browse…', hold: 'Hold', test: 'Test', testOk: 'Worked', testing: 'Running…', search: 'Search actions…', noMatch: 'No matching action.',
      openFolder: 'Open folder', folderInfo: 'Tapping this button opens the folder on the phone. Double-click it here to edit its contents.',
      backInfo: 'Goes back to the previous folder on the phone.', stepsAdd: 'Add page', newFolder: 'New folder',
      'err.inputBlocked': 'Windows blocked the input (target runs as administrator?)', 'err.notFound': 'Not found', 'err.launchFailed': 'Could not start',
      'err.invalidParams': 'Invalid settings', 'err.actionUnavailable': 'Action not available', 'err.internal': 'Internal error',
      missing: 'incomplete', navigation: 'Navigation',
    },
    {
      'cat.streamer': 'Streaming', 'cat.media': 'Medien', 'cat.audio': 'Audio', 'cat.apps': 'Apps', 'cat.files': 'Dateien & Links',
      'cat.keys': 'Tastatur', 'cat.system': 'System', 'cat.nav': 'Navigation', 'cat.other': 'Sonstiges',
      'act.nav.folder': 'Ordner', 'act.nav.back': 'Zurück',
      'act.media.stop': 'Stopp', 'act.volume.up': 'Lauter', 'act.volume.down': 'Leiser', 'act.volume.mute': 'Stumm',
      'act.spotify.open': 'Spotify-Link öffnen', 'act.app.launch': 'App starten', 'act.app.close': 'App schließen',
      'act.open.url': 'Link öffnen', 'act.open.path': 'Ordner oder Datei öffnen', 'act.key.hotkey': 'Tastenkombination', 'act.key.hold': 'Taste halten (Push-to-Talk)',
      'act.key.text': 'Text tippen', 'act.cmd.run': 'Programm ausführen', 'act.system.lock': 'PC sperren', 'act.sound.play': 'Sound abspielen (Soundboard)',
      'act.win.screenshot': 'Screenshot', 'act.win.gameBarClip': 'Clip speichern (Game Bar)', 'act.win.gameBarRecord': 'Game-Bar-Aufnahme',
      'act.win.desktop': 'Desktop anzeigen', 'act.win.taskManager': 'Task-Manager', 'act.win.emoji': 'Emoji-Fenster', 'act.win.clipboardHistory': 'Zwischenablage-Verlauf',
      'fld.path': 'Pfad', 'fld.args': 'Argumente', 'fld.process': 'Prozessname', 'fld.force': 'Beenden erzwingen', 'fld.url': 'Link', 'fld.place': 'Ort',
      'fld.program': 'Programm', 'fld.cwd': 'Arbeitsordner', 'fld.hidden': 'Fenster verstecken', 'fld.combo': 'Taste(n)', 'fld.text': 'Text', 'fld.link': 'Spotify-Link',
      'opt.custom': 'Eigener Pfad', 'opt.downloads': 'Downloads', 'opt.documents': 'Dokumente', 'opt.desktop': 'Desktop', 'opt.pictures': 'Bilder',
      'opt.videos': 'Videos', 'opt.music': 'Musik', 'opt.thisPc': 'Dieser PC', 'opt.recycleBin': 'Papierkorb',
      'hint.key.hold': 'Die Taste bleibt gedrückt, solange du den Button hältst, und wird beim Loslassen freigegeben. Für Push-to-Talk eignet sich eine selten genutzte Taste wie F13.',
      'hint.key.hotkey': 'Simulierte Tasten erreichen keine Programme, die als Administrator laufen, und manche Spiele ignorieren sie.',
      'hint.spotify.open': 'Öffnet Playlist, Album oder Titel in Spotify. Spotify lässt sich nicht von außen zum Abspielen zwingen: einmal Play drücken, danach funktionieren Play/Pause, Weiter und Lautstärke-Buttons.',
      'hint.app.close': 'Schließt das Programm wie das X. Mit „Beenden erzwingen“ wird es sofort beendet, ungespeicherte Arbeit geht verloren.',
      'hint.sound.play': 'Spielt eine .wav-Datei auf diesem PC ab. Damit der Stream es hört, muss der PC-Ton in OBS landen (z. B. Desktop-Audio).',
      'hint.win.gameBarClip': 'Benötigt die Xbox Game Bar mit Hintergrundaufnahme in Windows.',
      'hint.win.gameBarRecord': 'Benötigt die Xbox Game Bar in Windows.',
      'hint.cmd.run': 'Startet das Programm direkt ohne Shell. Jedes Argument in eine eigene Zeile.',
      browse: 'Durchsuchen…', hold: 'Halten', test: 'Testen', testOk: 'Hat geklappt', testing: 'Läuft…', search: 'Aktionen suchen…', noMatch: 'Keine passende Aktion.',
      openFolder: 'Ordner öffnen', folderInfo: 'Ein Tipp auf diesen Button öffnet den Ordner am Handy. Hier Doppelklick, um den Inhalt zu bearbeiten.',
      backInfo: 'Geht am Handy zum vorherigen Ordner zurück.', stepsAdd: 'Seite hinzufügen', newFolder: 'Neuer Ordner',
      'err.inputBlocked': 'Windows hat die Eingabe blockiert (Ziel als Administrator?)', 'err.notFound': 'Nicht gefunden', 'err.launchFailed': 'Konnte nicht gestartet werden',
      'err.invalidParams': 'Ungültige Einstellung', 'err.actionUnavailable': 'Aktion nicht verfügbar', 'err.internal': 'Interner Fehler',
      missing: 'unvollständig', navigation: 'Navigation',
    }
  );

  /* Icon names are stored in the config; packages/ui/src/icons.tsx must know the same names (see BRIDGE.md). */
  const F = 'fill="currentColor"';
  const S = 'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"';
  const ICONS = {
    'play-pause': `<path ${F} d="M3 5.5v13a.8.8 0 0 0 1.2.7l9-6.5a.8.8 0 0 0 0-1.3l-9-6.5A.8.8 0 0 0 3 5.5Z"/><rect ${F} x="16" y="5" width="2.2" height="14" rx="1"/><rect ${F} x="20" y="5" width="2.2" height="14" rx="1"/>`,
    play: `<path ${F} d="M7 4.6v14.8a.8.8 0 0 0 1.2.7l12-7.4a.8.8 0 0 0 0-1.4L8.2 3.9A.8.8 0 0 0 7 4.6Z"/>`,
    pause: `<rect ${F} x="6" y="4.5" width="4" height="15" rx="1.2"/><rect ${F} x="14" y="4.5" width="4" height="15" rx="1.2"/>`,
    next: `<path ${F} d="M5 5.4v13.2a.8.8 0 0 0 1.2.7l9.4-6.6a.8.8 0 0 0 0-1.4L6.2 4.7A.8.8 0 0 0 5 5.4Z"/><rect ${F} x="17" y="5" width="2.6" height="14" rx="1.1"/>`,
    previous: `<path ${F} d="M19 5.4v13.2a.8.8 0 0 1-1.2.7l-9.4-6.6a.8.8 0 0 1 0-1.4l9.4-6.6A.8.8 0 0 1 19 5.4Z"/><rect ${F} x="4.4" y="5" width="2.6" height="14" rx="1.1"/>`,
    'volume-up': `<path ${F} d="M4 9.5v5h3.5l4.5 4v-13l-4.5 4Z"/><path ${S} d="M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"/>`,
    'volume-down': `<path ${F} d="M4 9.5v5h3.5l4.5 4v-13l-4.5 4Z"/><path ${S} d="M15.5 9a4.5 4.5 0 0 1 0 6"/>`,
    mute: `<path ${F} d="M4 9.5v5h3.5l4.5 4v-13l-4.5 4Z"/><path ${S} d="M16 9.5l5 5M21 9.5l-5 5"/>`,
    star: `<path ${F} d="M12 3.2l2.7 5.6 6.1.8-4.5 4.2 1.1 6-5.4-3-5.4 3 1.1-6L3.2 9.6l6.1-.8Z"/>`,
    folder: `<path ${S} d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>`,
    back: `<path ${S} d="M10 6l-6 6 6 6M4 12h16"/>`,
    app: `<rect ${S} x="3" y="4" width="18" height="16" rx="2.5"/><path ${S} d="M3 9h18"/>`,
    globe: `<circle ${S} cx="12" cy="12" r="9"/><path ${S} d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>`,
    keyboard: `<rect ${S} x="2.5" y="6" width="19" height="12" rx="2.5"/><path ${S} d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M7 14.5h10"/>`,
    lock: `<rect ${S} x="5" y="11" width="14" height="9" rx="2"/><path ${S} d="M8 11V8a4 4 0 0 1 8 0v3"/>`,
    terminal: `<path ${S} d="M5 7l5 5-5 5M12 18h7"/>`,
    music: `<path ${S} d="M9 18V6l11-2v12"/><circle ${S} cx="6" cy="18" r="3"/><circle ${S} cx="17" cy="16" r="3"/>`,
    record: `<circle ${F} cx="12" cy="12" r="5.5"/><circle ${S} cx="12" cy="12" r="9"/>`,
    scene: `<rect ${S} x="3" y="6" width="13" height="12" rx="2.5"/><path ${S} d="M16 10.5l5-3v9l-5-3"/>`,
    stream: `<circle ${F} cx="12" cy="12" r="2"/><path ${S} d="M7.5 7.5a6.5 6.5 0 0 0 0 9M16.5 7.5a6.5 6.5 0 0 1 0 9M4.5 4.5a10.5 10.5 0 0 0 0 15M19.5 4.5a10.5 10.5 0 0 1 0 15"/>`,
    mic: `<rect ${S} x="9" y="3" width="6" height="11" rx="3"/><path ${S} d="M5 11a7 7 0 0 0 14 0M12 18v3"/>`,
    bolt: `<path ${S} d="M13 3L5 14h6l-1 7 8-11h-6Z"/>`,
    stop: `<rect ${F} x="6" y="6" width="12" height="12" rx="2"/>`,
    file: `<path ${S} d="M6 3h8l5 5v13H6ZM14 3v5h5"/>`,
    close: `<path ${S} d="M6 6l12 12M18 6L6 18"/>`,
    camera: `<path ${S} d="M4 8h3l1.5-2h7L17 8h3v11H4zM12 11.5a3 3 0 100 6 3 3 0 000-6z"/>`,
    chat: `<path ${S} d="M4 5h16v11H9l-5 4z"/>`,
    clip: `<path ${S} d="M6 6a2.5 2.5 0 110 5 2.5 2.5 0 010-5zM6 13a2.5 2.5 0 110 5 2.5 2.5 0 010-5zM8 9.5L20 17M8 14.5L20 7"/>`,
    power: `<path ${S} d="M12 3v8M7 6.5a7 7 0 1010 0"/>`,
    monitor: `<path ${S} d="M3 5h18v11H3zM9 20h6M12 16v4"/>`,
    text: `<path ${S} d="M5 6h14M12 6v13M9 19h6"/>`,
    eye: `<path ${S} d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle ${S} cx="12" cy="12" r="3"/>`,
    'eye-off': `<path ${S} d="M4 4l16 16M9.9 5.8A9.6 9.6 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a16 16 0 0 1-3 3.8M6.2 7.6A16 16 0 0 0 2.5 12S6 18.5 12 18.5a9.5 9.5 0 0 0 3.9-.8"/>`,
    'mic-off': `<rect ${S} x="9" y="3" width="6" height="11" rx="3"/><path ${S} d="M5 11a7 7 0 0 0 14 0M12 18v3M3 3l18 18"/>`,
    broadcast: `<circle ${F} cx="12" cy="12" r="2"/><path ${S} d="M7.5 7.5a6.5 6.5 0 0 0 0 9M16.5 7.5a6.5 6.5 0 0 1 0 9"/>`,
    replay: `<path ${S} d="M4 12a8 8 0 1 0 2.6-5.9M4 4v4h4"/><path ${F} d="M10.5 9v6l4.5-3Z"/>`,
  };
  const svg = (name, extra) =>
    `<svg viewBox="0 0 24 24" aria-hidden="true" ${extra || ''}>${ICONS[name] || `<rect ${F} x="5" y="5" width="14" height="14" rx="3"/>`}</svg>`;
  const COLORS = ['#1a7a55', '#22b573', '#f0b429', '#f06565', '#a855f7', '#ec4899', '#14b8a6', '#64748b'];
  const GESTURES = [['onTap', 'onTap'], ['onLongPress', 'onLongPress'], ['onPress', 'onPress'], ['onRelease', 'onRelease']];

  const rid = () => Math.random().toString(36).slice(2, 8);
  const actLabel = (id) => {
    const s = UR.t('act.' + id);
    return s === 'act.' + id ? id : s;
  };
  const h = (tag, props, ...kids) => {
    const n = document.createElement(tag);
    Object.entries(props || {}).forEach(([k, v]) => {
      if (k === 'class') n.className = v;
      else if (k === 'html') n.innerHTML = v;
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      else if (v !== false && v != null) n.setAttribute(k, v === true ? '' : v);
    });
    kids.flat().forEach((c) => c != null && n.append(c.nodeType ? c : document.createTextNode(c)));
    return n;
  };
  UR.h = h;

  let root, cfg = null, actions = [], catalog = [], loadError = false, query = '';
  const sourceCache = {};
  const CAT_ORDER = ['streamer', 'media', 'audio', 'apps', 'files', 'keys', 'system', 'obs', 'other'];
  const info = (id) => catalog.find((a) => a.id === id);
  const defaultParams = (id) => {
    const params = {};
    ((info(id) && info(id).fields) || []).forEach((f) => { if (f.default !== undefined) params[f.key] = f.default; });
    return params;
  };
  const isIncomplete = (inst) => {
    const a = info(inst.type);
    return !!a && a.fields.some((f) => f.required && !String((inst.params || {})[f.key] ?? '').trim());
  };
  let sel = { profile: null, folder: null, page: null, el: null };
  let saveTimer = 0, statusKey = 'saved', devCount = 0;
  const ui = {};

  /* ---------- selection helpers ---------- */
  const profile = () => cfg.profiles.find((p) => p.id === sel.profile) || cfg.profiles[0];
  const folder = () => profile().folders.find((f) => f.id === sel.folder) || profile().folders[0];
  const page = () => folder().pages.find((p) => p.id === sel.page) || folder().pages[0];
  const element = () => page().elements.find((e) => e.id === sel.el) || null;
  function normalizeSel() {
    sel.profile = profile().id;
    sel.folder = folder().id;
    sel.page = page().id;
    if (sel.el && !element()) sel.el = null;
  }

  /* ---------- persistence ---------- */
  function setStatus(key) {
    statusKey = key;
    if (ui.status) {
      ui.status.textContent = UR.t(key);
      ui.status.classList.toggle('err', key === 'saveFailed');
    }
  }
  function commit() {
    setStatus('saving');
    clearTimeout(saveTimer);
    saveTimer = setTimeout(flush, 450);
  }
  async function flush() {
    clearTimeout(saveTimer);
    saveTimer = 0;
    if (!cfg) return;
    try {
      await B.saveConfig(cfg);
      if (!saveTimer) setStatus('saved');
    } catch (e) {
      setStatus('saveFailed');
      if (ui.status) {
        const msg = String((e && e.message) || e || '');
        ui.status.title = msg;
        if (msg) ui.status.textContent = UR.t('saveFailed') + ': ' + msg.slice(0, 60);
      }
    }
  }

  /* ---------- grid geometry ---------- */
  function covers(e, c, r) {
    return c >= e.col && c < e.col + e.colSpan && r >= e.row && r < e.row + e.rowSpan;
  }
  function fits(pg, col, row, cs, rs, ignoreId) {
    if (col < 0 || row < 0 || col + cs > pg.cols || row + rs > pg.rows) return false;
    return !pg.elements.some(
      (o) => o.id !== ignoreId && col < o.col + o.colSpan && col + cs > o.col && row < o.row + o.rowSpan && row + rs > o.row
    );
  }
  function firstFree(pg) {
    for (let r = 0; r < pg.rows; r++) for (let c = 0; c < pg.cols; c++) if (fits(pg, c, r, 1, 1)) return [c, r];
    return null;
  }
  const backElement = (col, row) => ({
    id: 'el-' + rid(), col, row, colSpan: 1, rowSpan: 1, kind: 'back',
    appearance: { title: UR.t('act.nav.back'), icon: 'back', color: COLORS[0] }, bindings: {},
  });
  function newFolderElement(col, row) {
    const prof = profile();
    const f = { id: 'folder-' + rid(), name: UR.t('folderN', { n: prof.folders.length }), pages: [{ id: 'page-' + rid(), cols: 4, rows: 3, elements: [backElement(3, 0)] }] };
    prof.folders.push(f);
    return {
      id: 'el-' + rid(), col, row, colSpan: 1, rowSpan: 1, kind: 'folder', target: f.id,
      appearance: { title: f.name, icon: 'folder', color: COLORS[1] }, bindings: {},
    };
  }
  function newElement(col, row, actionId) {
    if (actionId === 'nav.folder') return newFolderElement(col, row);
    if (actionId === 'nav.back') return backElement(col, row);
    const a = actionId && info(actionId);
    const e = {
      id: 'el-' + rid(), col, row, colSpan: 1, rowSpan: 1, kind: 'button',
      appearance: { title: actionId ? actLabel(actionId) : UR.t('newButton'), color: COLORS[0] },
      bindings: {},
    };
    if (a && a.icon) e.appearance.icon = a.icon;
    if (actionId) setAction(e, actionId);
    return e;
  }
  /** Binds an action: hold actions use press+release, others the given gesture (tap by default). */
  function setAction(e, actionId, gesture) {
    const a = info(actionId);
    const inst = () => ({ type: actionId, params: defaultParams(actionId) });
    if (a && a.hold) {
      e.bindings.onPress = inst();
      e.bindings.onRelease = inst();
    } else {
      e.bindings[gesture || 'onTap'] = inst();
    }
  }
  function addElementAt(col, row, actionId) {
    const pg = page();
    if (!fits(pg, col, row, 1, 1)) return flashStatus('noSpace');
    const e = newElement(col, row, actionId);
    pg.elements.push(e);
    sel.el = e.id;
    commit();
    renderAll();
  }
  /** Removes a folder and every folder reachable from it (their buttons would dangle otherwise). */
  function removeFolderTree(id) {
    const prof = profile();
    const f = prof.folders.find((x) => x.id === id);
    if (!f || id === prof.rootFolder) return;
    prof.folders = prof.folders.filter((x) => x.id !== id);
    f.pages.forEach((pg) => pg.elements.forEach((e) => e.kind === 'folder' && e.target && removeFolderTree(e.target)));
  }
  function deleteElement(e) {
    const pg = page();
    pg.elements = pg.elements.filter((x) => x.id !== e.id);
    if (e.kind === 'folder' && e.target) removeFolderTree(e.target);
    sel.el = null;
    normalizeSel();
    commit();
    renderAll();
  }
  function enterFolder(id) {
    if (!profile().folders.some((f) => f.id === id)) return;
    sel.folder = id;
    sel.page = sel.el = null;
    normalizeSel();
    renderAll();
  }
  /** Folder that contains a link to the given folder, or null for the root. */
  function parentFolder(id) {
    return profile().folders.find((f) => f.pages.some((pg) => pg.elements.some((e) => e.kind === 'folder' && e.target === id))) || null;
  }
  function flashStatus(key) {
    setStatus(key);
    setTimeout(() => statusKey === key && setStatus('saved'), 1800);
  }

  /* ---------- rendering ---------- */
  function renderAll() {
    renderTop();
    renderPalette();
    renderTabs();
    renderGrid();
    renderInspector();
  }

  function renderTop() {
    const mkSel = (items, cur, onChange) =>
      h('select', { onchange: (e) => onChange(e.target.value) }, items.map((i) => h('option', { value: i.id, selected: i.id === cur }, i.name)));
    // Folders, pages and profiles can only be created once the phone can navigate them (phase 3).
    const group = (label, items, cur, onChange) =>
      items.length > 1 ? h('div', { class: 'ed-sel' }, h('label', {}, label), mkSel(items, cur, onChange)) : null;
    const inFolder = sel.folder && sel.folder !== profile().rootFolder;
    const goUp = () => enterFolder((parentFolder(sel.folder) || { id: profile().rootFolder }).id);
    ui.sel.replaceChildren(
      ...[
        inFolder ? h('div', { class: 'ed-sel' }, h('button', { class: 'ed-btn small', onclick: goUp }, '← ' + UR.t('act.nav.back'))) : null,
        group(UR.t('profile'), cfg.profiles, sel.profile, (v) => { sel.profile = v; sel.folder = sel.page = sel.el = null; normalizeSel(); renderAll(); }),
        group(UR.t('folder'), profile().folders, sel.folder, (v) => { sel.folder = v; sel.page = sel.el = null; normalizeSel(); renderAll(); }),
      ].filter(Boolean)
    );
  }

  /**
   * Pointer based drag and drop. WebView2's native HTML5 drag is unreliable, so a tile or
   * palette chip follows the pointer with a ghost and drops on the nearest `.cell`/`.tile`
   * that has a `_drop(payload)` handler.
   */
  let dragSuppressClick = false;
  function dragSource(node, getPayload, label) {
    node.addEventListener('pointerdown', (down) => {
      if (down.button !== 0) return;
      const sx = down.clientX, sy = down.clientY;
      let ghost = null, hover = null, active = false;
      const payload = getPayload();
      const targetAt = (x, y) => {
        const el = document.elementsFromPoint(x, y).find((n) => n._drop && n !== node);
        return el || null;
      };
      const move = (ev) => {
        if (!active) {
          if (Math.hypot(ev.clientX - sx, ev.clientY - sy) < 6) return;
          active = true;
          ghost = h('div', { class: 'drag-ghost' }, label());
          document.body.append(ghost);
          node.classList.add('dragging');
        }
        ghost.style.left = ev.clientX + 'px';
        ghost.style.top = ev.clientY + 'px';
        const t = targetAt(ev.clientX, ev.clientY);
        if (t !== hover) {
          if (hover) hover.classList.remove('over');
          hover = t && (!t._accepts || t._accepts(payload)) ? t : null;
          if (hover) hover.classList.add('over');
        }
      };
      const end = (ev) => {
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', end);
        window.removeEventListener('pointercancel', end);
        if (!active) return;
        ghost.remove();
        node.classList.remove('dragging');
        if (hover) hover.classList.remove('over');
        dragSuppressClick = true;
        setTimeout(() => { dragSuppressClick = false; }, 0);
        if (ev.type === 'pointerup' && hover) hover._drop(payload);
      };
      window.addEventListener('pointermove', move);
      window.addEventListener('pointerup', end);
      window.addEventListener('pointercancel', end);
    });
  }

  function paletteChip(id, icon) {
    const chip = h('button', {
      class: 'chip', title: actLabel(id),
      onclick: () => { if (!dragSuppressClick) assignOrCreate(id); },
    }, h('span', { html: svg(icon) }), h('span', {}, actLabel(id)));
    dragSource(chip, () => ({ action: id }), () => actLabel(id));
    return chip;
  }

  let obsOnline = false;
  function setObs(on) {
    obsOnline = on;
    ui.obsDot.classList.toggle('on', on);
    ui.obsTxt.textContent = UR.t(on ? 'obsOn' : 'obsOff');
  }
  async function refreshObs() {
    setObs(UR.obs ? await UR.obs.ping() : false);
  }

  // Open palette groups are remembered between sessions; the first run shows only the essentials.
  const openGroups = new Set((() => {
    try { return JSON.parse(localStorage.getItem('urdesk.palOpen') || 'null') || ['nav', 'streamer']; } catch { return ['nav', 'streamer']; }
  })());
  function toggleGroup(cat) {
    if (openGroups.has(cat)) openGroups.delete(cat); else openGroups.add(cat);
    try { localStorage.setItem('urdesk.palOpen', JSON.stringify([...openGroups])); } catch { /* storage unavailable */ }
    renderPalette();
  }

  function renderPalette() {
    const q = query.trim().toLowerCase();
    const groups = [['nav', [{ id: 'nav.folder', icon: 'folder' }, { id: 'nav.back', icon: 'back' }]]];
    CAT_ORDER.concat([...new Set(catalog.map((a) => a.category))].filter((c) => !CAT_ORDER.includes(c))).forEach((cat) => {
      const items = catalog.filter((a) => a.category === cat);
      if (items.length) groups.push([cat, items]);
    });
    const body = [];
    groups.forEach(([cat, items]) => {
      const shown = items.filter((a) => !q || actLabel(a.id).toLowerCase().includes(q) || a.id.toLowerCase().includes(q));
      if (!shown.length) return;
      // A search always expands the matching groups.
      const open = !!q || openGroups.has(cat);
      const head = h('button', {
        class: 'pal-head', type: 'button', 'aria-expanded': String(open), onclick: () => { if (!q) toggleGroup(cat); },
      }, h('span', { class: 'pal-chev', html: '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" d="m9 6 6 6-6 6"/></svg>' }),
      h('span', { class: 'pal-name' }, UR.t('cat.' + cat)), h('span', { class: 'pal-count' }, String(shown.length)));
      const group = h('section', { class: 'pal-group' + (open ? ' open' : '') }, head);
      if (open) group.append(h('div', { class: 'pal-items' }, ...shown.map((a) => paletteChip(a.id, a.icon))));
      body.push(group);
    });
    ui.palList.replaceChildren(...(body.length ? body : [h('p', { class: 'hint-t' }, catalog.length ? UR.t('noMatch') : UR.t('noActions'))]));
  }

  function assignOrCreate(id) {
    const e = element();
    const isNav = id.startsWith('nav.');
    if (e && e.kind === 'button' && !isNav) {
      const a = info(id);
      if (a && a.hold) {
        delete e.bindings.onPress;
        delete e.bindings.onRelease;
      }
      setAction(e, id);
      if (!e.appearance.icon && a && a.icon) e.appearance.icon = a.icon;
      if (!e.appearance.title || e.appearance.title === UR.t('newButton')) e.appearance.title = actLabel(id);
      commit();
      renderGrid();
      renderInspector();
    } else {
      const free = firstFree(page());
      free ? addElementAt(free[0], free[1], id) : flashStatus('noSpace');
    }
  }

  function renderTabs() {
    const f = folder();
    ui.tabs.replaceChildren(
      ...f.pages.map((p, i) => h('button', { class: 'ed-tab' + (p.id === sel.page ? ' on' : ''), onclick: () => { sel.page = p.id; sel.el = null; renderAll(); } }, UR.t('pageN', { n: i + 1 }))),
      h('button', { class: 'ed-tab add', title: UR.t('addPage'), 'aria-label': UR.t('addPage'), onclick: () => {
        const prev = page();
        const np = { id: 'page-' + rid(), cols: prev.cols, rows: prev.rows, elements: [] };
        f.pages.push(np);
        sel.page = np.id;
        sel.el = null;
        commit();
        renderAll();
      } }, '+')
    );
  }

  function fitGrid() {
    const pg = page();
    const box = ui.stage;
    const pad = 36;
    const aw = Math.max(200, box.clientWidth - pad), ah = Math.max(100, box.clientHeight - pad);
    const ratio = 2.16; // landscape iPhone Pro
    const hgt = Math.min(ah, aw / ratio);
    ui.phone.style.height = hgt + 'px';
    ui.phone.style.width = hgt * ratio + 'px';
    ui.phone.style.setProperty('--u', hgt / 62 + 'px');
    ui.grid.style.gridTemplateColumns = `repeat(${pg.cols},minmax(0,1fr))`;
    ui.grid.style.gridTemplateRows = `repeat(${pg.rows},minmax(0,1fr))`;
  }

  function renderGrid() {
    const pg = page();
    ui.grid.replaceChildren();
    for (let r = 0; r < pg.rows; r++)
      for (let c = 0; c < pg.cols; c++) {
        if (pg.elements.some((e) => covers(e, c, r))) continue;
        const cell = h('div', {
          class: 'cell', title: UR.t('newButton'),
          onclick: () => addElementAt(c, r),
        }, '+');
        cell._drop = (p) => dropOnCell(p, c, r);
        cell.style.gridColumn = c + 1;
        cell.style.gridRow = r + 1;
        ui.grid.append(cell);
      }
    pg.elements.forEach((e) => {
      const bound = [e.bindings.onTap, e.bindings.onLongPress, e.bindings.onPress, e.bindings.onRelease].filter(Boolean);
      const nav = e.kind !== 'button';
      const incomplete = bound.some(isIncomplete);
      const tile = h('div', {
        class: 'tile' + (e.id === sel.el ? ' sel' : '') + (nav ? ' navtile' : bound.length && !incomplete ? '' : ' noact'),
        tabindex: 0, 'data-id': e.id,
        title: nav ? actLabel('nav.' + e.kind) : incomplete ? UR.t('missing') : bound.length ? actLabel(bound[0].type) : UR.t('noActionWarn'),
        onclick: () => { if (dragSuppressClick) return; sel.el = e.id; renderGrid(); renderInspector(); },
        ondblclick: () => {
          if (e.kind === 'folder') enterFolder(e.target);
          else if (e.kind === 'back') enterFolder((parentFolder(sel.folder) || { id: profile().rootFolder }).id);
        },
      });
      tile._accepts = (p) => p.el ? p.el !== e.id : !p.action.startsWith('nav.') && e.kind === 'button';
      tile._drop = (p) => {
        if (p.el) return swapElements(p.el, e);
        sel.el = e.id;
        assignOrCreate(p.action);
      };
      dragSource(tile, () => ({ el: e.id }), () => e.appearance.title || actLabel(e.kind === 'button' ? 'cmd.run' : 'nav.' + e.kind));
      tile.style.gridColumn = `${e.col + 1} / span ${e.colSpan}`;
      tile.style.gridRow = `${e.row + 1} / span ${e.rowSpan}`;
      tile.style.setProperty('--tc', e.appearance.color || '#1a7a55');
      tile.innerHTML = (e.appearance.icon ? svg(e.appearance.icon) : '') + `<span>${UR.esc(e.appearance.title || '')}</span>`;
      ui.grid.append(tile);
    });
    fitGrid();
  }

  /** Dropping a button onto another one swaps their places when both still fit. */
  function swapElements(draggedId, target) {
    const pg = page();
    const a = pg.elements.find((x) => x.id === draggedId);
    if (!a) return;
    const aPos = [a.col, a.row];
    const fitsAt = (el, col, row) => {
      if (col < 0 || row < 0 || col + el.colSpan > pg.cols || row + el.rowSpan > pg.rows) return false;
      return !pg.elements.some((o) => o.id !== a.id && o.id !== target.id && col < o.col + o.colSpan && col + el.colSpan > o.col && row < o.row + o.rowSpan && row + el.rowSpan > o.row);
    };
    const overlap = (c1, r1, w1, h1, c2, r2, w2, h2) => c1 < c2 + w2 && c1 + w1 > c2 && r1 < r2 + h2 && r1 + h1 > r2;
    if (!fitsAt(a, target.col, target.row) || !fitsAt(target, aPos[0], aPos[1]) ||
        overlap(target.col, target.row, a.colSpan, a.rowSpan, aPos[0], aPos[1], target.colSpan, target.rowSpan)) {
      return flashStatus('noSpace');
    }
    a.col = target.col; a.row = target.row;
    target.col = aPos[0]; target.row = aPos[1];
    commit();
    renderGrid();
    renderInspector();
  }

  function dropOnCell(p, c, r) {
    const pg = page();
    if (p.action) return addElementAt(c, r, p.action);
    const e = pg.elements.find((x) => x.id === p.el);
    if (!e) return;
    if (!fits(pg, c, r, e.colSpan, e.rowSpan, e.id)) return flashStatus('noSpace');
    e.col = c;
    e.row = r;
    commit();
    renderGrid();
    renderInspector();
  }

  /* ---------- inspector ---------- */
  const field = (label, ...kids) => h('div', { class: 'f' }, h('label', {}, label), kids);

  function renderInspector() {
    const e = element();
    ui.insp.replaceChildren(e ? elementForm(e) : pageForm());
  }

  function elementForm(e) {
    const refreshTile = () => { renderGrid(); };
    const titleIn = h('input', { type: 'text', value: e.appearance.title || '', maxlength: 24, oninput: (ev) => { e.appearance.title = ev.target.value; commit(); refreshTile(); } });
    const iconBtns = h('div', { class: 'icons' },
      h('button', { class: !e.appearance.icon ? 'on' : '', title: '—', onclick: () => { delete e.appearance.icon; commit(); renderGrid(); renderInspector(); } }, '—'),
      Object.keys(ICONS).map((n) => h('button', { class: e.appearance.icon === n ? 'on' : '', title: n, html: svg(n), onclick: () => { e.appearance.icon = n; commit(); renderGrid(); renderInspector(); } })));
    const setColor = (c) => { e.appearance.color = c; commit(); renderGrid(); };
    const colorIn = h('input', { type: 'color', value: /^#[0-9a-f]{6}$/i.test(e.appearance.color || '') ? e.appearance.color : '#1a7a55', oninput: (ev) => { setColor(ev.target.value); }, onchange: () => renderInspector() });
    const swatches = h('div', { class: 'swatches' },
      COLORS.map((c) => { const b = h('button', { class: e.appearance.color === c ? 'on' : '', title: c, onclick: () => { setColor(c); renderInspector(); } }); b.style.background = c; return b; }), colorIn);

    const pg = page();
    const slotDefs = [
      { label: UR.t('onTap'), keys: ['onTap'], hold: false },
      { label: UR.t('onLongPress'), keys: ['onLongPress'], hold: false },
      { label: UR.t('hold'), keys: ['onPress', 'onRelease'], hold: true },
    ];
    const binds = e.kind !== 'button' ? [h('p', { class: 'hint-t' }, UR.t(e.kind === 'folder' ? 'folderInfo' : 'backInfo'))] : slotDefs.map((slot) => bindSlot(e, slot));
    const num = (val, min, max, onChange) => h('input', { type: 'number', value: val, min, max, onchange: (ev) => onChange(Math.max(min, Math.min(max, parseInt(ev.target.value, 10) || min))) });
    const resize = (cs, rs) => {
      if (!fits(pg, e.col, e.row, cs, rs, e.id)) { flashStatus('gridTooSmall'); return renderInspector(); }
      e.colSpan = cs; e.rowSpan = rs; commit(); renderGrid(); renderInspector();
    };
    const folderTitle = e.kind === 'folder'
      ? (v) => { const f = profile().folders.find((x) => x.id === e.target); if (f) f.name = v || f.name; }
      : null;
    if (folderTitle) titleIn.addEventListener('input', (ev) => folderTitle(ev.target.value));
    return h('div', {},
      field(UR.t('title'), titleIn),
      field(UR.t('icon'), iconBtns),
      field(UR.t('color'), swatches),
      h('div', { class: 'f' }, h('label', {}, e.kind === 'button' ? UR.t('actions') : UR.t('navigation')), binds,
        e.kind === 'folder' ? h('button', { class: 'ed-btn', onclick: () => enterFolder(e.target) }, UR.t('openFolder')) : null),
      field(UR.t('size'), h('div', { class: 'row2' },
        h('label', {}, UR.t('colSpan'), num(e.colSpan, 1, pg.cols - e.col, (v) => resize(v, e.rowSpan))),
        h('label', {}, UR.t('rowSpan'), num(e.rowSpan, 1, pg.rows - e.row, (v) => resize(e.colSpan, v))))),
      h('hr'),
      h('button', { class: 'ed-btn danger', onclick: () => deleteElement(e) }, UR.t('delete'))
    );
  }

  /** One gesture slot: an action picker plus the parameter form generated from the action's field specs. */
  function bindSlot(e, slot) {
    const first = e.bindings[slot.keys[0]];
    const pickable = catalog.filter((a) => !!a.hold === slot.hold);
    const options = [h('option', { value: '' }, UR.t('noAction'))];
    CAT_ORDER.concat([...new Set(pickable.map((a) => a.category))].filter((c) => !CAT_ORDER.includes(c))).forEach((cat) => {
      const items = pickable.filter((a) => a.category === cat);
      if (items.length) options.push(h('optgroup', { label: UR.t('cat.' + cat) }, items.map((a) => h('option', { value: a.id, selected: !!first && first.type === a.id }, actLabel(a.id)))));
    });
    if (first && !info(first.type)) options.push(h('option', { value: first.type, selected: true }, UR.t('unknownAction', { id: first.type })));
    const box = h('div', { class: 'bind' }, h('b', {}, slot.label));
    box.append(h('select', { onchange: (ev) => {
      slot.keys.forEach((k) => delete e.bindings[k]);
      if (ev.target.value) {
        slot.keys.forEach((k) => { e.bindings[k] = { type: ev.target.value, params: defaultParams(ev.target.value) }; });
        const a = info(ev.target.value);
        if (!e.appearance.icon && a && a.icon) e.appearance.icon = a.icon;
      }
      commit(); renderGrid(); renderInspector();
    } }, options));
    const a = first && info(first.type);
    if (!a) return box;
    const setParam = (key, val) => {
      slot.keys.forEach((k) => {
        if (!e.bindings[k]) e.bindings[k] = { type: first.type, params: {} };
        e.bindings[k].params = Object.assign({}, e.bindings[k].params);
        if (val === undefined || val === '') delete e.bindings[k].params[key];
        else e.bindings[k].params[key] = val;
      });
      commit();
      renderGrid();
    };
    const hint = UR.t('hint.' + a.id);
    if (hint !== 'hint.' + a.id) box.append(h('p', { class: 'hint-t' }, hint));
    if (UR.obs && UR.obs.isObs(a.id)) {
      // OBS parameters depend on each other (source on scene), so obs.js renders them with live pickers.
      const inst = Object.assign({}, first, { params: Object.assign({}, first.params) });
      box.append(...UR.obs.paramFields(inst, () => {
        slot.keys.forEach((k) => { if (e.bindings[k]) e.bindings[k].params = Object.assign({}, inst.params); });
        commit();
        renderGrid();
      }));
    }
    a.fields.forEach((spec) => box.append(paramField(spec, first.params || {}, setParam)));
    box.append(testRow(() => e.bindings[slot.keys[0]]));
    return box;
  }

  function paramField(spec, params, set) {
    const cur = params[spec.key];
    const label = h('label', {}, UR.t('fld.' + spec.key) + (spec.required ? ' *' : ''));
    let input;
    if (spec.kind === 'bool') {
      input = h('input', { type: 'checkbox', checked: cur === undefined ? !!spec.default : !!cur, onchange: (ev) => set(spec.key, ev.target.checked) });
      return h('div', { class: 'f chk' }, h('label', {}, input, UR.t('fld.' + spec.key)));
    }
    if (spec.kind === 'select') {
      const val = cur === undefined ? spec.default : cur;
      input = h('select', { onchange: (ev) => set(spec.key, ev.target.value) },
        (spec.options || []).map((o) => h('option', { value: o, selected: o === val }, UR.t('opt.' + o) === 'opt.' + o ? o : UR.t('opt.' + o))));
      if (cur === undefined && val !== undefined) set(spec.key, val);
    } else if (spec.kind === 'number') {
      input = h('input', { type: 'number', value: cur ?? '', min: spec.min, max: spec.max, placeholder: spec.default ?? '', onchange: (ev) => {
        if (ev.target.value === '') return set(spec.key, undefined);
        let n = parseInt(ev.target.value, 10);
        if (Number.isNaN(n)) return;
        if (spec.min != null) n = Math.max(spec.min, n);
        if (spec.max != null) n = Math.min(spec.max, n);
        ev.target.value = n;
        set(spec.key, n);
      } });
    } else if (spec.kind === 'multiline') {
      input = h('textarea', { spellcheck: false, placeholder: spec.placeholder || '', oninput: (ev) => set(spec.key, ev.target.value) });
      input.value = cur || '';
    } else {
      input = h('input', { type: 'text', value: cur || '', placeholder: spec.placeholder || '', spellcheck: false, oninput: (ev) => set(spec.key, ev.target.value) });
      if (spec.kind === 'dynamic' && spec.source) {
        const lid = 'dl-' + rid();
        const list = h('datalist', { id: lid });
        input.setAttribute('list', lid);
        loadSource(spec.source).then((items) => list.replaceChildren(...items.map((c) => h('option', { value: c.value }, c.label))));
        return h('div', { class: 'f' }, label, input, list, browseBtn(spec, input, set));
      }
    }
    return h('div', { class: 'f' }, label, input, browseBtn(spec, input, set));
  }

  function browseBtn(spec, input, set) {
    if (!spec.browse) return null;
    return h('button', { class: 'ed-btn small', onclick: async () => {
      try {
        const p = await B.pickPath(spec.browse);
        if (p) { input.value = p; set(spec.key, p); }
      } catch (_) { /* dialog cancelled or unavailable */ }
    } }, UR.t('browse'));
  }

  async function loadSource(source) {
    if (!sourceCache[source]) sourceCache[source] = B.sourceList(source).catch(() => []);
    return sourceCache[source];
  }

  function testRow(getInst) {
    const out = h('span', { class: 'test-out' });
    const btn = h('button', { class: 'ed-btn small', onclick: async () => {
      const inst = getInst();
      if (!inst) return;
      btn.disabled = true;
      out.className = 'test-out';
      out.textContent = UR.t('testing');
      try {
        await B.testAction(inst.type, inst.params || {});
        out.className = 'test-out ok';
        out.textContent = UR.t('testOk');
      } catch (err) {
        const [code, detail] = String((err && err.message) || err).split('|');
        const msg = code.startsWith('obs') && UR.obs ? UR.obs.errText(code + ':') : UR.t('err.' + code);
        out.className = 'test-out bad';
        out.textContent = msg === 'err.' + code ? String(err && err.message || err) : detail ? `${msg}: ${detail}` : msg;
      }
      btn.disabled = false;
    } }, UR.t('test'));
    return h('div', { class: 'test-row' }, btn, out);
  }

  function deletePage() {
    const f = folder();
    const pg = page();
    if (f.pages.length < 2) return;
    pg.elements.forEach((e) => e.kind === 'folder' && e.target && removeFolderTree(e.target));
    f.pages = f.pages.filter((p) => p.id !== pg.id);
    sel.page = sel.el = null;
    normalizeSel();
    commit();
    renderAll();
  }

  function deleteCurrentFolder() {
    const f = folder();
    const parent = parentFolder(f.id);
    if (!parent) return;
    const link = [];
    parent.pages.forEach((pg) => pg.elements.forEach((e) => e.kind === 'folder' && e.target === f.id && link.push([pg, e])));
    link.forEach(([pg, e]) => { pg.elements = pg.elements.filter((x) => x.id !== e.id); });
    removeFolderTree(f.id);
    sel.folder = parent.id;
    sel.page = sel.el = null;
    normalizeSel();
    commit();
    renderAll();
  }

  function pageForm() {
    const p = profile(), f = folder(), pg = page();
    const minCols = Math.max(1, ...pg.elements.map((e) => e.col + e.colSpan));
    const minRows = Math.max(1, ...pg.elements.map((e) => e.row + e.rowSpan));
    const nameIn = (val, onInput) => h('input', { type: 'text', value: val, maxlength: 32, oninput: (ev) => { onInput(ev.target.value); commit(); } });
    const num = (val, min, onChange) => h('input', { type: 'number', value: val, min, max: 8, onchange: (ev) => { onChange(Math.max(min, Math.min(8, parseInt(ev.target.value, 10) || min))); commit(); renderGrid(); renderInspector(); } });
    return h('div', {},
      field(UR.t('profileName'), nameIn(p.name, (v) => { p.name = v || p.name; })),
      field(UR.t('folderName'), nameIn(f.name, (v) => { f.name = v || f.name; })),
      field(UR.t('grid'), h('div', { class: 'row2' },
        h('label', {}, UR.t('cols'), num(pg.cols, minCols, (v) => { pg.cols = v; })),
        h('label', {}, UR.t('rows'), num(pg.rows, minRows, (v) => { pg.rows = v; })))),
      f.pages.length > 1 ? h('button', { class: 'ed-btn danger', onclick: deletePage }, UR.t('deletePage')) : null,
      parentFolder(f.id) ? h('button', { class: 'ed-btn danger', onclick: deleteCurrentFolder }, UR.t('deleteFolder')) : null);
  }

  /* ---------- public ---------- */
  function setDevs(devs) {
    devCount = (devs || []).filter((d) => d.connected).length;
    if (!ui.dev) return;
    ui.dev.classList.toggle('on', devCount > 0);
    ui.devTxt.textContent = devCount ? UR.t('devs', { n: devCount }) : UR.t('devs0');
  }

  function init(node) {
    root = node;
    ui.status = h('span', { class: 'ed-status' }, UR.t('saved'));
    ui.sel = h('div', { style: 'display:flex;gap:14px;align-items:center;min-width:0' });
    ui.devTxt = h('span', {}, UR.t('devs0'));
    ui.dev = h('button', { class: 'ed-btn ed-dev', onclick: () => UR.scene.openDevices() }, h('i'), ui.devTxt);
    ui.search = h('input', { type: 'search', class: 'pal-search', placeholder: UR.t('search'), 'aria-label': UR.t('search'), autocomplete: 'off', oninput: (ev) => { query = ev.target.value; renderPalette(); } });
    ui.palList = h('div', { class: 'pal-list' });
    ui.obsDot = h('i', { class: 'obs-dot' });
    ui.obsTxt = h('span', {}, UR.t('obsOff'));
    ui.obsBtn = h('button', { class: 'ed-btn obs-conn', onclick: () => UR.obs && UR.obs.openSettings(refreshObs) }, ui.obsDot, ui.obsTxt);
    ui.pal = h('aside', { class: 'ed-pal' },
      h('div', { class: 'pal-top' },
        (ui.palTitle = h('h5', {}, UR.t('actions'))),
        h('label', { class: 'pal-find' },
          h('span', { class: 'pal-mag', html: '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="m16 16 4.5 4.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>' }),
          ui.search)),
      ui.palList,
      h('div', { class: 'pal-foot' }, ui.obsBtn));
    ui.tabs = h('div', { class: 'ed-tabs' });
    ui.grid = h('div', { class: 'ed-grid' });
    ui.gridwrap = h('div', { class: 'ed-gridwrap' }, ui.grid);
    ui.phone = h('div', { class: 'iphone' },
      h('i', { class: 'pb pw' }), h('i', { class: 'pb pa' }), h('i', { class: 'pb pv1' }), h('i', { class: 'pb pv2' }),
      h('div', { class: 'ip-bezel' }, h('div', { class: 'ip-screen' }, h('i', { class: 'ip-island' }), ui.gridwrap, h('i', { class: 'ip-home' }))));
    ui.stage = h('div', { class: 'ed-stage' }, ui.phone);
    ui.insp = h('aside', { class: 'ed-insp' });
    ui.main = h('main', { class: 'ed-main' }, ui.tabs, ui.stage);
    ui.backBtn = h('button', { class: 'ed-btn', onclick: async () => { await flush(); UR.scene.toHero(); } }, UR.t('back'));
    ui.lang = h('button', { class: 'ed-btn', title: UR.t('langTitle'), onclick: () => UR.toggleLang() }, UR.t('langBtn'));
    ui.about = h('button', { class: 'ed-btn', onclick: () => UR.about.open() }, UR.t('aboutBtn'));
    ui.top = h('div', { class: 'ed-top' },
      ui.backBtn,
      h('img', { class: 'ed-logo', src: 'logo.svg', alt: 'UR-DESK', width: 34, height: 34 }), ui.sel, h('span', { class: 'ed-flex' }), ui.status, ui.about, ui.lang, ui.dev);
    UR.onLang(() => {
      ui.about.textContent = UR.t('aboutBtn');
      ui.backBtn.textContent = UR.t('back');
      ui.lang.textContent = UR.t('langBtn');
      ui.lang.title = UR.t('langTitle');
      ui.palTitle.textContent = UR.t('actions');
      setObs(obsOnline);
      ui.search.placeholder = UR.t('search');
      ui.search.setAttribute('aria-label', UR.t('search'));
      setStatus(statusKey);
      setDevs(UR.scene.state.devices);
      if (cfg && !loadError) renderAll();
      else if (loadError) ui.insp.replaceChildren(h('div', { class: 'ed-empty' }, UR.t('loadFailed')));
    });
    root.append(ui.top, h('div', { class: 'ed-body' }, ui.pal, ui.main, ui.insp));
    // Pointer-follow sheen and edge light for the glass buttons.
    root.addEventListener('pointermove', (e) => {
      const el = e.target.closest && e.target.closest('.tile,.ed-btn,.chip');
      if (!el) return;
      const r = el.getBoundingClientRect();
      const x = e.clientX - r.left, y = e.clientY - r.top;
      el.style.setProperty('--gx', x + 'px');
      el.style.setProperty('--gy', y + 'px');
      el.style.setProperty('--ga', (Math.atan2(y - r.height / 2, x - r.width / 2) * 180 / Math.PI + 90) + 'deg');
    });
    addEventListener('resize', () => cfg && root.classList.contains('open') && fitGrid());
    addEventListener('keydown', (e) => {
      if (!root.classList.contains('open') || (e.key !== 'Delete' && e.key !== 'Backspace')) return;
      if (blocking() || !element()) return;
      deleteElement(element());
    });
    setDevs(UR.scene && UR.scene.state ? UR.scene.state.devices : []);
  }

  async function open() {
    root.classList.add('open');
    root.setAttribute('aria-hidden', 'false');
    try {
      const [c, cat] = await Promise.all([B.getConfig(), B.actionCatalog()]);
      cfg = c;
      catalog = cat || [];
      loadError = false;
      normalizeSel();
      renderAll();
      setStatus('saved');
      refreshObs();
    } catch (e) {
      loadError = true;
      ui.palList.replaceChildren();
      ui.tabs.replaceChildren();
      ui.grid.replaceChildren();
      ui.insp.replaceChildren(h('div', { class: 'ed-empty' }, UR.t('loadFailed')));
    }
    setDevs(UR.scene.state.devices);
  }

  function close() {
    flush();
    root.classList.remove('open');
    root.setAttribute('aria-hidden', 'true');
  }

  const blocking = () => !!(document.activeElement && /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName));

  UR.editor = { init, open, close, blocking, onDevices: setDevs };
})();
