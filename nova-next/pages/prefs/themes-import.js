// (3.3.26) Settings › Themes: your own theme, from a .css file. The file is checked in Rust before
// it is stored (one [data-theme="name"] block, --th-* and --fill-* values only), so this page only
// asks for the file, shows the answer, and paints the result on the gallery.
(() => {
  const btn = document.getElementById('my-theme-import');
  const clr = document.getElementById('my-theme-clear');
  const note = document.getElementById('my-theme-note');
  const grid = document.getElementById('themes');
  if (!btn || !grid) return;
  const STYLE = 'user-theme-prefs';
  // (3.3.81) importing a theme is Pro: the row keeps its place, the press says why and where to go
  const pro = () => !!(window.__finishPro && !window.__finishPro.entitled());
  for (const el of [btn, clr]) {
    if (!el) continue;
    el.addEventListener('click', (e) => {
      if (!pro()) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      window.__finishPro.prompt('استيراد الثيمات');
    }, true);
  }
  const row = document.getElementById('my-theme-row');
  if (row && !row.querySelector('.pro-chip')) {
    const b = row.querySelector('.txt b');
    if (b) b.insertAdjacentHTML('beforeend', '<span class="pro-chip">PRO</span>');
  }

  function paint(css) {
    let el = document.getElementById(STYLE);
    if (!css) { if (el) el.remove(); return; }
    if (!el) { el = document.createElement('style'); el.id = STYLE; document.head.append(el); }
    if (el.textContent !== css) el.textContent = css;
  }

  function card(f, css) {
    const old = grid.querySelector('[data-theme="custom"]');
    if (old) old.remove();
    if (!css) return;
    const name = f.userTheme || 'custom';
    const b = document.createElement('button');
    b.className = 'th-card';
    b.setAttribute('role', 'radio');
    b.dataset.theme = 'custom';
    b.setAttribute('aria-checked', String(f.theme === 'custom'));
    b.innerHTML = '<span class="th-stage"><span class="th-pill"><b>9:41</b><span>☀ 24°</span></span>' +
      '<span class="th-pill wide"><i class="th-art"></i><span class="th-song">Golden Hour</span></span>' +
      '<i class="th-check" aria-hidden="true"></i></span>' +
      '<span class="th-meta"><b>' + (f.userThemeLabel || 'Your theme') + '</b><small>' + name + '</small></span>';
    // the card previews the imported colours: the block is scoped to [data-theme="<name>"]
    b.querySelector('.th-stage').setAttribute('data-theme', name);
    b.style.setProperty('background', 'var(--th-prev, #1b1f27)');
    b.addEventListener('click', () => {
      window.prefs.setFeatures({ theme: 'custom' });
      document.querySelectorAll('.th-card').forEach((c) => c.setAttribute('aria-checked', String(c === b)));
    });
    grid.prepend(b);
  }

  let features = {};
  function apply(f) {
    if (!f) return;
    features = f;
    paint(f.userThemeCss || '');
    card(f, f.userThemeCss || '');
    if (note) {
      note.textContent = f.userThemeCss
        ? 'ثيمك: ' + (f.userTheme || '') + ' — محفوظ ومستخدم'
        : 'ملف .css فيه بلوك واحد [data-theme="name"] بقيم --th-*';
    }
    if (clr) clr.hidden = !f.userThemeCss;
  }

  btn.addEventListener('click', async () => {
    btn.disabled = true;
    try {
      const r = await window.prefs.themeImport();
      if (r && r.ok) {
        const f = await window.prefs.features();
        apply(f);
        if (note) note.textContent = 'اتحمّل الثيم ' + r.name + ' واتفعّل';
      } else if (r && r.error) {
        if (note) note.textContent = 'الملف مرفوض: ' + r.error;
      }
    } finally {
      btn.disabled = false;
    }
  });

  clr?.addEventListener('click', async () => {
    await window.prefs.themeClear();
    apply(await window.prefs.features());
  });

  window.prefs.features().then(apply);
  window.prefs.onFeatures?.(apply);
})();
