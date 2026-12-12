/*
 * OBS Studio support for the editor: action catalog (icons, parameter fields), the live pickers that
 * read scenes/sources/filters from OBS through the bridge, and the connection sheet.
 * The action ids and parameter names mirror crates/deck-obs/src/actions.rs.
 */
(function () {
  'use strict';
  const UR = (window.UR = window.UR || {});
  const B = UR.bridge;

  UR.addStrings(
    {
      grpMedia: 'Media', 'cat.obs': 'OBS Studio', grpObs: 'OBS Studio', obsConnection: 'OBS connection…', obsOn: 'OBS connected', obsOff: 'OBS not connected',
      fScene: 'Scene', fSceneOpt: 'Scene (empty = the live scene)', fSource: 'Source', fInput: 'Audio source', fFilter: 'Filter', fHotkey: 'OBS hotkey',
      pickHint: 'Pick from OBS or type the name.', obsOffline: 'OBS is not reachable — type the name or check the OBS connection.',
      obsTitle: 'Connect OBS Studio', host: 'Host', port: 'Port', password: 'Password', passwordSaved: 'Saved — leave empty to keep it',
      obsText: 'In OBS open Tools → WebSocket Server Settings, enable the server and copy port and password. OBS 28 or newer is required.',
      save: 'Save', test: 'Test connection', close: 'Close', clearPw: 'Remove password', obsSaved: 'Saved.', testing: 'Connecting…',
      obsConnected: 'Connected to OBS {v}', obsScene: 'live scene: {s}',
      'obs.err.obsUnreachable': 'OBS is not reachable. Is it running and is the WebSocket server enabled?',
      'obs.err.obsAuth': 'The password is wrong or missing.', 'obs.err.obsNotFound': 'Not found in OBS.',
      'obs.err.obsFailed': 'OBS refused the request.', 'obs.err.other': 'Failed',
      'act.obs.scene.switch': 'Switch scene', 'act.obs.scene.next': 'Next scene', 'act.obs.scene.previous': 'Previous scene',
      'act.obs.source.toggle': 'Show / hide source', 'act.obs.source.show': 'Show source', 'act.obs.source.hide': 'Hide source',
      'act.obs.mute.toggle': 'Mute / unmute', 'act.obs.mute.on': 'Mute', 'act.obs.mute.off': 'Unmute',
      'act.obs.filter.toggle': 'Filter on / off', 'act.obs.filter.on': 'Filter on', 'act.obs.filter.off': 'Filter off',
      'act.obs.stream.toggle': 'Stream start / stop', 'act.obs.stream.start': 'Start stream', 'act.obs.stream.stop': 'Stop stream',
      'act.obs.record.toggle': 'Record start / stop', 'act.obs.record.start': 'Start recording', 'act.obs.record.stop': 'Stop recording',
      'act.obs.record.pause': 'Pause recording', 'act.obs.virtualcam.toggle': 'Virtual camera on / off',
      'act.obs.virtualcam.start': 'Start virtual camera', 'act.obs.virtualcam.stop': 'Stop virtual camera',
      'act.obs.replay.toggle': 'Replay buffer on / off', 'act.obs.replay.save': 'Save replay',
      'act.obs.studio.toggle': 'Studio mode on / off', 'act.obs.studio.transition': 'Studio transition', 'act.obs.hotkey': 'OBS hotkey',
    },
    {
      grpMedia: 'Medien', 'cat.obs': 'OBS Studio', grpObs: 'OBS Studio', obsConnection: 'OBS-Verbindung…', obsOn: 'OBS verbunden', obsOff: 'OBS nicht verbunden',
      fScene: 'Szene', fSceneOpt: 'Szene (leer = aktuelle Szene)', fSource: 'Quelle', fInput: 'Audioquelle', fFilter: 'Filter', fHotkey: 'OBS-Hotkey',
      pickHint: 'Aus OBS wählen oder Namen eintippen.', obsOffline: 'OBS ist nicht erreichbar — Namen eintippen oder die OBS-Verbindung prüfen.',
      obsTitle: 'OBS Studio verbinden', host: 'Host', port: 'Port', password: 'Passwort', passwordSaved: 'Gespeichert — leer lassen zum Behalten',
      obsText: 'In OBS unter Werkzeuge → WebSocket-Servereinstellungen den Server aktivieren und Port sowie Passwort übernehmen. Ab OBS 28.',
      save: 'Speichern', test: 'Verbindung testen', close: 'Schließen', clearPw: 'Passwort entfernen', obsSaved: 'Gespeichert.', testing: 'Verbinde…',
      obsConnected: 'Mit OBS {v} verbunden', obsScene: 'aktuelle Szene: {s}',
      'obs.err.obsUnreachable': 'OBS ist nicht erreichbar. Läuft es und ist der WebSocket-Server aktiviert?',
      'obs.err.obsAuth': 'Das Passwort ist falsch oder fehlt.', 'obs.err.obsNotFound': 'In OBS nicht gefunden.',
      'obs.err.obsFailed': 'OBS hat die Anfrage abgelehnt.', 'obs.err.other': 'Fehlgeschlagen',
      'act.obs.scene.switch': 'Szene wechseln', 'act.obs.scene.next': 'Nächste Szene', 'act.obs.scene.previous': 'Vorherige Szene',
      'act.obs.source.toggle': 'Quelle ein-/ausblenden', 'act.obs.source.show': 'Quelle einblenden', 'act.obs.source.hide': 'Quelle ausblenden',
      'act.obs.mute.toggle': 'Stumm umschalten', 'act.obs.mute.on': 'Stummschalten', 'act.obs.mute.off': 'Stumm aufheben',
      'act.obs.filter.toggle': 'Filter an/aus', 'act.obs.filter.on': 'Filter an', 'act.obs.filter.off': 'Filter aus',
      'act.obs.stream.toggle': 'Stream start/stopp', 'act.obs.stream.start': 'Stream starten', 'act.obs.stream.stop': 'Stream beenden',
      'act.obs.record.toggle': 'Aufnahme start/stopp', 'act.obs.record.start': 'Aufnahme starten', 'act.obs.record.stop': 'Aufnahme stoppen',
      'act.obs.record.pause': 'Aufnahme pausieren', 'act.obs.virtualcam.toggle': 'Virtuelle Kamera an/aus',
      'act.obs.virtualcam.start': 'Virtuelle Kamera starten', 'act.obs.virtualcam.stop': 'Virtuelle Kamera stoppen',
      'act.obs.replay.toggle': 'Replay-Puffer an/aus', 'act.obs.replay.save': 'Replay speichern',
      'act.obs.studio.toggle': 'Studio-Modus an/aus', 'act.obs.studio.transition': 'Studio-Übergang', 'act.obs.hotkey': 'OBS-Hotkey',
    }
  );

  /* [icon, ...[paramKey, pickerType]] — picker types select the label and the source of suggestions. */
  const SCENE = ['scene', 'scene'], SCENE_OPT = ['scene', 'sceneOpt'], SOURCE = ['source', 'source'];
  const INPUT = ['input', 'input'], FSOURCE = ['source', 'anySource'], FILTER = ['filter', 'filter'];
  const CATALOG = {
    'obs.scene.switch': ['scene', SCENE], 'obs.scene.next': ['next'], 'obs.scene.previous': ['previous'],
    'obs.source.toggle': ['eye', SCENE_OPT, SOURCE], 'obs.source.show': ['eye', SCENE_OPT, SOURCE], 'obs.source.hide': ['eye-off', SCENE_OPT, SOURCE],
    'obs.mute.toggle': ['mic', INPUT], 'obs.mute.on': ['mic-off', INPUT], 'obs.mute.off': ['mic', INPUT],
    'obs.filter.toggle': ['star', FSOURCE, FILTER], 'obs.filter.on': ['star', FSOURCE, FILTER], 'obs.filter.off': ['star', FSOURCE, FILTER],
    'obs.stream.toggle': ['broadcast'], 'obs.stream.start': ['broadcast'], 'obs.stream.stop': ['stop'],
    'obs.record.toggle': ['record'], 'obs.record.start': ['record'], 'obs.record.stop': ['stop'], 'obs.record.pause': ['pause'],
    'obs.virtualcam.toggle': ['camera'], 'obs.virtualcam.start': ['camera'], 'obs.virtualcam.stop': ['stop'],
    'obs.replay.toggle': ['replay'], 'obs.replay.save': ['replay'],
    'obs.studio.toggle': ['scene'], 'obs.studio.transition': ['next'], 'obs.hotkey': ['star', ['hotkey', 'hotkey']],
  };
  const LABEL = { scene: 'fScene', sceneOpt: 'fSceneOpt', source: 'fSource', anySource: 'fSource', input: 'fInput', filter: 'fFilter', hotkey: 'fHotkey' };

  const SUGGEST = {
    scene: async () => (await B.obsScenes()).scenes,
    sceneOpt: async () => (await B.obsScenes()).scenes,
    source: async (p) => (await B.obsSceneItems(p.scene)).map((i) => i.name),
    anySource: async () => {
      const [inputs, items] = await Promise.all([B.obsInputs(), B.obsSceneItems('').catch(() => [])]);
      return [...new Set([...inputs, ...items.map((i) => i.name)])];
    },
    input: () => B.obsInputs(),
    filter: async (p) => (p.source ? (await B.obsFilters(p.source)).map((f) => f.name) : []),
    hotkey: () => B.obsHotkeys(),
  };

  const isObs = (id) => typeof id === 'string' && id.startsWith('obs.');
  const spec = (id) => CATALOG[id] || null;
  const icon = (id) => (CATALOG[id] ? CATALOG[id][0] : null);
  const group = (id) => (isObs(id) ? 'obs' : 'media');

  /* Parse "obsAuth: details" rejections from the backend into a translated message. */
  function errText(e) {
    const m = /^(obs[A-Za-z]+):/.exec(String(e && e.message ? e.message : e));
    const key = m ? 'obs.err.' + m[1] : 'obs.err.other';
    const s = UR.t(key);
    return s === key ? UR.t('obs.err.other') : s;
  }

  let uid = 0;
  /* Parameter fields for one bound action: text inputs with suggestions read live from OBS. */
  function paramFields(inst, onChange) {
    const h = UR.h;
    const fields = (spec(inst.type) || []).slice(1);
    if (!fields.length) return [];
    if (!inst.params || typeof inst.params !== 'object' || Array.isArray(inst.params)) inst.params = {};
    const hint = h('div', { class: 'obs-hint' }, UR.t('pickHint'));
    const nodes = fields.map(([key, type]) => {
      const list = h('datalist', { id: 'obs-dl-' + ++uid });
      const input = h('input', {
        type: 'text', list: list.id, spellcheck: 'false', autocomplete: 'off', maxlength: 256, value: inst.params[key] || '',
        oninput: (ev) => {
          const v = ev.target.value;
          if (v) inst.params[key] = v;
          else delete inst.params[key];
          onChange();
        },
        onfocus: async () => {
          try {
            const names = await SUGGEST[type](inst.params);
            list.replaceChildren(...names.map((n) => h('option', { value: n })));
            hint.textContent = UR.t('pickHint');
            hint.classList.remove('bad');
          } catch (_) {
            hint.textContent = UR.t('obsOffline');
            hint.classList.add('bad');
          }
        },
      });
      return h('label', { class: 'pf' }, UR.t(LABEL[type]), input, list);
    });
    return [...nodes, hint];
  }

  /* ---------- connection sheet ---------- */
  async function openSettings(onDone) {
    const s = await B.obsGetSettings().catch(() => ({ host: '127.0.0.1', port: 4455, hasPassword: false }));
    const e = UR.esc, t = UR.t;
    UR.openSheet(
      'obs',
      `<h3>${e(t('obsTitle'))}</h3><p>${e(t('obsText'))}</p>
       <div class="fld-row"><label class="fld">${e(t('host'))}<input id="obsHost" type="text" spellcheck="false" value="${e(s.host)}"></label>
       <label class="fld">${e(t('port'))}<input id="obsPort" type="number" min="1" max="65535" value="${e(s.port)}"></label></div>
       <label class="fld">${e(t('password'))}<input id="obsPw" type="password" autocomplete="off" placeholder="${e(s.hasPassword ? t('passwordSaved') : '')}"></label>
       <div class="obs-msg" id="obsMsg"></div>
       <div class="btns">${s.hasPassword ? `<button class="btn danger" data-a="clearpw">${e(t('clearPw'))}</button>` : ''}
       <button class="btn" data-a="test">${e(t('test'))}</button><button class="btn" data-a="close">${e(t('close'))}</button>
       <button class="btn pri" data-a="save">${e(t('save'))}</button></div>`
    );
    const sheet = document.getElementById('sheet');
    const q = (sel) => sheet.querySelector(sel);
    const msg = (text, cls) => { const m = q('#obsMsg'); m.textContent = text; m.className = 'obs-msg ' + (cls || ''); };
    const save = (password) => B.obsSaveSettings(q('#obsHost').value.trim(), parseInt(q('#obsPort').value, 10) || 4455, password);
    const typed = () => (q('#obsPw').value ? q('#obsPw').value : null);

    q('[data-a=close]').onclick = () => { UR.closeSheet(); if (onDone) onDone(); };
    q('[data-a=save]').onclick = async () => {
      try { await save(typed()); UR.closeSheet(); if (onDone) onDone(); } catch (err) { msg(String(err), 'bad'); }
    };
    q('[data-a=test]').onclick = async () => {
      msg(t('testing'));
      try {
        await save(typed());
        const info = await B.obsInfo();
        msg(t('obsConnected', { v: info.obsVersion }) + (info.currentScene ? ' · ' + t('obsScene', { s: info.currentScene }) : ''), 'ok');
      } catch (err) {
        msg(errText(err), 'bad');
      }
    };
    const clear = q('[data-a=clearpw]');
    if (clear) clear.onclick = async () => {
      try { await save(''); q('#obsPw').placeholder = ''; clear.remove(); msg(t('obsSaved'), 'ok'); } catch (err) { msg(String(err), 'bad'); }
    };
  }

  async function ping() {
    try { await B.obsInfo(); return true; } catch (_) { return false; }
  }

  UR.obs = { isObs, spec, icon, group, paramFields, openSettings, ping, errText };
})();
