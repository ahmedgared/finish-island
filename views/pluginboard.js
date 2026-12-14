// Plugins drawer (3.3.18): the island's plug tab shows what is installed, one tap opens it, and
// "إدارة" opens the same list as cards with a version, a category and an install/remove button.
// The real plugins (Quran Radio, Tasks) go through the plugin service; the app's own surfaces
// (Pomodoro, الصلاة, Widgets) are installed with the app and only their tab is shown or hidden.
// Nothing is downloaded from the internet: the catalog stays off until a market exists.
(() => {
  const view = $('#v-plugins');
  if (!view) return;

  const CORE = [
    { id: 'pomodoro', name: 'Pomodoro', version: '1.3.0', cat: 'إنتاجية', dev: 'Finish', tab: 'timer', color: '#ff9f0a', core: true },
    { id: 'tasks', name: 'Tasks', version: '1.2.1', cat: 'إنتاجية', dev: 'Finish', tab: 'tasks', color: '#30d158', core: false },
    { id: 'prayer', name: 'الصلاة', version: '1.4.0', cat: 'إسلامي', dev: 'Finish', tab: 'prayer', color: '#5e9bff', core: true },
    { id: 'radio', name: 'إذاعة القرآن', version: '1.0.4', cat: 'إسلامي', dev: 'Finish', tab: 'radio', color: '#ff6b6b', core: false },
    { id: 'widgets', name: 'Widgets', version: '1.1.0', cat: 'أدوات', dev: 'Finish', tab: null, color: '#bf7bff', core: true },
  ];

  const HIDE_KEY = 'finish.plugins.hidden';
  const hidden = () => {
    try {
      return JSON.parse(localStorage.getItem(HIDE_KEY) || '[]');
    } catch {
      return [];
    }
  };
  const setHidden = (list) => {
    try {
      localStorage.setItem(HIDE_KEY, JSON.stringify(list));
    } catch {}
  };

  const tabOf = (id) => document.querySelector('[data-tab="' + id + '"]');
  const installed = (p) => (p.tab ? !hidden().includes(p.id) && !!tabOf(p.tab) : true);

  function apply() {
    const off = hidden();
    for (const p of CORE) {
      const t = p.tab && tabOf(p.tab);
      if (!t) continue;
      const hide = off.includes(p.id);
      if (t.hidden !== hide) t.hidden = hide;
    }
  }

  const ICONS = {
    pomodoro: '<svg viewBox="0 0 24 24"><circle cx="12" cy="13" r="8"/><path d="M12 9v4M9 2h6"/></svg>',
    tasks: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="5"/><path d="m8 12.5 3 3 5-6"/></svg>',
    prayer: '<svg viewBox="0 0 24 24"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>',
    radio: '<svg viewBox="0 0 24 24"><path d="M4 9.5 18 4"/><rect x="3" y="9" width="18" height="11" rx="2"/><circle cx="8.5" cy="14.5" r="2.5"/></svg>',
    widgets: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>',
  };

  const drawer = $('#plg-drawer');
  const page = $('#plg-page');
  const grid = $('#plg-grid');
  const cards = $('#plg-cards');

  function drawDrawer() {
    const on = CORE.filter(installed);
    $('#plg-sub').textContent = on.length + ' مثبتة · اضغط واحدة تفتحها';
    grid.innerHTML = '';
    for (const p of on) {
      const b = document.createElement('button');
      b.className = 'plg-tile';
      b.innerHTML = '<span class="plg-ico" style="color:' + p.color + '">' + (ICONS[p.id] || '') + '</span><span class="plg-name"></span>';
      b.querySelector('.plg-name').textContent = p.name;
      b.addEventListener('click', () => {
        if (p.tab && tabOf(p.tab)) tabOf(p.tab).click();
        else showToast('plugin', p.name, 'مفيش تاب ليه', 0, 3000);
      });
      grid.append(b);
    }
  }

  function drawCards() {
    cards.innerHTML = '';
    for (const p of CORE) {
      const on = installed(p);
      const el = document.createElement('div');
      el.className = 'plg-card';
      el.innerHTML =
        '<span class="plg-sq" style="background:' + p.color + '22;color:' + p.color + '">' + (ICONS[p.id] || '') + '</span>' +
        '<span class="plg-info"><b></b><span class="plg-meta"></span></span>' +
        '<button class="pill small plg-btn"></button>';
      el.querySelector('b').textContent = p.name;
      el.querySelector('.plg-meta').textContent = p.version + ' · ' + p.cat + ' · ' + p.dev;
      const btn = el.querySelector('.plg-btn');
      btn.textContent = on ? 'إزالة' : 'تثبيت';
      btn.classList.toggle('primary', !on);
      btn.addEventListener('click', () => toggle(p, on));
      cards.append(el);
    }
    $('#plg-count').textContent = CORE.filter(installed).length + ' / ' + CORE.length;
  }

  function toggle(p, on) {
    if (on) {
      if (p.core) {
        const off = hidden().filter((x) => x !== p.id);
        setHidden(off);
      } else if (bridge.pluginRemove) bridge.pluginRemove(p.id);
      else setHidden(hidden().filter((x) => x !== p.id));
      showToast('plugin', 'تمت إزالة ' + p.name, '', 0, 2500);
    } else {
      if (p.core) setHidden([...hidden().filter((x) => x !== p.id), p.id]);
      else if (bridge.pluginInstall) bridge.pluginInstall(p.id);
      showToast('plugin', 'تم تثبيت ' + p.name, '✓', 0, 2500);
    }
    apply();
    drawDrawer();
    drawCards();
  }

  const manage = $('#plg-manage');
  if (manage) manage.addEventListener('click', () => { page.hidden = false; drawer.hidden = true; drawCards(); });
  const back = $('#plg-back');
  if (back) back.addEventListener('click', () => { page.hidden = true; drawer.hidden = false; drawDrawer(); });

  // the strip holds ten tabs now: whichever one is picked scrolls into view, so its label is
  // never cut in half at the edge
  document.addEventListener('click', (e) => {
    const t = e.target && e.target.closest ? e.target.closest('.seg .tab') : null;
    if (t) setTimeout(() => { try { t.scrollIntoView({ inline: 'nearest', block: 'nearest' }); } catch {} }, 30);
  }, true);

  apply();
  drawDrawer();
  // a plugin installed from Settings changes the strip: redraw when the tab is opened again
  const t = tabOf('plugins');
  if (t) t.addEventListener('click', () => { apply(); drawDrawer(); });
})();
