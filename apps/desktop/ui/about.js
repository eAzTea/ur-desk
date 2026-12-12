/*
 * "About" sheet: version, manual update check (read-only, links to the releases page), and shortcuts
 * to the log and data folders. Nothing is downloaded or installed automatically.
 */
(function () {
  'use strict';
  const UR = (window.UR = window.UR || {});
  const B = UR.bridge;

  UR.addStrings(
    {
      aboutBtn: 'About', aboutTitle: 'About', aboutVersion: 'Version', aboutLogs: 'Open log folder', aboutData: 'Open data folder',
      aboutCheck: 'Check for updates', aboutChecking: 'Checking…', aboutUpToDate: 'You are on the latest version ({v}).',
      aboutNoRelease: 'No release has been published yet.', aboutNewer: 'Version {v} is available.', aboutDownload: 'Open download page',
      aboutFailed: 'Could not reach GitHub. Check your internet connection.',
      aboutNote: 'Updates are never installed automatically: download the new version and start it instead of the old one. Your layouts and devices are kept.',
    },
    {
      aboutBtn: 'Info', aboutTitle: 'Info', aboutVersion: 'Version', aboutLogs: 'Log-Ordner öffnen', aboutData: 'Daten-Ordner öffnen',
      aboutCheck: 'Nach Updates suchen', aboutChecking: 'Suche…', aboutUpToDate: 'Du hast die neueste Version ({v}).',
      aboutNoRelease: 'Es wurde noch kein Release veröffentlicht.', aboutNewer: 'Version {v} ist verfügbar.', aboutDownload: 'Download-Seite öffnen',
      aboutFailed: 'GitHub ist nicht erreichbar. Prüfe deine Internetverbindung.',
      aboutNote: 'Updates werden nie automatisch installiert: Lade die neue Version herunter und starte sie statt der alten. Layouts und Geräte bleiben erhalten.',
    }
  );

  async function open() {
    const e = UR.esc, t = UR.t;
    const info = await B.appInfo().catch(() => null);
    UR.openSheet(
      'about',
      `<h3>${e(t('aboutTitle'))}</h3>
       <div class="kv"><span>${e(t('aboutVersion'))}</span><b>${e(info ? info.version : '?')}</b></div>
       <div class="kv"><span>GitHub</span><b>${e(info ? info.repo : '')}</b></div>
       <p style="margin-top:12px">${e(t('aboutNote'))}</p>
       <div class="obs-msg" id="abMsg"></div>
       <div class="btns" style="flex-wrap:wrap">
         <button class="btn" data-a="logs">${e(t('aboutLogs'))}</button>
         <button class="btn" data-a="data">${e(t('aboutData'))}</button>
         <button class="btn" data-a="check">${e(t('aboutCheck'))}</button>
         <button class="btn" data-a="close">${e(t('close'))}</button>
       </div>`
    );
    const sheet = document.getElementById('sheet');
    const q = (s) => sheet.querySelector(s);
    const msg = (text, cls) => { const m = q('#abMsg'); m.textContent = text; m.className = 'obs-msg ' + (cls || ''); };
    q('[data-a=close]').onclick = UR.closeSheet;
    q('[data-a=logs]').onclick = () => B.openFolder('logs').catch((err) => msg(String(err), 'bad'));
    q('[data-a=data]').onclick = () => B.openFolder('data').catch((err) => msg(String(err), 'bad'));
    q('[data-a=check]').onclick = async () => {
      msg(t('aboutChecking'));
      try {
        const u = await B.checkUpdate();
        if (u.available) {
          msg(t('aboutNewer', { v: u.latest }), 'ok');
          if (!q('[data-a=dl]')) {
            const b = document.createElement('button');
            b.className = 'btn pri';
            b.dataset.a = 'dl';
            b.textContent = t('aboutDownload');
            b.onclick = () => B.openFolder('releases').catch((err) => msg(String(err), 'bad'));
            q('.btns').append(b);
          }
        } else if (!u.latest) msg(t('aboutNoRelease'));
        else msg(t('aboutUpToDate', { v: u.current }), 'ok');
      } catch (_) {
        msg(t('aboutFailed'), 'bad');
      }
    };
  }

  UR.about = { open };
})();
