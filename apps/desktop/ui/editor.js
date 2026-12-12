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
    scene: `<rect ${S} x="3" y="5" width="18" height="14" rx="2.5"/><path ${S} d="M3 10h18M8 5v5M13 5v5"/>`,
    eye: `<path ${S} d="M2 12s3.6-6.5 10-6.5S22 12 22 12s-3.6 6.5-10 6.5S2 12 2 12Z"/><circle ${F} cx="12" cy="12" r="2.8"/>`,
    'eye-off': `<path ${S} d="M2 12s3.6-6.5 10-6.5c2 0 3.7.6 5.1 1.4M22 12s-3.6 6.5-10 6.5c-2 0-3.7-.6-5.1-1.4M4 4l16 16"/>`,
    mic: `<rect ${F} x="9" y="3" width="6" height="11" rx="3"/><path ${S} d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"/>`,
    'mic-off': `<rect ${F} x="9" y="3" width="6" height="11" rx="3"/><path ${S} d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M3.5 3.5l17 17"/>`,
    record: `<circle ${F} cx="12" cy="12" r="7.5"/>`,
    stop: `<rect ${F} x="6" y="6" width="12" height="12" rx="2"/>`,
    broadcast: `<circle ${F} cx="12" cy="12" r="2.4"/><path ${S} d="M8 8a5.7 5.7 0 0 0 0 8M16 8a5.7 5.7 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14"/>`,
    camera: `<rect ${S} x="3" y="6.5" width="12.5" height="11" rx="2.5"/><path ${F} d="M17.5 10.5l3.7-2.2a.6.6 0 0 1 .9.5v6.4a.6.6 0 0 1-.9.5l-3.7-2.2Z"/>`,
    replay: `<path ${S} d="M4 12a8 8 0 1 0 2.6-5.9M4 4v4.5h4.5"/><path ${F} d="M10.5 9v6l4.5-3Z"/>`,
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
  const obsOf = (id) => (UR.obs && UR.obs.isObs(id) ? UR.obs : null);
  const actIcon = (id) => (obsOf(id) && UR.obs.icon(id)) || (id.includes('next') ? 'next' : id.includes('previous') ? 'previous' : id.includes('mute') ? 'mute' : 'play-pause');
  /* Actions grouped for display: media keys first, then OBS in catalog order. */
  const grouped = () => [
    ['grpMedia', actions.filter((id) => !obsOf(id))],
    ['grpObs', actions.filter((id) => obsOf(id))],
  ].filter(([, ids]) => ids.length);

  let root, cfg = null, actions = [], loadError = false;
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
  function newElement(col, row, actionId) {
    const obsIcon = actionId && obsOf(actionId) ? UR.obs.icon(actionId) : null;
    return {
      id: 'el-' + rid(), col, row, colSpan: 1, rowSpan: 1, kind: 'button',
      appearance: { title: actionId ? actLabel(actionId) : UR.t('newButton'), color: COLORS[0], ...(obsIcon ? { icon: obsIcon } : {}) },
      bindings: actionId ? { onTap: { type: actionId, params: {} } } : {},
    };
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
    ui.sel.replaceChildren(
      ...[
        group(UR.t('profile'), cfg.profiles, sel.profile, (v) => { sel.profile = v; sel.folder = sel.page = sel.el = null; normalizeSel(); renderAll(); }),
        group(UR.t('folder'), profile().folders, sel.folder, (v) => { sel.folder = v; sel.page = sel.el = null; normalizeSel(); renderAll(); }),
      ].filter(Boolean)
    );
  }

  function renderPalette() {
    ui.pal.replaceChildren(
      h('h5', {}, UR.t('actions')),
      h('p', { class: 'hint-t' }, UR.t('palHint')),
      ...(actions.length
        ? grouped().flatMap(([label, ids]) => [
            h('h5', { class: 'grp' }, UR.t(label)),
            ...(label === 'grpObs' ? [obsBar()] : []),
            ...ids.map((id) =>
              h('button', {
                class: 'chip', draggable: true, title: id,
                ondragstart: (e) => { e.dataTransfer.setData('application/x-action', id); e.dataTransfer.effectAllowed = 'copy'; },
                onclick: () => assignOrCreate(id),
              }, h('span', { html: svg(actIcon(id)) }),
                h('span', {}, actLabel(id), h('small', {}, id)))
            ),
          ])
        : [h('p', { class: 'hint-t' }, UR.t('noActions'))])
    );
  }

  /* Connection status + settings button shown above the OBS actions. */
  function obsBar() {
    const dot = h('i', { class: 'obs-dot' });
    const txt = h('span', {}, '…');
    const btn = h('button', { class: 'ed-btn obs-conn', onclick: () => UR.obs.openSettings(refresh) }, dot, txt);
    const refresh = async () => {
      const ok = await UR.obs.ping();
      dot.classList.toggle('on', ok);
      txt.textContent = UR.t(ok ? 'obsOn' : 'obsOff') + ' · ' + UR.t('obsConnection');
    };
    refresh();
    return btn;
  }

  function assignOrCreate(id) {
    const e = element();
    if (e) {
      e.bindings.onTap = { type: id, params: {} };
      if (obsOf(id) && !e.appearance.icon) e.appearance.icon = UR.obs.icon(id);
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
      ...f.pages.map((p, i) => h('button', { class: 'ed-tab' + (p.id === sel.page ? ' on' : ''), onclick: () => { sel.page = p.id; sel.el = null; renderAll(); } }, UR.t('pageN', { n: i + 1 })))
    );
    ui.tabs.hidden = f.pages.length < 2;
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
          ondragover: (e) => { e.preventDefault(); cell.classList.add('over'); },
          ondragleave: () => cell.classList.remove('over'),
          ondrop: (e) => { e.preventDefault(); cell.classList.remove('over'); dropOnCell(e, c, r); },
        }, '+');
        cell.style.gridColumn = c + 1;
        cell.style.gridRow = r + 1;
        ui.grid.append(cell);
      }
    pg.elements.forEach((e) => {
      const tile = h('div', {
        class: 'tile' + (e.id === sel.el ? ' sel' : '') + (e.bindings.onTap || e.bindings.onLongPress || e.bindings.onPress || e.bindings.onRelease ? '' : ' noact'),
        draggable: true, tabindex: 0, 'data-id': e.id,
        title: e.bindings.onTap ? actLabel(e.bindings.onTap.type) : UR.t('noActionWarn'),
        onclick: () => { sel.el = e.id; renderGrid(); renderInspector(); },
        ondragstart: (ev) => { ev.dataTransfer.setData('application/x-el', e.id); ev.dataTransfer.effectAllowed = 'move'; },
        ondragover: (ev) => { if (ev.dataTransfer.types.includes('application/x-action')) { ev.preventDefault(); tile.classList.add('over'); } },
        ondragleave: () => tile.classList.remove('over'),
        ondrop: (ev) => {
          const a = ev.dataTransfer.getData('application/x-action');
          if (!a) return;
          ev.preventDefault();
          e.bindings.onTap = { type: a, params: {} };
          sel.el = e.id;
          commit();
          renderGrid();
          renderInspector();
        },
      });
      tile.style.gridColumn = `${e.col + 1} / span ${e.colSpan}`;
      tile.style.gridRow = `${e.row + 1} / span ${e.rowSpan}`;
      tile.style.setProperty('--tc', e.appearance.color || '#1a7a55');
      tile.innerHTML = (e.appearance.icon ? svg(e.appearance.icon) : '') + `<span>${UR.esc(e.appearance.title || '')}</span>`;
      ui.grid.append(tile);
    });
    fitGrid();
  }

  function dropOnCell(ev, c, r) {
    const pg = page();
    const action = ev.dataTransfer.getData('application/x-action');
    const elId = ev.dataTransfer.getData('application/x-el');
    if (action) return addElementAt(c, r, action);
    const e = pg.elements.find((x) => x.id === elId);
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

    const known = new Set(actions);
    const binds = GESTURES.map(([key]) => {
      const inst = e.bindings[key];
      const options = [h('option', { value: '' }, UR.t('noAction'))];
      grouped().forEach(([label, ids]) =>
        options.push(h('optgroup', { label: UR.t(label) }, ids.map((id) => h('option', { value: id, selected: inst && inst.type === id }, actLabel(id))))));
      if (inst && !known.has(inst.type)) options.push(h('option', { value: inst.type, selected: true }, UR.t('unknownAction', { id: inst.type })));
      const box = h('div', { class: 'bind' }, h('b', {}, UR.t(key)));
      const selEl = h('select', { onchange: (ev) => {
        if (ev.target.value) e.bindings[key] = { type: ev.target.value, params: (inst && inst.params) || {} };
        else delete e.bindings[key];
        commit(); renderGrid(); renderInspector();
      } }, options);
      box.append(selEl);
      if (inst && obsOf(inst.type)) {
        box.append(...UR.obs.paramFields(inst, commit));
      } else if (inst) {
        const err = h('div', { class: 'err', hidden: true }, UR.t('badJson'));
        const ta = h('textarea', { spellcheck: false, 'aria-label': UR.t('params'), oninput: (ev) => {
          try {
            const v = JSON.parse(ev.target.value || '{}');
            e.bindings[key].params = v;
            ta.classList.remove('bad');
            err.hidden = true;
            commit();
          } catch (_) {
            ta.classList.add('bad');
            err.hidden = false;
          }
        } });
        ta.value = JSON.stringify(inst.params == null ? {} : inst.params, null, 2);
        box.append(ta, err);
      }
      return box;
    });

    const pg = page();
    const num = (val, min, max, onChange) => h('input', { type: 'number', value: val, min, max, onchange: (ev) => onChange(Math.max(min, Math.min(max, parseInt(ev.target.value, 10) || min))) });
    const resize = (cs, rs) => {
      if (!fits(pg, e.col, e.row, cs, rs, e.id)) { flashStatus('gridTooSmall'); return renderInspector(); }
      e.colSpan = cs; e.rowSpan = rs; commit(); renderGrid(); renderInspector();
    };
    return h('div', {},
      field(UR.t('title'), titleIn),
      field(UR.t('icon'), iconBtns),
      field(UR.t('color'), swatches),
      h('div', { class: 'f' }, h('label', {}, UR.t('actions')), binds),
      field(UR.t('size'), h('div', { class: 'row2' },
        h('label', {}, UR.t('colSpan'), num(e.colSpan, 1, pg.cols - e.col, (v) => resize(v, e.rowSpan))),
        h('label', {}, UR.t('rowSpan'), num(e.rowSpan, 1, pg.rows - e.row, (v) => resize(e.colSpan, v))))),
      h('hr'),
      h('button', { class: 'ed-btn danger', onclick: () => { pg.elements = pg.elements.filter((x) => x.id !== e.id); sel.el = null; commit(); renderAll(); } }, UR.t('delete'))
    );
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
        h('label', {}, UR.t('rows'), num(pg.rows, minRows, (v) => { pg.rows = v; })))));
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
    ui.pal = h('aside', { class: 'ed-pal' });
    ui.tabs = h('div', { class: 'ed-tabs' });
    ui.grid = h('div', { class: 'ed-grid' });
    ui.gridwrap = h('div', { class: 'ed-gridwrap' }, ui.grid);
    ui.phone = h('div', { class: 'iphone' },
      h('i', { class: 'pb pw' }), h('i', { class: 'pb pa' }), h('i', { class: 'pb pv1' }), h('i', { class: 'pb pv2' }),
      h('div', { class: 'ip-bezel' }, h('div', { class: 'ip-screen' }, h('i', { class: 'ip-island' }), ui.gridwrap, h('i', { class: 'ip-home' }))));
    ui.stage = h('div', { class: 'ed-stage' }, ui.phone);
    ui.insp = h('aside', { class: 'ed-insp' });
    ui.main = h('main', { class: 'ed-main' }, ui.tabs, ui.stage);
    ui.top = h('div', { class: 'ed-top' },
      h('button', { class: 'ed-btn', onclick: async () => { await flush(); UR.scene.toHero(); } }, UR.t('back')),
      h('img', { class: 'ed-logo', src: 'logo.svg', alt: 'UR-DESK', width: 34, height: 34 }), ui.sel, h('span', { class: 'ed-flex' }), ui.status, ui.dev);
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
      const pg = page();
      pg.elements = pg.elements.filter((x) => x.id !== sel.el);
      sel.el = null; commit(); renderAll();
    });
    setDevs(UR.scene && UR.scene.state ? UR.scene.state.devices : []);
  }

  async function open() {
    root.classList.add('open');
    root.setAttribute('aria-hidden', 'false');
    try {
      const [c, a] = await Promise.all([B.getConfig(), B.actionIds()]);
      cfg = c;
      actions = a || [];
      loadError = false;
      normalizeSel();
      renderAll();
      setStatus('saved');
    } catch (e) {
      loadError = true;
      ui.pal.replaceChildren();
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
