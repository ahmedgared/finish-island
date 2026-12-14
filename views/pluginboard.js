// Plugins drawer (3.3.18): the plug tab lists what the app can open, and "إدارة" opens the same
// list as cards. Two kinds, and each card only offers the switch that really exists:
//   - the surfaces that ship inside the app (Pomodoro, المهام, الصلاة, إذاعة القرآن, Widgets) have no
//     version of their own: they move with the app, so the card shows the app version and the
//     button shows or hides their tab.
//   - a plugin that came from the plugin service carries its own version and is removed through it.
// Nothing is downloaded from the internet here: the catalog stays off until a market exists.
(() => {
  const view = $('#v-plugins');
  if (!view) return;

  const BUILTIN = [
    { id: 'pomodoro', name: 'Pomodoro', cat: 'إنتاجية', tab: 'timer', color: '#ff9f0a' },
    { id: 'tasks', name: 'المهام', cat: 'إنتاجية', tab: 'tasks', color: '#30d158' },
    { id: 'prayer', name: 'الصلاة', cat: 'إسلامي', tab: 'prayer', color: '#5e9bff' },
    { id: 'radio', name: 'إذاعة القرآن', cat: 'إسلامي', tab: 'radio', color: '#ff6b6b' },
    { id: 'widgets', name: 'Widgets', cat: 'أدوات', tab: null, color: '#bf7bff' },
  ];

  const ICONS = {
    pomodoro: '<svg viewBox="0 0 24 24"><circle cx="12" cy="13" r="8"/><path d="M12 9v4M9 2h6"/></svg>',
    tasks: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="5"/><path d="m8 12.5 3 3 5-6"/></svg>',
    prayer: '<svg viewBox="0 0 24 24"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>',
    radio: '<svg viewBox="0 0 24 24"><path d="M4 9.5 18 4"/><rect x="3" y="9" width="18" height="11" rx="2"/><circle cx="8.5" cy="14.5" r="2.5"/></svg>',
    widgets: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>',
    service: '<svg viewBox="0 0 24 24"><path d="M19.4 13.6a2.4 2.4 0 1 0 0-3.2H18V7a1 1 0 0 0-1-1h-3.4V4.6a2.4 2.4 0 1 0-3.2 0V6H7a1 1 0 0 0-1 1v3.4H4.6a2.4 2.4 0 1 0 0 3.2H6V17a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1v-3.4Z"/></svg>',
  };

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
  const isOn = (p) => (p.tab ? !hidden().includes(p.id) && !!tabOf(p.tab) : true);

  // the app's own version, for the surfaces that have none of their own
  let appVer = '';
  let service = []; // installed plugins from the plugin service: { id, name, version }

  const drawer = $('#plg-drawer');
  const page = $('#plg-page');
  const grid = $('#plg-grid');
  const cards = $('#plg-cards');

  function apply() {
    const off = hidden();
    for (const p of BUILTIN) {
      const t = p.tab && tabOf(p.tab);
      if (!t) continue;
      const hide = off.includes(p.id);
      if (t.hidden !== hide) t.hidden = hide;
    }
  }

  function drawDrawer() {
    const on = BUILTIN.filter(isOn);
    $('#plg-sub').textContent = on.length + ' مثبتة · اضغط واحدة تفتحها';
    grid.innerHTML = '';
    for (const p of on) {
      const b = document.createElement('button');
      b.className = 'plg-tile';
      b.innerHTML =
        '<span class="plg-ico" style="color:' + p.color + '">' + (ICONS[p.id] || '') + '</span>' +
        '<span class="plg-name"></span>';
      b.querySelector('.plg-name').textContent = p.name;
      b.addEventListener('click', () => {
        if (p.tab && tabOf(p.tab)) tabOf(p.tab).click();
        else if (bridge.openSettings) bridge.openSettings();
      });
      grid.append(b);
    }
  }

  function addCard(name, meta, icon, color, label, primary, onClick) {
    const el = document.createElement('div');
    el.className = 'plg-card';
    el.innerHTML =
      '<span class="plg-sq" style="background:' + color + '22;color:' + color + '">' + icon + '</span>' +
      '<span class="plg-info"><b></b><span class="plg-meta"></span></span>' +
      '<button class="pill small plg-btn"></button>';
    el.querySelector('b').textContent = name;
    el.querySelector('.plg-meta').textContent = meta;
    const btn = el.querySelector('.plg-btn');
    btn.textContent = label;
    btn.classList.toggle('primary', !!primary);
    btn.addEventListener('click', onClick);
    cards.append(el);
  }

  function drawCards() {
    cards.innerHTML = '';
    for (const p of BUILTIN) {
      const on = isOn(p);
      const meta = [appVer, p.cat, 'مدمج'].filter(Boolean).join(' · ');
      addCard(p.name, meta, ICONS[p.id] || '', p.color, on ? 'إخفاء' : 'إظهار', !on, () => {
        setHidden(on ? [...hidden().filter((x) => x !== p.id), p.id] : hidden().filter((x) => x !== p.id));
        apply();
        drawDrawer();
        drawCards();
        showToast('plugin', (on ? 'تم إخفاء ' : 'تم إظهار ') + p.name, '', 0, 2000);
      });
    }
    for (const s of service) {
      addCard(s.name, [s.version, 'من المكتبة'].filter(Boolean).join(' · '), ICONS.service, '#8e8e93', 'إزالة', false, () => {
        if (bridge.pluginRemove) bridge.pluginRemove(s.id);
        showToast('plugin', 'تمت إزالة ' + s.name, '', 0, 2500);
        setTimeout(refreshService, 700);
      });
    }
    $('#plg-count').textContent = BUILTIN.filter(isOn).length + service.length + ' / ' + (BUILTIN.length + service.length);
  }

  function refreshService() {
    if (!bridge.plugins) return;
    Promise.resolve()
      .then(() => bridge.plugins())
      .then((list) => {
        const rows = Array.isArray(list) ? list : [];
        // a plugin that only powers a tab the app already has is that tab: showing it twice
        // would offer "إزالة" for something the strip still shows
        const KIND_TAB = { tasks: 'tasks', stations: 'radio', radio: 'radio', prayer: 'prayer', timer: 'timer' };
        service = rows
          .filter((p) => p && p.id && !BUILTIN.some((b) => b.id === p.id))
          .filter((p) => !(KIND_TAB[p.kind] && tabOf(KIND_TAB[p.kind])))
          .map((p) => ({ id: p.id, name: p.name || p.id, version: p.version || '' }));
        drawCards();
      })
      .catch(() => {});
  }

  const manage = $('#plg-manage');
  if (manage)
    manage.addEventListener('click', () => {
      page.hidden = false;
      drawer.hidden = true;
      drawCards();
      refreshService();
    });
  const back = $('#plg-back');
  if (back)
    back.addEventListener('click', () => {
      page.hidden = true;
      drawer.hidden = false;
      drawDrawer();
    });

  // the strip holds ten tabs now: whichever one is picked scrolls into view, so its label is
  // never cut in half at the edge
  document.addEventListener(
    'click',
    (e) => {
      const t = e.target && e.target.closest ? e.target.closest('.seg .tab') : null;
      if (t)
        setTimeout(() => {
          try {
            t.scrollIntoView({ inline: 'nearest', block: 'nearest' });
          } catch {}
        }, 30);
    },
    true
  );

  apply();
  drawDrawer();
  // the app's version, for the surfaces that ship inside it
  if (bridge.appVersion)
    Promise.resolve()
      .then(() => bridge.appVersion())
      .then((g) => {
        appVer = (g && g.version) || '';
        drawCards();
      })
      .catch(() => {});
  // the plugin service knows its own versions; ask once it has had time to load
  refreshService();
  // a plugin installed from Settings changes the strip: redraw when the tab is opened again
  const t = tabOf('plugins');
  if (t)
    t.addEventListener('click', () => {
      apply();
      drawDrawer();
      refreshService();
    });
})();
