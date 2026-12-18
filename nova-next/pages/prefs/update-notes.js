// (3.3.33) An update explains itself inside the app.
//
// The release carries a notes.md beside latest.yml (updater.rs fetches it), and Settings shows it
// where the update is offered: General › Check for updates, and the bar at the top of the page.
// The file is written in Arabic and English under two headings, and the panel shows the one the
// window is in. Nothing here is built from HTML in the notes: every line is set as text, so a
// release note can never bring markup into the window.
(() => {
  const AR = {
    "What's new": 'الجديد في هذا الإصدار',
    'Hide': 'إخفاء',
    'What this version brings': 'الجديد في هذا الإصدار',
    'No notes for this version': 'مفيش تفاصيل لهذا الإصدار',
    'Open the release page': 'افتح صفحة الإصدار',
  };
  const lang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'en');
  const t = (s) => (lang() === 'ar' ? AR[s] || s : s);

  // ---- the notes, as the lines a reader can follow -------------------------------------------
  // "## heading" starts a section, "- " is a bullet, "1. " a numbered line, blank lines separate
  // paragraphs. Anything else is a paragraph. **bold** and `code` are dropped to their text.
  const clean = (s) => s.replace(/\*\*(.+?)\*\*/g, '$1').replace(/`([^`]+)`/g, '$1').replace(/\[(.+?)\]\((.+?)\)/g, '$1');

  function pick(text) {
    const lines = String(text || '').replace(/\r\n/g, '\n').split('\n');
    const sections = [];
    let cur = { head: '', lines: [] };
    for (const line of lines) {
      const h = line.match(/^#{1,3}\s+(.*)$/);
      if (h) {
        if (cur.head || cur.lines.length) sections.push(cur);
        cur = { head: h[1].trim(), lines: [] };
      } else cur.lines.push(line);
    }
    if (cur.head || cur.lines.length) sections.push(cur);
    const want = lang() === 'ar' ? /العربية|عربي|arabic/i : /english|إنجليزي/i;
    const mine = sections.find((s) => want.test(s.head));
    if (mine) return mine.lines.join('\n');
    // no heading for this language: show everything, headings included
    return sections.map((s) => (s.head ? `## ${s.head}\n` : '') + s.lines.join('\n')).join('\n');
  }

  function body(text) {
    const wrap = document.createElement('div');
    wrap.className = 'un-body';
    wrap.dir = lang() === 'ar' ? 'rtl' : 'ltr';
    let list = null;
    let listTag = '';
    for (const raw of pick(text).split('\n')) {
      const line = raw.trim();
      if (!line) { list = null; listTag = ''; continue; }
      const bullet = line.match(/^[-*•]\s+(.*)$/);
      const num = line.match(/^\d+[.)]\s+(.*)$/);
      const head = line.match(/^#{1,6}\s+(.*)$/);
      if (head) {
        const h = document.createElement('b');
        h.className = 'un-h';
        h.textContent = clean(head[1]);
        wrap.append(h);
        list = null; listTag = '';
        continue;
      }
      if (bullet || num) {
        const tag = bullet ? 'ul' : 'ol';
        if (!list || listTag !== tag) {
          list = document.createElement(tag);
          listTag = tag;
          wrap.append(list);
        }
        const li = document.createElement('li');
        li.textContent = clean(bullet ? bullet[1] : num[1]);
        list.append(li);
        continue;
      }
      const p = document.createElement('p');
      p.textContent = clean(line);
      wrap.append(p);
      list = null; listTag = '';
    }
    return wrap;
  }

  // ---- the panel ------------------------------------------------------------------------------
  function panel() {
    let el = document.getElementById('un-panel');
    if (el) return el;
    el = document.createElement('div');
    el.id = 'un-panel';
    el.className = 'un-panel';
    el.hidden = true;
    const row = document.getElementById('update-check-row');
    if (row && row.parentElement) row.after(el);
    else document.getElementById('content')?.append(el);
    return el;
  }

  function show(notes, url, version) {
    const el = panel();
    const text = String(notes || '').trim();
    el.textContent = '';
    el.hidden = false;
    const head = document.createElement('div');
    head.className = 'un-head';
    const title = document.createElement('b');
    title.textContent = version ? `${t("What this version brings")} · ${version}` : t("What this version brings");
    const close = document.createElement('button');
    close.className = 'btn';
    close.textContent = t('Hide');
    close.addEventListener('click', () => { el.hidden = true; });
    head.append(title, close);
    el.append(head);
    if (text) el.append(body(text));
    else {
      const p = document.createElement('p');
      p.textContent = t('No notes for this version');
      el.append(p);
    }
    if (url) {
      const a = document.createElement('button');
      a.className = 'btn';
      a.textContent = t('Open the release page');
      a.addEventListener('click', () => window.prefs.openUrl?.(url));
      el.append(a);
    }
  }

  // a "What's new" button beside the check button, once there is something to read
  function button(notes, url, version) {
    const row = document.getElementById('update-check-row');
    if (!row || !String(notes || '').trim()) return;
    let b = document.getElementById('un-open');
    if (!b) {
      b = document.createElement('button');
      b.id = 'un-open';
      b.className = 'btn';
      b.textContent = t("What's new");
      b.addEventListener('click', () => show(b.dataset.notes, b.dataset.url, b.dataset.version));
      const host = row.querySelector('.btns') || row;
      host.append(b);
    }
    b.dataset.notes = notes;
    b.dataset.url = url || '';
    b.dataset.version = version || '';
    b.hidden = false;
  }

  let last = { notes: '', url: '', version: '' };
  const remember = (o) => {
    if (!o) return;
    if (o.notes !== undefined) last.notes = o.notes;
    if (o.url) last.url = o.url;
    if (o.version) last.version = o.version;
    button(last.notes, last.url, last.version);
  };
  window.prefs?.onUpdate?.(remember);
  window.prefs?.onUpdateCheck?.(remember);
  window.prefs?.updateState?.().then(remember);

  // the bar at the top of the page gets the same offer
  const bar = () => {
    const b = document.querySelector('.update-bar');
    if (!b || !String(last.notes || '').trim()) return;
    if (b.querySelector('#un-bar')) return;
    const btn = document.createElement('button');
    btn.id = 'un-bar';
    btn.className = 'btn';
    btn.textContent = t("What's new");
    btn.addEventListener('click', () => show(last.notes, last.url, last.version));
    b.append(btn);
  };
  // (3.3.36) the bar is filled in asynchronously by pages/prefs/update-bar.js; asking again a
  // moment later is enough, and cheaper than watching every change in the window
  window.prefs?.updateState?.().then(() => setTimeout(bar, 400));
  window.prefs?.onUpdate?.(() => setTimeout(bar, 200));
})();
