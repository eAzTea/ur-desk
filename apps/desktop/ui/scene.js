/*
 * Hero scene: wordmark, lanyard card with the pairing QR, the laptop and the camera dive into its screen.
 * The dive (hero -> screen) is only allowed once the backend reports a connected phone.
 */
(function () {
  'use strict';
  const UR = (window.UR = window.UR || {});
  const B = UR.bridge;
  const $ = (s) => document.querySelector(s);
  const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const T = (ms) => (RM ? 0 : ms);
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const EASE = 'cubic-bezier(.2,.8,.2,1)';

  /* ---------- assets (bundled, the app never loads anything from the internet) ---------- */
  const ASSETS = {
    plate: 'assets/plate.png',
    badge: 'assets/badge.png',
  };

  /* ---------- i18n ---------- */
  const DICT = { en: {}, de: {} };
  UR.addStrings = (en, de) => {
    Object.assign(DICT.en, en);
    Object.assign(DICT.de, de);
  };
  const LANG_KEY = 'ur-desk.lang';
  const savedLang = () => {
    try { const v = localStorage.getItem(LANG_KEY); return v === 'de' || v === 'en' ? v : null; } catch (_) { return null; }
  };
  let lang = savedLang() || ((navigator.languages || [navigator.language || 'en']).some((l) => /^de/i.test(l)) ? 'de' : 'en');
  UR.lang = () => lang;
  const langListeners = [];
  UR.onLang = (fn) => langListeners.push(fn);
  UR.setLang = (l) => {
    if ((l !== 'de' && l !== 'en') || l === lang) return;
    lang = l;
    try { localStorage.setItem(LANG_KEY, l); } catch (_) { /* the choice then lasts for this session only */ }
    document.documentElement.lang = l;
    langListeners.forEach((fn) => fn(l));
  };
  UR.toggleLang = () => UR.setLang(lang === 'de' ? 'en' : 'de');
  UR.t = (key, params) => {
    const s = (DICT[lang] && DICT[lang][key]) || DICT.en[key] || key;
    return params ? s.replace(/\{(\w+)\}/g, (m, k) => (k in params ? params[k] : m)) : s;
  };
  UR.esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  UR.addStrings(
    {
      langBtn: 'Language: EN', langTitle: 'Switch to German',
      navHome: 'home', navEditor: 'editor', navDevices: 'devices', navConnect: 'connect a phone',
      cardH: 'SCAN WITH<br>YOUR PHONE', cardOk: 'CONNECTED', ip: 'IP', code: 'CODE',
      expires: 'new code in {s}s',       hintLocked: 'scan the card to connect a phone', signIn: 'Sign in',
      sbWaiting: 'waiting for a phone…', sbReady: '{name} connected', sbOff: 'phone server is off',
      pairTitle: 'A phone wants to connect', pairText: 'Allow “{name}”? Check that the phone shows this number:',
      allow: 'Allow', deny: 'Deny', close: 'Close', devicesTitle: 'Devices', devicesText: 'Scan the code with another phone to add it.',
      noDevices: 'No phone has been paired yet.', remove: 'Remove', online: 'connected', offline: 'offline',
      qrTitle: 'Scan with your phone', qrText: 'Open the camera on your phone and point it at the code.',
      connected: 'connected',
      portInUse: 'port {d} is already in use', portBlocked: 'port {d} is blocked', addressUnavailable: 'address {d} is not available',
      noNetwork: 'no network found', serverOther: 'server error', unreachable: 'backend not reachable',
    },
    {
      langBtn: 'Sprache: DE', langTitle: 'Auf Englisch umstellen',
      navHome: 'start', navEditor: 'editor', navDevices: 'geräte', navConnect: 'handy verbinden',
      cardH: 'MIT DEM<br>HANDY SCANNEN', cardOk: 'VERBUNDEN', ip: 'IP', code: 'CODE',
      expires: 'neuer Code in {s}s', hintLocked: 'Karte scannen, um ein Handy zu verbinden', signIn: 'Anmelden',
      sbWaiting: 'warte auf ein Handy…', sbReady: '{name} verbunden', sbOff: 'Handy-Server ist aus',
      pairTitle: 'Ein Handy möchte sich verbinden', pairText: '„{name}“ erlauben? Prüfe, ob das Handy diese Zahl zeigt:',
      allow: 'Erlauben', deny: 'Ablehnen', close: 'Schließen', devicesTitle: 'Geräte', devicesText: 'Scanne den Code mit einem weiteren Handy, um es hinzuzufügen.',
      noDevices: 'Es wurde noch kein Handy gekoppelt.', remove: 'Entfernen', online: 'verbunden', offline: 'offline',
      qrTitle: 'Mit dem Handy scannen', qrText: 'Öffne die Kamera am Handy und halte sie auf den Code.',
      connected: 'verbunden',
      portInUse: 'Port {d} ist schon belegt', portBlocked: 'Port {d} ist gesperrt', addressUnavailable: 'Adresse {d} ist nicht verfügbar',
      noNetwork: 'kein Netzwerk gefunden', serverOther: 'Serverfehler', unreachable: 'Backend nicht erreichbar',
    }
  );

  /* ---------- state + elements ---------- */
  const st = {
    mode: 'hero', // hero | editor
    busy: false,
    connected: false,
    deviceName: '',
    devices: [],
    server: null,
    pairing: null,
    pairingAt: 0,
    showQr: false,
    sheet: null,
  };
  const el = {};
  const root = document.documentElement;
  let sway = null;
  let outAnims = [];
  let entered = false;

  function anim(node, frames, opts) {
    const o = Object.assign({ fill: 'both', easing: EASE }, opts);
    o.duration = T(o.duration);
    o.delay = T(o.delay || 0);
    return node.animate(frames, o);
  }

  /* ---------- geometry ---------- */
  const LAPTOP_TOP = 80;
  const LAPTOP_BOT = 766;
  const LAPTOP_W = 1128;
  const SCREEN = { x: 272.8, y: 102.7, w: 894.4, h: 604.7 };
  let poses = { hero: { x: 0, y: 0, s: 1 }, screen: { x: 0, y: 0, s: 1 } };

  function layout() {
    const W = innerWidth, H = innerHeight;
    const u = Math.min(W / 1440, H / 900);
    root.style.setProperty('--n', u + 'px');

    const wmH = Math.min(W * 0.94 * 0.19, H * 0.27);
    el.wm.style.height = wmH + 'px';
    const wmTop = 52 * u;
    const top = wmTop + wmH * 0.9 + 4 * u;
    const sHero = Math.max(0.2, Math.min((H - 62 * u - top) / (LAPTOP_BOT - LAPTOP_TOP), (W * 0.74) / LAPTOP_W));
    poses.hero = { s: sHero, x: (W - 1440 * sHero) / 2, y: top - LAPTOP_TOP * sHero };

    const sScr = Math.max(W / SCREEN.w, H / SCREEN.h);
    poses.screen = {
      s: sScr,
      x: W / 2 - (SCREEN.x + SCREEN.w / 2) * sScr,
      y: H / 2 - (SCREEN.y + SCREEN.h / 2) * sScr,
    };

    const bs = Math.max(0.7, u * 1.05);
    el.badgePos.style.setProperty('--bs', bs);
    el.badgePos.style.left = W - 16 * u - 152 * bs + 'px';
    el.badgePos.style.top = Math.min(-165 * bs, H - 50 * u - 965 * bs) + 'px';
  }

  function place(m) {
    const p = poses[m];
    el.frame.style.transform = `translate(${p.x}px,${p.y}px) scale(${p.s})`;
    el.frame.classList.toggle('zoom', m === 'screen');
  }
  function glide(dur) {
    root.style.setProperty('--glide', dur);
    el.frame.classList.add('glide');
  }

  /* ---------- backend state ---------- */
  function setHtml(node, html) {
    if (node.dataset.h !== html) {
      node.dataset.h = html;
      node.innerHTML = html;
    }
  }
  const isSvg = (s) => typeof s === 'string' && /^\s*(<\?xml[^>]*>\s*)?<svg[\s>]/i.test(s);

  function errText(e) {
    return e ? UR.t(e.code, { d: e.detail || '' }) : '';
  }

  async function refresh() {
    let devs = [], pending = [], pv = null, srv = null, failed = false;
    try {
      [srv, devs, pending, pv] = await Promise.all([B.serverStatus(), B.devices(), B.pendingPairings(), B.pairingView()]);
    } catch (e) {
      failed = true;
    }
    st.backendDown = failed;
    st.server = srv;
    st.devices = devs || [];
    if (pv) {
      st.pairing = pv;
      st.pairingAt = Date.now();
    } else if (!failed) st.pairing = null;
    const connectedDev = st.devices.find((d) => d.connected);
    const was = st.connected;
    st.connected = !!connectedDev;
    st.deviceName = connectedDev ? connectedDev.name : '';
    if (st.connected && !was) {
      onConnected();
      if (st.seen) st.autoDive = true;
    }
    if (!st.connected && was) st.showQr = false;
    if (!failed) st.seen = true;
    render();
    showPending((pending || [])[0]);
    maybeAutoDive();
    if (st.sheet === 'devices') UR.renderDevices && UR.renderDevices();
    if (UR.editor && UR.editor.onDevices) UR.editor.onDevices(st.devices);
  }

  function onConnected() {
    if (!entered) return;
    anim(el.flash, [{ opacity: 0 }, { opacity: 0.55 }, { opacity: 0 }], { duration: 600, easing: 'ease-out' });
    el.card.classList.add('pulse');
    setTimeout(() => el.card.classList.remove('pulse'), 950);
  }

  function render() {
    const okView = st.connected && !st.showQr;
    document.body.classList.toggle('locked', !st.connected);
    el.card.classList.toggle('is-ok', okView);
    el.hit.classList.toggle('click', !okView);
    setHtml(el.cardH, okView ? UR.t('cardOk') : UR.t('cardH'));
    el.lIp.textContent = UR.t('ip');
    el.lCode.textContent = UR.t('code');
    el.okName.textContent = st.deviceName;
    el.okSub.textContent = UR.t('connected');
    const addr = st.server && st.server.running ? st.server.ip + ':' + st.server.port : '—';
    el.cIp.textContent = addr;
    const pv = st.pairing;
    el.cCode.textContent = pv && pv.code ? pv.code.replace(/(\d{3})(\d{3})/, '$1 $2') : '—';
    if (pv && isSvg(pv.qrSvg)) setHtml(el.qr, pv.qrSvg);
    else setHtml(el.qr, '');
    let foot = '';
    if (st.backendDown) foot = UR.t('unreachable');
    else if (st.server && !st.server.running) foot = errText(st.server.error) || UR.t('sbOff');
    el.cFoot.textContent = foot;
    tickFoot();
    el.sb.classList.toggle('ok', st.connected);
    el.sbLine.textContent = st.connected
      ? '✓ ' + UR.t('sbReady', { name: st.deviceName })
      : st.server && !st.server.running && !st.backendDown
      ? errText(st.server.error) || UR.t('sbOff')
      : UR.t('sbWaiting');
    el.hintTxt.textContent = UR.t('hintLocked');
    el.sbLogo.textContent = UR.t(st.connected ? 'connected' : 'signIn');
  }

  // The first connection of a phone opens the editor on its own; nothing to scroll.
  function maybeAutoDive() {
    if (!st.autoDive || !st.connected || st.mode !== 'hero' || st.busy || st.sheet) return;
    st.autoDive = false;
    setTimeout(() => {
      if (st.connected && st.mode === 'hero' && !st.busy && !st.sheet) toEditor();
    }, 1400);
  }

  function tickFoot() {
    if (!st.pairing || el.cFoot.dataset.err === '1') return;
    if (st.backendDown || (st.server && !st.server.running)) return;
    const left = Math.max(0, st.pairing.expiresInSecs - Math.floor((Date.now() - st.pairingAt) / 1000));
    el.cFoot.textContent = UR.t('expires', { s: left });
    if (left === 0 && Date.now() - st.pairingAt > 1500) refresh();
  }

  /* ---------- sheets ---------- */
  function openSheet(kind, html) {
    st.sheet = kind;
    el.sheet.innerHTML = html;
    el.sheetBg.classList.add('open');
    const f = el.sheet.querySelector('[autofocus],button');
    if (f) f.focus();
  }
  function closeSheet() {
    st.sheet = null;
    el.sheetBg.classList.remove('open');
    el.sheet.innerHTML = '';
    maybeAutoDive();
  }
  UR.closeSheet = closeSheet;
  UR.openSheet = openSheet;

  let pendingId = null;
  let pendingNow = null;
  function showPending(p) {
    pendingNow = p || null;
    if (!p) {
      if (st.sheet === 'pair') closeSheet();
      pendingId = null;
      return;
    }
    if (pendingId === p.id && st.sheet === 'pair') return;
    pendingId = p.id;
    openSheet(
      'pair',
      `<h3>${UR.esc(UR.t('pairTitle'))}</h3><p>${UR.esc(UR.t('pairText', { name: p.name }))}</p>
       <div class="big">${UR.esc(p.verify)}</div>
       <div class="btns"><button class="btn" data-a="deny">${UR.esc(UR.t('deny'))}</button>
       <button class="btn pri" data-a="allow" autofocus>${UR.esc(UR.t('allow'))}</button></div>`
    );
    el.sheet.querySelector('[data-a=allow]').onclick = async () => {
      await B.confirmPairing(p.id);
      closeSheet();
      refresh();
    };
    el.sheet.querySelector('[data-a=deny]').onclick = async () => {
      await B.denyPairing(p.id);
      closeSheet();
      refresh();
    };
  }

  function openQr() {
    const pv = st.pairing;
    openSheet(
      'qr',
      `<h3>${UR.esc(UR.t('qrTitle'))}</h3><p>${UR.esc(UR.t('qrText'))}</p>
       <div class="qrbig">${pv && isSvg(pv.qrSvg) ? pv.qrSvg : ''}</div>
       <div class="kv"><span>${UR.esc(UR.t('ip'))}</span><b>${UR.esc(el.cIp.textContent)}</b></div>
       <div class="kv"><span>${UR.esc(UR.t('code'))}</span><b>${UR.esc(el.cCode.textContent)}</b></div>
       <div class="btns"><button class="btn" data-a="close">${UR.esc(UR.t('close'))}</button></div>`
    );
    el.sheet.querySelector('[data-a=close]').onclick = closeSheet;
  }

  UR.renderDevices = function () {
    const pv = st.pairing;
    const list = st.devices.length
      ? st.devices
          .map(
            (d) => `<div class="dev ${d.connected ? 'on' : ''}"><i class="dot"></i>
            <div class="meta"><b>${UR.esc(d.name)}</b><span>${UR.esc(UR.t(d.connected ? 'online' : 'offline'))}${d.lastIp ? ' · ' + UR.esc(d.lastIp) : ''}${d.profileName ? ' · ' + UR.esc(d.profileName) : ''}</span></div>
            <button class="btn danger" data-rm="${UR.esc(d.id)}">${UR.esc(UR.t('remove'))}</button></div>`
          )
          .join('')
      : `<div class="empty">${UR.esc(UR.t('noDevices'))}</div>`;
    el.sheet.innerHTML = `<h3>${UR.esc(UR.t('devicesTitle'))}</h3><p>${UR.esc(UR.t('devicesText'))}</p>${list}
      <div class="qrbig" style="width:min(100%,220px);margin-top:16px">${pv && isSvg(pv.qrSvg) ? pv.qrSvg : ''}</div>
      <div class="kv"><span>${UR.esc(UR.t('ip'))}</span><b>${UR.esc(el.cIp.textContent)}</b></div>
      <div class="kv"><span>${UR.esc(UR.t('code'))}</span><b>${UR.esc(el.cCode.textContent)}</b></div>
      <div class="btns"><button class="btn" data-a="close">${UR.esc(UR.t('close'))}</button></div>`;
    el.sheet.querySelector('[data-a=close]').onclick = closeSheet;
    el.sheet.querySelectorAll('[data-rm]').forEach((b) => {
      b.onclick = async () => {
        await B.removeDevice(b.dataset.rm);
        refresh();
      };
    });
  };
  function openDevices() {
    openSheet('devices', '');
    UR.renderDevices();
  }

  /* ---------- hero animations ---------- */
  function startSway() {
    if (RM) return;
    sway = el.badge.animate(
      [{ transform: 'rotate(-1.1deg)' }, { transform: 'rotate(1.1deg)' }],
      { duration: 3200, iterations: Infinity, direction: 'alternate', easing: 'ease-in-out' }
    );
  }
  function swing() {
    if (RM) return;
    el.badge.animate(
      [{ transform: 'rotate(0)' }, { transform: 'rotate(-6deg)' }, { transform: 'rotate(4deg)' }, { transform: 'rotate(-2deg)' }, { transform: 'rotate(0)' }],
      { duration: 1400, easing: 'ease-out', composite: 'add' }
    );
  }
  function nudge() {
    swing();
    el.card.classList.remove('pulse');
    void el.card.offsetWidth;
    el.card.classList.add('pulse');
    setTimeout(() => el.card.classList.remove('pulse'), 950);
    if (!RM)
      el.hint.animate([{ translate: '-50% 0' }, { translate: '-56% 0' }, { translate: '-44% 0' }, { translate: '-50% 0' }], {
        duration: 420,
        easing: 'ease-out',
      });
  }

  function entrance() {
    if (entered) return;
    entered = true;
    document.documentElement.dataset.in = '1';
    if (RM) {
      document.querySelectorAll('.pre').forEach((n) => n.classList.remove('pre'));
      return;
    }
    const tags = [el.tHome, el.tEditor, el.tConnect, el.tDevices, el.tAbout, el.tLang];
    tags.forEach((t, i) =>
      anim(t, [{ opacity: 0, transform: 'translateY(-40px) rotate(-4deg)' }, { opacity: 1, transform: 'none' }], {
        duration: 700, delay: 120 + i * 80, easing: 'cubic-bezier(.3,1.5,.5,1)',
      })
    );
    anim(
      el.wm,
      [{ opacity: 0, transform: 'translateY(60px)', clipPath: 'inset(100% 0 0 0)' }, { opacity: 1, transform: 'none', clipPath: 'inset(0)' }],
      { duration: 1100, delay: 260 }
    );
    const drop = anim(
      el.badge,
      [
        { opacity: 0, transform: 'translateY(-120%) rotate(8deg)', offset: 0 },
        { opacity: 1, transform: 'translateY(0) rotate(-3deg)', offset: 0.6 },
        { transform: 'rotate(1.6deg)', offset: 0.8 },
        { transform: 'rotate(0)', offset: 1 },
      ],
      { duration: 1500, delay: 700 }
    );
    anim(el.hint, [{ opacity: 0 }, { opacity: 0.85 }], { duration: 600, delay: 1800 });
    drop.finished.then(() => {
      document.querySelectorAll('.pre').forEach((n) => n.classList.remove('pre'));
      document.getAnimations().forEach((a) => {
        if (a !== sway && a.effect && a.effect.getTiming && a.effect.getTiming().fill === 'both') a.cancel();
      });
      startSway();
    });
  }

  function heroOut() {
    if (sway) sway.cancel();
    sway = null;
    const o = { duration: 380, easing: 'cubic-bezier(.5,0,.75,0)', fill: 'forwards' };
    outAnims = [
      anim(el.wm, [{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateY(-40px)' }], o),
      anim(el.badge, [{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateY(-110%) rotate(-6deg)' }], o),
    ];
  }
  function heroIn() {
    outAnims.forEach((a) => a.cancel());
    outAnims = [];
    const o = { duration: 700, fill: 'forwards' };
    const a1 = anim(el.wm, [{ opacity: 0, transform: 'translateY(40px)' }, { opacity: 1, transform: 'none' }], o);
    const a2 = anim(
      el.badge,
      [
        { opacity: 0, transform: 'translateY(-110%) rotate(6deg)', offset: 0 },
        { opacity: 1, transform: 'translateY(0) rotate(-2deg)', offset: 0.7 },
        { opacity: 1, transform: 'rotate(0)', offset: 1 },
      ],
      { duration: 1100, fill: 'forwards' }
    );
    a2.finished.then(() => {
      a1.cancel();
      a2.cancel();
      startSway();
    });
  }

  /* ---------- dive: hero -> laptop screen -> editor ---------- */
  async function toEditor() {
    if (st.busy || st.mode !== 'hero' || st.sheet) return;
    if (!st.connected) return nudge();
    st.busy = true;
    document.body.classList.add('busy');
    heroOut();
    await sleep(T(330));
    glide('1.7s');
    place('screen');
    anim(el.flash, [{ opacity: 0 }, { opacity: 0.4 }, { opacity: 0 }], { duration: 900, delay: 500, easing: 'ease-out' });
    await sleep(T(1150));
    document.body.classList.add('is-editor');
    UR.editor.open();
    await sleep(T(700));
    el.frame.classList.remove('glide');
    st.mode = 'editor';
    st.busy = false;
  }

  async function toHero() {
    if (st.busy || st.mode !== 'editor') return;
    st.busy = true;
    UR.editor.close();
    await sleep(T(320));
    document.body.classList.remove('is-editor');
    glide('1.2s');
    place('hero');
    st.mode = 'hero';
    await sleep(T(650));
    heroIn();
    await sleep(T(700));
    el.frame.classList.remove('glide');
    document.body.classList.remove('busy');
    st.busy = false;
  }

  /* ---------- input ---------- */
  function bindInput() {
    addEventListener('keydown', (e) => {
      if (e.key !== 'Escape') return;
      if (st.sheet && st.sheet !== 'pair') return closeSheet();
      if (st.mode === 'editor' && !st.sheet && !(UR.editor && UR.editor.blocking())) toHero();
    });
    el.tHome.onclick = () => (st.mode === 'editor' ? toHero() : swing());
    el.tEditor.onclick = toEditor;
    el.tDevices.onclick = openDevices;
    el.tConnect.onclick = () => {
      st.showQr = true;
      render();
      nudge();
    };
    el.hit.addEventListener('pointerenter', () => st.mode === 'hero' && !st.busy && swing());
    el.hit.addEventListener('click', () => {
      if (st.mode !== 'hero' || st.busy) return;
      if (st.connected && !st.showQr) openDevices();
      else openQr();
    });
    el.sheetBg.addEventListener('pointerdown', (e) => {
      if (e.target === el.sheetBg && st.sheet && st.sheet !== 'pair') closeSheet();
    });
    let rz = 0;
    addEventListener('resize', () => {
      cancelAnimationFrame(rz);
      rz = requestAnimationFrame(() => {
        layout();
        el.frame.classList.remove('glide');
        place(st.mode === 'editor' ? 'screen' : 'hero');
      });
    });
  }

  /* ---------- boot ---------- */
  function boot() {
    Object.assign(el, {
      frame: $('#frame'), plate: $('#plate'), screen: $('#screen'), sb: $('#sb'), sbLine: $('#sbLine'), sbLogo: $('#sbLogo'), flash: $('#flash'),
      wm: $('#wm'), badgePos: $('#badgePos'), badge: $('#badge'), card: $('#card'), cardH: $('#cardH'), qr: $('#qr'),
      okbox: $('#okbox'), okName: $('#okName'), okSub: $('#okSub'), lIp: $('#lIp'), lCode: $('#lCode'), cIp: $('#cIp'),
      cCode: $('#cCode'), cFoot: $('#cFoot'), hit: $('#hit'), hint: $('#hint'), hintTxt: $('#hintTxt'),
      tHome: $('#tHome'), tEditor: $('#tEditor'), tDevices: $('#tDevices'), tConnect: $('#tConnect'),
      sheetBg: $('#sheetBg'), sheet: $('#sheet'),
    });
    el.tLang = $('#tLang');
    el.tAbout = $('#tAbout');
    const labelNav = () => {
      el.tAbout.textContent = UR.t('aboutBtn');
      el.tHome.textContent = UR.t('navHome');
      el.tEditor.textContent = UR.t('navEditor');
      el.tDevices.textContent = UR.t('navDevices');
      el.tConnect.textContent = UR.t('navConnect');
      el.tLang.textContent = UR.t('langBtn');
      el.tLang.title = UR.t('langTitle');
    };
    labelNav();
    el.tLang.addEventListener('click', UR.toggleLang);
    el.tAbout.addEventListener('click', () => UR.about.open());
    UR.onLang(() => {
      labelNav();
      render();
      // An open dialog keeps its place and is redrawn in the new language.
      if (st.sheet === 'pair' && pendingNow) { pendingId = null; showPending(pendingNow); }
      else if (st.sheet === 'qr') openQr();
      else if (st.sheet === 'devices') UR.renderDevices();
      else if (st.sheet === 'about') UR.about.open();
    });
    document.documentElement.lang = lang;
    document.getElementById('badgeImg').src = ASSETS.badge;
    layout();
    place('hero');
    render();
    bindInput();
    UR.editor.init(document.getElementById('editor'));

    const plateReady = new Promise((res) => {
      el.plate.addEventListener('load', res, { once: true });
      el.plate.addEventListener('error', res, { once: true });
      el.plate.src = ASSETS.plate;
    });
    const fontsReady = document.fonts && document.fonts.ready ? document.fonts.ready : Promise.resolve();
    Promise.race([Promise.all([fontsReady, plateReady]), sleep(2500)]).then(() => requestAnimationFrame(entrance));
    setTimeout(entrance, 4000);

    refresh();
    B.onEvent(() => refresh());
    setInterval(refresh, 2500);
    setInterval(tickFoot, 1000);
  }

  UR.scene = { boot, toHero, toEditor, openDevices, state: st };
})();
