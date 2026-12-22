// (3.6.0) The dock's page. One bar: the two commands, his app tiles, the widgets, the tray.
// Everything it shows comes from the app's own channels, so the dock never invents a number:
// the clock and the next prayer are the island's own, the weather is the island's own, and the
// tiles are the same pinned apps with the same real icons the Apps tab shows.
(() => {
  const $ = (s) => document.querySelector(s);
  // (3.6.1) One missing node must never take the whole bar down: every listener goes through here,
  // and a page that cannot find its own markup says so instead of going quietly blank.
  const on = (sel, ev, fn) => {
    const el = $(sel);
    if (el) el.addEventListener(ev, fn);
    else console.error(`[dock] no ${sel} for ${ev}`);
    return el;
  };
  // the last thing that went wrong, shown in the bar: a blank bar tells nobody anything
  let fault = '';
  const fail = (what, e) => {
    fault = `${what}: ${e && e.message ? e.message : e}`;
    console.error(`[dock] ${fault}`);
    const chip = $('#fault');
    if (chip) {
      chip.textContent = fault;
      chip.hidden = false;
    }
  };
  window.addEventListener('error', (e) => fail('error', e.error || e.message));
  window.addEventListener('unhandledrejection', (e) => fail('promise', e.reason));

  // (3.6.1) Every question to the app goes through here: it answers in a moment or not at all, and
  // a page that waits forever is a blank bar. A missing bridge is a fault that says so.
  // (3.6.1) The one call that could take the whole page down was `listen(...)`: with no
  // bridge it threw before anything was painted, and the bar stayed empty with no error anywhere.
  // (3.6.2) The wrapper called itself instead of the bridge: `listen(...)` inside `listen` is
  // infinite recursion, so every subscription died with "Maximum call stack size exceeded" and no
  // app tile ever appeared. It now calls the bridge, and says so plainly when there is none.
  const listen = (channel, cb) => {
    try {
      if (!window.dock || typeof window.dock.on !== 'function') throw new Error('no bridge');
      return window.dock.on(channel, cb);
    } catch (e) {
      fail('bridge', e);
    }
  };

  const ask = (channel, ...args) =>
    new Promise((resolve) => {
      let done = false;
      const settle = (v) => {
        if (!done) {
          done = true;
          resolve(v);
        }
      };
      setTimeout(() => settle(null), 4000);
      try {
        Promise.resolve(window.dock.call(channel, ...args)).then(settle, () => settle(null));
      } catch (e) {
        fail('bridge', e);
        settle(null);
      }
    });
  const LOC = 'ar-EG-u-nu-latn';
  const NAMES = { fajr: 'الفجر', sunrise: 'الشروق', dhuhr: 'الظهر', asr: 'العصر', maghrib: 'المغرب', isha: 'العشاء' };
  const ORDER = ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha'];
  const WMO = (c) => {
    const n = Number(c);
    if (n === 0) return 'صافي';
    if (n <= 2) return 'غائم جزئي';
    if (n === 3) return 'غائم';
    if (n === 45 || n === 48) return 'ضباب';
    if (n >= 51 && n <= 57) return 'رذاذ';
    if (n >= 61 && n <= 67) return 'مطر';
    if (n >= 71 && n <= 77) return 'ثلج';
    if (n >= 80 && n <= 82) return 'زخات مطر';
    if (n >= 95) return 'رعد';
    return '';
  };

  let feats = {};
  let pinned = [];
  let running = new Set();
  let order = [];
  let hideTimer = 0;
  // (3.6.4) what the pointer is on right now: the bar, the preview popup, or the options panel
  let overBar = false;
  let overPrev = false;
  let overOpts = false;
  // (3.6.6) the tile the pointer is resting on, and how long a leave waits before it counts
  let hoverTile = null;
  const GRACE = 420;

  const pad = (n) => String(n).padStart(2, '0');

  // ---------------- the glass ----------------
  // The app takes the screen under the dock and hands it here as raw pixels (BGRA), the same way
  // the island's card gets its own. Each surface draws that frame at its own place in the window,
  // so the pills refract what is really behind them and not a colour.
  const bds = [...document.querySelectorAll('.bd')];
  let glassSeen = false;

  function alignGlass() {
    const w = window.innerWidth;
    const h = window.innerHeight;
    for (const c of bds) {
      const pill = c.parentElement;
      if (!pill) continue;
      if (c.width !== w || c.height !== h) {
        c.width = w;
        c.height = h;
      }
      // the capture is the whole window: move it so this pill shows the part behind itself.
      // getBoundingClientRect, not offsetLeft/offsetTop: the dock bar is the pills' offset parent,
      // so its own place in the window (bottom or top) would be counted twice otherwise.
      const r = pill.getBoundingClientRect();
      c.style.left = `${-Math.round(r.left)}px`;
      c.style.top = `${-Math.round(r.top)}px`;
      c.style.width = `${w}px`;
      c.style.height = `${h}px`;
    }
  }

  async function drawFrame(frame) {
    if (!frame || !bds.length) return;
    let img;
    try {
      if (typeof frame === 'string') {
        img = new Image();
        img.src = frame;
        await img.decode();
      } else {
        const px = new Uint8ClampedArray(frame.bgra.buffer, frame.bgra.byteOffset, frame.bgra.byteLength);
        for (let i = 0; i < px.length; i += 4) {
          const b = px[i];
          px[i] = px[i + 2];
          px[i + 2] = b;
          px[i + 3] = 255;
        }
        img = await createImageBitmap(new ImageData(px, frame.w, frame.h));
      }
    } catch {
      return;
    }
    alignGlass();
    for (const c of bds) {
      const ctx = c.getContext('2d');
      if (!ctx) continue;
      const { width: w, height: h } = c;
      ctx.filter = 'none';
      ctx.clearRect(0, 0, w, h);
      ctx.filter = 'blur(18px) saturate(170%) brightness(.95)';
      ctx.drawImage(img, -20, -20, w + 40, h + 40);
    }
    img.close?.();
    if (!glassSeen) {
      glassSeen = true;
      document.body.classList.add('has-glass');
      document.body.classList.remove('no-glass');
    }
  }

  // ---------------- the clock ----------------
  function clockText(d) {
    const h24 = feats.clock24 === true;
    return new Intl.DateTimeFormat(LOC, { hour: h24 ? '2-digit' : 'numeric', minute: '2-digit', hour12: !h24 }).format(d);
  }
  // the reference's own line: "الاثنين، 22 ديسمبر" - the weekday, then the day and the month
  function dateText(d) {
    const wd = new Intl.DateTimeFormat(LOC, { weekday: 'long' }).format(d);
    const dm = new Intl.DateTimeFormat(LOC, { day: 'numeric', month: 'long' }).format(d);
    return `${wd}، ${dm}`;
  }
  function tickClock() {
    const d = new Date();
    $('#d-time').textContent = clockText(d);
    $('#d-date').textContent = dateText(d);
  }

  // ---------------- the next prayer ----------------
  let prayer = null;
  function at(dateStr, hhmm) {
    const [y, m, d] = String(dateStr || '').split('-').map(Number);
    const [h, mi] = String(hhmm || '').split(':').map(Number);
    if (!y || Number.isNaN(h)) return null;
    return new Date(y, m - 1, d, h, mi, 0, 0);
  }
  function drawPrayer() {
    const now = new Date();
    const today = prayer?.today;
    if (!today?.times) {
      $('#d-pr-name').textContent = '—';
      $('#d-pr-left').textContent = '';
      return;
    }
    // today's and tomorrow's times, in order, so the ring spans the gap between two prayers
    const list = [];
    for (const [day, dateStr] of [[today, today.date], [prayer.tomorrow, prayer.tomorrow?.date]]) {
      if (!day?.times) continue;
      for (const k of ORDER) {
        const t = at(dateStr, day.times[k]);
        if (t) list.push({ k, t });
      }
    }
    list.sort((a, b) => a.t - b.t);
    const i = list.findIndex((x) => x.t > now);
    const next = list[i];
    if (!next) return;
    const prev = list[i - 1] || { t: next.t - 3 * 3600e3 };
    const span = Math.max(1, next.t - prev.t);
    const done = Math.min(1, Math.max(0, (now - prev.t) / span));
    // (3.6.4) the reference's own split: the prayer and its time on the first line, "بعد X س Y د"
    // under it, the ring filling toward the next prayer, and the thin line that fills between the two
    $('#d-pr-name').textContent = `${NAMES[next.k] || next.k} ${clockText(next.t)}`;
    const ms = Math.max(0, next.t - now);
    const hh = Math.floor(ms / 3600e3);
    const mm = Math.floor((ms % 3600e3) / 60e3);
    $('#d-pr-left').textContent = `بعد ${hh} س ${mm} د`;
    $('#d-pr-bar').style.width = `${(done * 100).toFixed(1)}%`;
    const ring = $('#d-pr-ring');
    if (ring) ring.style.setProperty('--p', done.toFixed(3) + 'turn');
    $('#w-prayer').title = `${NAMES[next.k]} ${clockText(next.t)}`;
  }
  async function loadPrayer() {
    try {
      prayer = await ask('prayer-snapshot');
    } catch {}
    drawPrayer();
  }

  // ---------------- the weather ----------------
  async function loadWeather() {
    try {
      const s = await ask('system-snapshot');
      const w = s?.weather;
      if (w && typeof w.temp === 'number') {
        $('#w-wx').hidden = false;
        // (3.6.4) the reference's weather block: the condition phrase as the main line, the place
        // under it, and the day's own range beneath both, with a dot where it is right now
        $('#d-wx-name').textContent = WMO(w.code) || 'الآن';
        $('#d-wx-city').textContent = `${w.city || ''}${w.city ? ' · ' : ''}${Math.round(w.temp)}°`;
        const lo = Number(w.lo);
        const hi = Number(w.hi);
        const fill = $('#d-wx-fill');
        const dot = $('#d-wx-dot');
        if (fill && dot && Number.isFinite(lo) && Number.isFinite(hi) && hi > lo) {
          const at = Math.min(1, Math.max(0, (Number(w.temp) - lo) / (hi - lo)));
          fill.style.width = '100%';
          dot.style.insetInlineStart = `${(at * 100).toFixed(1)}%`;
          $('#d-wx-range').title = `${lo}° — ${hi}°`;
        } else if (fill && dot) {
          // no range from the app: no line at all, rather than a line that claims one
          fill.parentElement.hidden = true;
        }
        wxGlyph(Number(w.code), w.isDay !== false);
        $('#w-wx').title = `${Math.round(w.temp)}° · ${WMO(w.code) || ''}${w.city ? ' · ' + w.city : ''}`.trim();
      } else {
        $('#w-wx').hidden = true;
      }
    } catch {}
  }

  // the weather glyph: one shape per kind, drawn here so it follows the theme's stroke
  const SUN = '<circle cx="12" cy="12" r="4.2"/><path d="M12 2.4v2.2M12 19.4v2.2M2.4 12h2.2M19.4 12h2.2M5.2 5.2l1.6 1.6M17.2 17.2l1.6 1.6M18.8 5.2l-1.6 1.6M6.8 17.2l-1.6 1.6"/>';
  const MOON = '<path d="M12 3.2a6 6 0 0 0 8.8 8.8A9 9 0 1 1 12 3.2Z"/>';
  const CLOUD = '<path d="M7 18h9.5a3.5 3.5 0 0 0 .3-7 5 5 0 0 0-9.5-1.2A3.6 3.6 0 0 0 7 18Z"/>';
  const RAIN = CLOUD + '<path d="M8.5 20.5 7.5 22M12 20.5 11 22M15.5 20.5 14.5 22"/>';
  const SNOW = CLOUD + '<path d="M8.5 20.6v2M11.5 20.6v2M14.5 20.6v2"/>';
  const FOG = '<path d="M6 9.5h11M4.5 13h14M6 16.5h11"/>';
  const STORM = CLOUD + '<path d="m12.6 18.6-2.2 4h3l-1 2.4"/>';
  function wxGlyph(code, day) {
    const c = Number(code);
    let d = day ? SUN : MOON;
    if (c === 0) d = day ? SUN : MOON;
    else if (c <= 2) d = CLOUD + (day ? SUN : MOON);
    else if (c === 3) d = CLOUD;
    else if (c === 45 || c === 48) d = FOG;
    else if (c >= 71 && c <= 77) d = SNOW;
    else if ((c >= 51 && c <= 67) || (c >= 80 && c <= 82)) d = RAIN;
    else if (c >= 95) d = STORM;
    const el = $('#d-wx-ico');
    if (el) el.innerHTML = d;
  }

  // ---------------- the timer ----------------
  // (3.4.0) The same countdown the island shows: the state lives in features, so starting it here
  // starts it there, and pausing it there pauses it here. Nothing is counted twice.
  const timerState = () => ({
    total: Number(feats.timerTotal || 0),
    end: Number(feats.timerEnd || 0),
    left: Number(feats.timerLeft || 0),
    phase: feats.timerPhase || '',
  });
  function drawTimer() {
    const t = timerState();
    const secs = t.end ? Math.max(0, (t.end - Date.now()) / 1000) : t.left;
    const total = t.total || (t.end ? secs : 0);
    const m = Math.floor(secs / 60);
    const s = Math.floor(secs % 60);
    $('#d-timer').textContent = `${pad(m)}:${pad(s)}`;
    $('#d-tring').style.setProperty('--p', total ? Math.min(1, 1 - secs / total).toFixed(3) + 'turn' : '0turn');
    // the reference's bar has no timer in it, so the widget is there only while one is running
    const live = !!t.end || (t.left > 0 && t.phase !== 'done');
    $('#w-timer').hidden = !live;
    $('#w-timer').classList.toggle('on', !!t.end);
    // (3.6.4) the round button beside the clock is the timer's own start and stop, and it says
    // which one it will do: two bars while it runs, a triangle while it is waiting
    const b = $('#t-timer');
    if (b) {
      b.classList.toggle('on', !!t.end);
      const icon = b.firstElementChild;
      if (icon) icon.innerHTML = t.end ? '<path d="M9.4 6.6v10.8M14.6 6.6v10.8"/>' : '<path d="M9 6.4 17.4 12 9 17.6Z"/>';
    }
  }
  // (3.6.4) the reference's "+": five more minutes on the countdown, running or waiting
  function timerAdd() {
    const t = timerState();
    const step = 5 * 60;
    const running = !!t.end;
    const left = (running ? Math.max(0, Math.round((t.end - Date.now()) / 1000)) : t.left) + step;
    const total = Math.max(Number(t.total) || 0, left);
    const end = running ? Date.now() + left * 1000 : 0;
    window.dock.setFeatures({ timerTotal: total, timerLeft: left, timerEnd: end });
    feats.timerTotal = total;
    feats.timerLeft = left;
    feats.timerEnd = end;
    drawTimer();
  }
  function timerToggle() {
    const t = timerState();
    if (t.end) {
      // running: pause where it is, and the island pauses with it
      const left = Math.max(0, Math.round((t.end - Date.now()) / 1000));
      window.dock.setFeatures({ timerEnd: 0, timerLeft: left });
      feats.timerEnd = 0;
      feats.timerLeft = left;
    } else {
      const left = t.left > 0 ? t.left : (Number(feats.focusMin) || 25) * 60;
      const total = t.total > 0 ? t.total : left;
      const end = Date.now() + left * 1000;
      window.dock.setFeatures({ timerTotal: total, timerLeft: left, timerEnd: end });
      feats.timerTotal = total;
      feats.timerLeft = left;
      feats.timerEnd = end;
    }
    drawTimer();
  }

  // ---------------- the app tiles ----------------
  // (3.6.7) Folders. One tile can hold several apps: drop a tile on another and hold it there for
  // a moment and the two become a folder; drop a tile on a folder and it goes inside; the folder
  // opens as a grid over the bar where it can be renamed and its apps dragged back out. The list
  // lives in the app's own features (dockFolders), so it survives a restart like the tile order.
  let folders = [];
  const FKEY = (id) => `f:${id}`;
  const folderOf = (appId) => folders.find((f) => f.apps.includes(appId));
  function loadFolders() {
    try {
      const raw = feats.dockFolders || '';
      const list = raw ? JSON.parse(raw) : [];
      folders = Array.isArray(list)
        ? list
            .filter((f) => f && typeof f.id === 'string' && Array.isArray(f.apps))
            .map((f) => ({ id: f.id, name: String(f.name || ''), apps: f.apps.filter((x) => typeof x === 'string') }))
        : [];
    } catch {
      folders = [];
    }
  }
  function saveFolders() {
    const s = JSON.stringify(folders.map((f) => ({ id: f.id, name: f.name || '', apps: f.apps })));
    feats.dockFolders = s;
    try {
      window.dock.setFeatures({ dockFolders: s });
    } catch {}
  }
  function saveOrder() {
    feats.dockOrder = order.join(',');
    try {
      window.dock.setFeatures({ dockOrder: feats.dockOrder });
    } catch {}
  }
  const newFolderId = () => 'f' + Date.now().toString(36) + Math.floor(Math.random() * 1296).toString(36);
  const folderName = (f) => (f.name && f.name.trim()) || 'مجلد';
  const folderApps = (f) => f.apps.map((id) => pinned.find((a) => a.id === id) || { id, name: id, icon: '' });
  // the order the tiles are in right now, as the page draws them
  const currentKeys = () => [...document.querySelectorAll('#tiles .tile')].map((x) => x.dataset.key || x.dataset.id);

  function createFolder(targetId, sourceId) {
    if (targetId === sourceId) return null;
    const f = { id: newFolderId(), name: '', apps: [targetId, sourceId] };
    folders.push(f);
    const keys = order.length ? order.slice() : currentKeys();
    const at = keys.indexOf(targetId);
    const rest = keys.filter((k) => k !== targetId && k !== sourceId && !f.apps.includes(k));
    rest.splice(at < 0 ? rest.length : at, 0, FKEY(f.id));
    order = rest;
    saveFolders();
    saveOrder();
    renderTiles();
    return f;
  }
  function addToFolder(f, appId) {
    if (f.apps.includes(appId)) return;
    // an app can only be in one folder: take it out of the one it was in
    for (const other of folders) {
      if (other !== f) other.apps = other.apps.filter((x) => x !== appId);
    }
    f.apps.push(appId);
    order = order.filter((k) => k !== appId);
    if (!order.includes(FKEY(f.id))) order.push(FKEY(f.id));
    saveFolders();
    saveOrder();
    renderTiles();
  }
  function removeFromFolder(f, appId) {
    if (!f) return;
    const at = f.apps.indexOf(appId);
    if (at < 0) return;
    f.apps.splice(at, 1);
    // back to the bar, just after its folder
    const keys = order.length ? order.slice() : currentKeys();
    const pos = keys.indexOf(FKEY(f.id));
    const rest = keys.filter((k) => k !== appId);
    rest.splice(pos < 0 ? rest.length : pos + 1, 0, appId);
    order = rest;
    if (!f.apps.length) {
      // an empty folder goes away by itself
      folders = folders.filter((x) => x !== f);
      order = order.filter((k) => k !== FKEY(f.id));
      if (openFolderRef === f) closeFolder();
    }
    saveFolders();
    saveOrder();
    renderTiles();
  }

  const shownApps = () => {
    const mode = feats.dockApps || 'openFirst';
    const inFolder = new Set(folders.flatMap((f) => f.apps));
    let list = pinned.filter((a) => !inFolder.has(a.id));
    if (order.length) {
      const rank = (a) => {
        const i = order.indexOf(a.id);
        return i < 0 ? 999 : i;
      };
      list.sort((a, b) => rank(a) - rank(b));
    }
    if (mode === 'open') list = list.filter((a) => running.has(a.id));
    else if (mode === 'openFirst') {
      list = [...list.filter((a) => running.has(a.id)), ...list.filter((a) => !running.has(a.id))];
    }
    return list.slice(0, 12);
  };

  function appTile(a) {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'tile';
    b.dataset.id = a.id;
    b.dataset.key = a.id;
    b.draggable = true;
    b.title = a.name + (running.has(a.id) ? ' · مفتوح' : '');
    if (a.icon) {
      const img = document.createElement('img');
      img.src = a.icon;
      img.alt = '';
      img.draggable = false;
      b.append(img);
    } else {
      const s = document.createElement('span');
      s.className = 'letter';
      s.textContent = (a.name || '?').trim().charAt(0);
      b.append(s);
    }
    if (running.has(a.id)) {
      const d = document.createElement('span');
      d.className = 'dot';
      b.append(d);
    }
    // (3.6.6) resting on a tile shows the app's windows; a short wait, so passing over the bar
    // does not open one popup after another. Leaving a tile only arms a grace period: opening
    // the popup makes the app give the window more room, which moves the bar under the pointer,
    // so a mouseleave on its own is not proof that he left - it used to open, close and reopen.
    b.addEventListener('mouseenter', () => {
      hoverTile = b;
      clearTimeout(prevTimer);
      clearTimeout(prevHide);
      armAutoHide();
      prevTimer = setTimeout(() => {
        // one panel at a time: the options panel gives its room to the preview
        closeOpts();
        if (document.body.contains(b) && (hoverTile === b || hoverTile === null)) openPrev(a, b);
      }, 260);
    });
    b.addEventListener('mouseleave', () => {
      if (hoverTile === b) hoverTile = null;
      clearTimeout(prevTimer);
      clearTimeout(prevHide);
      // the pointer may already be inside the popup this tile just opened: that is not leaving
      prevHide = setTimeout(keepOrClose, GRACE);
    });
    b.addEventListener('click', () => window.dock.tell('apps-launch', a.id));
    b.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      window.dock.tell('apps-launch', a.id, true);
    });
    return b;
  }

  // (3.6.7) a folder tile: a small stack of the first three icons in it, and a count
  function folderTile(f) {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'tile folder';
    b.dataset.folder = f.id;
    b.dataset.key = FKEY(f.id);
    b.draggable = true;
    b.title = `${folderName(f)} · ${f.apps.length}`;
    const stack = document.createElement('span');
    stack.className = 'fstack';
    for (const a of folderApps(f).slice(0, 3)) {
      if (a.icon) {
        const im = document.createElement('img');
        im.src = a.icon;
        im.alt = '';
        im.draggable = false;
        stack.append(im);
      } else {
        const s = document.createElement('span');
        s.className = 'mini';
        s.textContent = (a.name || '?').trim().charAt(0);
        stack.append(s);
      }
    }
    b.append(stack);
    b.addEventListener('mouseenter', () => {
      hoverTile = b;
      clearTimeout(prevTimer);
      clearTimeout(prevHide);
      armAutoHide();
    });
    b.addEventListener('mouseleave', () => {
      if (hoverTile === b) hoverTile = null;
      clearTimeout(prevHide);
      prevHide = setTimeout(keepOrClose, GRACE);
    });
    b.addEventListener('click', () => openFolder(f));
    return b;
  }

  function renderTiles() {
    const box = $('#tiles');
    box.textContent = '';
    const inFolder = new Set(folders.flatMap((f) => f.apps));
    const items = [];
    for (const a of shownApps()) if (!inFolder.has(a.id)) items.push({ key: a.id, a });
    for (const f of folders) if (f.apps.length) items.push({ key: FKEY(f.id), f });
    if (order.length) {
      const rank = (k) => {
        const i = order.indexOf(k);
        return i < 0 ? 999 : i;
      };
      items.sort((x, y) => rank(x.key) - rank(y.key));
    }
    for (const it of items) box.append(it.f ? folderTile(it.f) : appTile(it.a));
    wireDrag();
    alignGlass();
    fitTiles();
    // once the font has settled the widths are final: fit again, so no tile is left half cut
    setTimeout(fitTiles, 60);
  }
  // (3.6.5) the bar must always fit the screen: tiles that do not fit are not drawn, and the grid
  // button at the end of the pill opens the full list where every one of them lives
  function fitTiles() {
    const box = $('#tiles');
    if (!box) return;
    const kids = [...box.children];
    for (const k of kids) k.style.display = '';
    for (let i = kids.length - 1; i >= 0; i--) {
      if (box.scrollWidth <= box.clientWidth + 1) break;
      kids[i].style.display = 'none';
    }
  }

  // (3.6.7) drag and drop: a drop on a tile reorders, a drop on a tile he has rested on for a
  // moment makes a folder of the two, and a drop on a folder puts the app inside it
  function wireDrag() {
    let from = null;
    let holdTimer = 0;
    let holdOn = null;
    const clearHold = () => {
      clearTimeout(holdTimer);
      if (holdOn) holdOn.classList.remove('folder-target');
      holdOn = null;
    };
    for (const t of document.querySelectorAll('#tiles .tile')) {
      t.addEventListener('dragstart', (e) => {
        from = t;
        t.classList.add('drag');
        e.dataTransfer.effectAllowed = 'move';
        try {
          e.dataTransfer.setData('text/plain', t.dataset.id || t.dataset.folder || '');
        } catch {}
      });
      t.addEventListener('dragend', () => {
        t.classList.remove('drag');
        clearHold();
        for (const o of document.querySelectorAll('.tile.over, .tile.folder-target')) o.classList.remove('over', 'folder-target');
      });
      t.addEventListener('dragover', (e) => {
        e.preventDefault();
        if (t === from) return;
        t.classList.add('over');
        // resting on another app tile for a moment offers to make a folder
        if (!holdOn && from && from.dataset.id && t.dataset.id) {
          holdOn = t;
          holdTimer = setTimeout(() => {
            if (holdOn === t) t.classList.add('folder-target');
          }, 620);
        }
      });
      t.addEventListener('dragleave', () => {
        t.classList.remove('over');
        if (holdOn === t) clearHold();
      });
      t.addEventListener('drop', (e) => {
        e.preventDefault();
        const folderTarget = t.classList.contains('folder-target');
        t.classList.remove('over', 'folder-target');
        clearHold();
        if (!from || from === t) return;
        // a tile dropped on a folder goes inside it
        if (t.dataset.folder) {
          const f = folders.find((x) => x.id === t.dataset.folder);
          if (f && from.dataset.id) addToFolder(f, from.dataset.id);
          return;
        }
        // one app tile rested on another: a folder of the two
        if (folderTarget && from.dataset.id && t.dataset.id) {
          createFolder(t.dataset.id, from.dataset.id);
          return;
        }
        // otherwise: the tile moves to where it was dropped
        const keys = currentKeys();
        const a = keys.indexOf(from.dataset.key || from.dataset.id);
        const b = keys.indexOf(t.dataset.key || t.dataset.id);
        if (a < 0 || b < 0) return;
        keys.splice(b, 0, keys.splice(a, 1)[0]);
        order = keys;
        saveOrder();
        renderTiles();
      });
    }
  }
  async function loadApps() {
    try {
      const [list, open] = await Promise.all([ask('apps-list'), ask('apps-running')]);
      pinned = Array.isArray(list) ? list : [];
      running = new Set(Array.isArray(open) ? open : []);
      renderTiles();
    } catch {}
  }
  async function loadRunning() {
    try {
      const open = await ask('apps-running');
      const next = new Set(Array.isArray(open) ? open : []);
      const same = next.size === running.size && [...next].every((x) => running.has(x));
      if (!same) {
        running = next;
        renderTiles();
      }
    } catch {}
  }

  // ---------------- the tray ----------------
  async function loadNet() {
    try {
      const n = await ask('net-get');
      const ok = !!(n && n.internet);
      $('#t-net').classList.toggle('off', !ok);
      $('#t-net').title = ok ? 'متصل' : 'مفيش اتصال';
    } catch {}
  }

  // the battery and the speaker, from the app's own reading - the same numbers the island shows
  function paintStatus(s) {
    if (!s) return;
    const pct = Number(s.battery);
    const batt = $('#d-batt');
    if (Number.isFinite(pct) && pct >= 0) {
      $('#d-batt-pct').textContent = `${Math.round(pct)}%`;
      // the fill inside the outline is the level, capped so it never leaves the shell
      const fill = $('#d-batt-fill');
      fill.style.width = `${Math.max(1, Math.min(100, pct)) * 0.16}px`;
      batt.classList.toggle('low', pct <= 20 && !s.charging);
      batt.classList.toggle('charging', !!s.charging);
      batt.title = `${Math.round(pct)}%${s.charging ? ' · على الشاحن' : ''}`;
    } else {
      // a desktop with no battery: no number to invent, so none is shown
      $('#d-batt-pct').textContent = '';
      $('#d-batt-fill').style.width = '0px';
      batt.title = 'مفيش بطارية';
    }
    const muted = !!s.muted || Number(s.volume) === 0;
    $('#t-vol').classList.toggle('mute', muted);
    const vol = Number(s.volume);
    $('#t-vol').title = muted ? 'الصوت مكتوم · اضغط تشغّل' : `الصوت ${Math.round((Number.isFinite(vol) ? vol : 1) * 100)}% · اضغط تكتم`;
  }
  async function loadStatus() {
    try {
      paintStatus(await ask('dock-status'));
    } catch {}
  }

  on('#t-set', 'click', openAllApps);
  // (3.6.4) the tray's Downloads opens the folder Windows knows, and only shows while there is
  // something in it to look at; the bin opens the recycle bin itself
  on('#t-dl', 'click', async () => {
    try {
      await window.dock.call('dock-downloads');
    } catch {}
  });
  on('#t-trash', 'click', async () => {
    try {
      await window.dock.call('dock-trash');
    } catch {}
  });
  async function loadDownloads() {
    try {
      const d = await ask('dl-snapshot');
      const items = Array.isArray(d?.items) ? d.items : [];
      const live = items.filter((x) => ['downloading', 'processing', 'queued', 'paused'].includes(String(x.status)));
      const btn = $('#t-dl');
      if (btn) {
        btn.hidden = live.length === 0;
        if (live.length) btn.title = `التنزيلات · ${live.length} شغال`;
      }
    } catch {}
  }
  // the rocket: the island's own quick actions (mute, focus, prayer, settings) live in its panel
  on('#t-quick', 'click', () => window.dock.call('dock-island'));
  // the connection: the same panel, where the network view is
  on('#t-net', 'click', () => window.dock.call('dock-island'));
  // the speaker: mute and back, the device's own volume, no second control to keep in step
  on('#t-vol', 'click', async () => {
    try {
      paintStatus(await ask('dock-mute'));
    } catch {}
  });
  // the chevron: out of the way now, back with Ctrl+Alt+D
  on('#t-hide', 'click', () => window.dock.tell('dock-hide'));

  // ---------------- the preview popup ----------------
  // (3.6.0) Resting on a tile asks the app for that app's own windows, with a picture of each, and
  // shows them above the bar with the three actions under them. The popup is drawn inside the
  // dock's window, so the app gives the window the room above the bar while it is open.
  const prev = $('#prev');
  let prevApp = null;
  let prevTimer = 0;
  let prevHide = 0;
  const PEEK = 232;

  // (3.6.6) The hover state is the pointer's, not the window's. Giving the popup its room resizes
  // the dock's window, which moves the bar under the pointer and fires mouseleave even though he
  // never moved. So: track the pointer, look at what is really under it before closing anything,
  // and give leaving a grace period so moving between two tiles never strobes.
  const pointer = { x: -1, y: -1 };
  document.addEventListener(
    'pointermove',
    (e) => {
      pointer.x = e.clientX;
      pointer.y = e.clientY;
    },
    { passive: true }
  );
  function underPointer() {
    if (pointer.x < 0 || pointer.y < 0) return 'unknown';
    const el = document.elementFromPoint(pointer.x, pointer.y);
    if (!el) return 'none';
    if (prev.contains(el)) return 'prev';
    if (el.closest && el.closest('.tile')) return 'tile';
    if (el.closest && el.closest('#dock')) return 'bar';
    return 'other';
  }
  // close only when the pointer is on none of ours; anything else keeps the popup where it is
  function keepOrClose() {
    if (prev.hidden) return;
    const u = underPointer();
    if (u === 'prev' || u === 'tile' || u === 'bar' || u === 'unknown') {
      // still on something of ours: look again in a moment, in case it leaves without an event
      prevHide = setTimeout(keepOrClose, GRACE);
      return;
    }
    closePrev();
  }

  async function openPrev(a, tile) {
    if (!a) return;
    // the room first: the popup lives inside the dock's window, which is only as tall as the bar
    try {
      await window.dock.call('dock-peek', { on: true, h: PEEK });
    } catch {}
    let list = [];
    try {
      list = (await window.dock.call('apps-windows', a.id)) || [];
    } catch {}
    prevApp = a;
    $('#prev-name').textContent = a.name || '';
    $('#prev-count').textContent = list.length ? (list.length === 1 ? 'نافذة واحدة' : `${list.length} نوافذ`) : 'مقفول';
    const box = $('#prev-list');
    box.textContent = '';
    for (const w of list) {
      // a div, not a button: a button lays its own content out and clipped the title strip
      const b = document.createElement('div');
      b.className = 'win';
      b.setAttribute('role', 'button');
      b.tabIndex = 0;
      b.title = w.title || '';
      if (w.thumb) {
        const img = document.createElement('img');
        img.className = 'shot';
        img.src = w.thumb;
        img.alt = '';
        b.append(img);
      } else {
        // the window would not draw itself (a game, DRM video, a minimised one): the app's own
        // icon when Windows gave us one, its first letter otherwise - never a picture we made up
        const d = document.createElement('div');
        d.className = 'no-shot';
        if (a.icon) {
          const ic = document.createElement('img');
          ic.src = a.icon;
          ic.alt = '';
          d.append(ic);
        } else {
          const sp = document.createElement('span');
          sp.textContent = (a.name || '?').trim().charAt(0);
          d.append(sp);
        }
        b.append(d);
      }
      const cap = document.createElement('span');
      cap.className = 'cap';
      cap.textContent = w.title || a.name || '';
      b.append(cap);
      b.addEventListener('click', () => act('focus', a, w.h));
      box.append(b);
    }
    // the popup is as wide as the windows it holds (a card is 148 px and 8 px apart, 24 px of padding)
    const want = Math.max(340, Math.min(760, list.length * 156 + 24));
    prev.style.width = `${want}px`;
    prev.hidden = false;
    // centred over the tile it belongs to, and kept inside the window
    const r = tile.getBoundingClientRect();
    const pw = prev.offsetWidth || 360;
    const mid = r.left + r.width / 2;
    const left = Math.min(Math.max(8, mid - pw / 2), Math.max(8, window.innerWidth - pw - 8));
    prev.style.left = `${left}px`;
    // the real height may differ from the guess: ask for the room it actually needs
    const need = prev.offsetHeight + 18;
    if (Math.abs(need - PEEK) > 8) {
      try {
        await window.dock.call('dock-peek', { on: true, h: need });
      } catch {}
    }
  }

  function closePrev() {
    if (prev.hidden) return;
    prev.hidden = true;
    prevApp = null;
    // the pointer may still be where the popup was (Escape, or the bar going away): forget it, or
    // the bar would think he is still on something of ours and never count down again
    overPrev = false;
    try {
      window.dock.call('dock-peek', { on: false });
    } catch {}
  }

  // ---------------- (3.6.4) every app: the grid button's own sheet ----------------
  // The app's own catalog, the same list the island's Apps tab shows. A click launches it, the
  // sheet closes, and the room it took goes back to the window.
  const allBox = $('#allapps');
  const allList = $('#all-list');
  let allOpen = false;
  async function openAllApps() {
    if (allOpen) {
      closeAll();
      return;
    }
    closePrev();
    closeOpts();
    allOpen = true;
    allBox.hidden = false;
    allList.textContent = '';
    try {
      await window.dock.call('dock-peek', { on: true, h: 300 });
    } catch {}
    let list = [];
    try {
      list = (await ask('apps-all')) || [];
    } catch {}
    if (!Array.isArray(list)) list = [];
    list.sort((a, b) => String(a.name || '').localeCompare(String(b.name || ''), 'ar'));
    for (const a of list.slice(0, 240)) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'all-item';
      b.title = a.name || '';
      if (a.icon) {
        const im = document.createElement('img');
        im.src = a.icon;
        im.alt = '';
        b.append(im);
      } else {
        const s = document.createElement('span');
        s.className = 'letter';
        s.textContent = (a.name || '?').trim().charAt(0);
        b.append(s);
      }
      const nm = document.createElement('span');
      nm.textContent = a.name || '';
      b.append(nm);
      b.addEventListener('click', () => {
        window.dock.tell('apps-launch', a.id);
        closeAll();
      });
      allList.append(b);
    }
    $('#all-count').textContent = list.length ? `${list.length}` : 'مفيش قائمة';
  }
  function closeAll() {
    if (!allOpen) return;
    allOpen = false;
    allBox.hidden = true;
    overPrev = false;
    try {
      window.dock.call('dock-peek', { on: false });
    } catch {}
  }

  // ---------------- (3.6.7) a folder's own grid ----------------
  // It opens over the bar like the full app list: every app inside it, the name editable at the
  // top, a × on each app, and dragging one out onto the bar takes it out of the folder.
  const folderSheet = $('#foldersheet');
  const folderList = $('#folder-list');
  const folderNameInput = $('#folder-name');
  let openFolderRef = null;
  let dragFromFolder = false;
  function openFolder(f) {
    if (!f) return;
    closePrev();
    closeOpts();
    closeAll();
    openFolderRef = f;
    folderSheet.hidden = false;
    folderNameInput.value = f.name || '';
    renderFolderSheet();
    try {
      window.dock.call('dock-peek', { on: true, h: 260 });
    } catch {}
  }
  function renderFolderSheet() {
    const f = openFolderRef;
    if (!f) return;
    folderList.textContent = '';
    const apps = folderApps(f);
    $('#folder-count').textContent = `${apps.length}`;
    for (const a of apps) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'all-item';
      b.draggable = true;
      b.dataset.app = a.id;
      b.title = a.name || '';
      if (a.icon) {
        const im = document.createElement('img');
        im.src = a.icon;
        im.alt = '';
        im.draggable = false;
        b.append(im);
      } else {
        const s = document.createElement('span');
        s.className = 'letter';
        s.textContent = (a.name || '?').trim().charAt(0);
        b.append(s);
      }
      const nm = document.createElement('span');
      nm.textContent = a.name || '';
      b.append(nm);
      const x = document.createElement('span');
      x.className = 'fx';
      x.textContent = '×';
      x.title = 'شيله من المجلد';
      x.addEventListener('click', (e) => {
        e.stopPropagation();
        removeFromFolder(openFolderRef, a.id);
        renderFolderSheet();
      });
      b.append(x);
      b.addEventListener('dragstart', (e) => {
        dragFromFolder = true;
        try {
          e.dataTransfer.setData('text/plain', a.id);
          e.dataTransfer.effectAllowed = 'move';
        } catch {}
      });
      b.addEventListener('dragend', () => {
        dragFromFolder = false;
      });
      b.addEventListener('click', () => {
        window.dock.tell('apps-launch', a.id);
        closeFolder();
      });
      folderList.append(b);
    }
  }
  function closeFolder() {
    if (folderSheet.hidden) return;
    folderSheet.hidden = true;
    openFolderRef = null;
    overPrev = false;
    try {
      window.dock.call('dock-peek', { on: false });
    } catch {}
  }
  if (folderNameInput) {
    folderNameInput.addEventListener('input', () => {
      const f = openFolderRef;
      if (!f) return;
      f.name = folderNameInput.value.slice(0, 24);
      saveFolders();
      renderTiles();
    });
    folderNameInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') folderNameInput.blur();
    });
  }
  // dragging an app out of the folder and letting go on the bar takes it out
  const barDrop = $('#bar');
  if (barDrop) {
    barDrop.addEventListener('dragover', (e) => {
      if (dragFromFolder) e.preventDefault();
    });
    barDrop.addEventListener('drop', (e) => {
      if (!dragFromFolder) return;
      e.preventDefault();
      const id = (e.dataTransfer && e.dataTransfer.getData('text/plain')) || '';
      if (id && openFolderRef) removeFromFolder(openFolderRef, id);
      dragFromFolder = false;
    });
  }

  function act(what, a, h) {
    if (!a) return;
    if (what === 'pin') {
      // a tile in the dock is pinned already, so "تثبيت" puts it first - the one place it can go
      order = [a.id, ...order.filter((x) => x !== a.id)];
      feats.dockOrder = order.join(',');
      window.dock.setFeatures({ dockOrder: feats.dockOrder });
      renderTiles();
    } else {
      window.dock.call('apps-window', a.id, h || 0, what);
    }
    closePrev();
  }

  prev.addEventListener('mouseenter', () => {
    clearTimeout(prevHide);
    armAutoHide();
  });
  prev.addEventListener('mouseleave', () => {
    clearTimeout(prevHide);
    prevHide = setTimeout(keepOrClose, GRACE);
  });
  prev.addEventListener('click', (e) => {
    const b = e.target.closest('[data-act]');
    if (b) act(b.dataset.act, prevApp, 0);
  });

  // ---------------- «خيارات الرصيف» ----------------
  // (3.6.0) Right-click the bar and the panel opens above it. Every control writes the app's own
  // setting through features-set, so the Settings window shows the same thing a moment later.
  const opts = $('#opts');
  const WIDGETS = ['clock', 'prayer', 'weather', 'timer'];

  function widgetList() {
    return String(feats.dockWidgets ?? WIDGETS.join(',')).split(',').filter(Boolean);
  }

  function paintOpts() {
    $('#o-hide').setAttribute('aria-checked', String(feats.dockAutoHide !== false));
    const rows = feats.dockRows === '2' ? '2' : '1';
    for (const b of $('#o-rows').children) b.classList.toggle('on', b.dataset.v === rows);
    const size = ['sm', 'md', 'lg'].includes(feats.dockSize) ? feats.dockSize : 'md';
    for (const b of $('#o-size').children) b.classList.toggle('on', b.dataset.v === size);
    const alpha = Math.round(Math.min(1, Math.max(0.35, Number(feats.dockAlpha ?? 1))) * 100);
    $('#o-alpha').value = String(alpha);
    const on = widgetList();
    for (const b of $('#o-widgets').children) b.classList.toggle('on', on.includes(b.dataset.w));
  }

  function applyLook() {
    document.body.classList.toggle('rows2', feats.dockRows === '2');
    const alpha = Math.min(1, Math.max(0.35, Number(feats.dockAlpha ?? 1)));
    document.body.style.setProperty('--alpha', String(alpha));
    const on = widgetList();
    document.body.classList.toggle('no-clock', !on.includes('clock'));
    document.body.classList.toggle('no-prayer', !on.includes('prayer'));
    document.body.classList.toggle('no-wx', !on.includes('weather'));
    if (!on.includes('timer')) $('#w-timer').hidden = true;
  }

  function setOpt(patch) {
    Object.assign(feats, patch);
    window.dock.setFeatures(patch);
    applyLook();
    paintOpts();
    alignGlass();
  }

  async function openOpts() {
    closePrev();
    try {
      await window.dock.call('dock-peek', { on: true, h: 300 });
    } catch {}
    paintOpts();
    opts.hidden = false;
  }
  function closeOpts() {
    if (opts.hidden) return;
    opts.hidden = true;
    try {
      window.dock.call('dock-peek', { on: false });
    } catch {}
  }

  $('#o-hide').addEventListener('click', () => setOpt({ dockAutoHide: feats.dockAutoHide === false }));
  $('#o-rows').addEventListener('click', (e) => {
    const b = e.target.closest('[data-v]');
    if (b) setOpt({ dockRows: b.dataset.v });
  });
  $('#o-size').addEventListener('click', (e) => {
    const b = e.target.closest('[data-v]');
    if (b) setOpt({ dockSize: b.dataset.v });
  });
  $('#o-alpha').addEventListener('input', (e) => setOpt({ dockAlpha: Number(e.target.value) / 100 }));
  $('#o-widgets').addEventListener('click', (e) => {
    const b = e.target.closest('[data-w]');
    if (!b) return;
    const now = widgetList();
    const next = now.includes(b.dataset.w) ? now.filter((w) => w !== b.dataset.w) : [...now, b.dataset.w];
    // the same order every time, so the bar never reshuffles itself
    setOpt({ dockWidgets: WIDGETS.filter((w) => next.includes(w)).join(',') });
  });

  // the bar's own right-click: the panel, not the page's menu
  $('#dock').addEventListener('contextmenu', (e) => {
    e.preventDefault();
    if (opts.hidden) openOpts();
    else closeOpts();
  });
  document.addEventListener('mousedown', (e) => {
    if (!opts.hidden && !opts.contains(e.target) && !$('#dock').contains(e.target)) closeOpts();
    if (!allBox.hidden && !allBox.contains(e.target) && !$('#dock').contains(e.target)) closeAll();
    if (!folderSheet.hidden && !folderSheet.contains(e.target) && !$('#dock').contains(e.target)) closeFolder();
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      closeOpts();
      closePrev();
      closeAll();
      closeFolder();
    }
  });

  // ---------------- auto-hide ----------------
  // (3.6.4) The bar counts down only while the pointer is over nothing of ours. Over the bar, over
  // the preview popup, or over the options panel it never fires, and every move over either one
  // resets the wait - the bar used to vanish under his cursor on the way to a tile or a popup.
  const hovering = () => overBar || overPrev || overOpts || !prev.hidden || !allBox.hidden || !folderSheet.hidden;
  function armAutoHide() {
    clearTimeout(hideTimer);
  }
  function scheduleHide() {
    clearTimeout(hideTimer);
    if (feats.dockAutoHide === false) return;
    // it keeps looking while he is still on something of ours, so the wait starts for real once
    // the pointer has left both the bar and whatever it opened
    hideTimer = setTimeout(function tick() {
      if (hovering()) {
        hideTimer = setTimeout(tick, 1200);
        return;
      }
      window.dock.tell('dock-hide');
    }, 2500);
  }
  const dockEl = $('#dock');
  for (const el of [dockEl, prev, opts]) {
    if (!el) continue;
    el.addEventListener('pointerenter', () => {
      overBar = el === dockEl;
      overPrev = el === prev;
      overOpts = el === opts;
      armAutoHide();
    });
    el.addEventListener('pointermove', armAutoHide);
    el.addEventListener('pointerleave', () => {
      // clear only the one that was left: clearing them all would forget a popup the pointer
      // stepped into without the browser ever firing its own enter first
      if (el === dockEl) overBar = false;
      else if (el === prev) overPrev = false;
      else if (el === opts) overOpts = false;
      scheduleHide();
    });
  }
  // the popup closed (or the panel did): start the countdown again if he has walked away
  let prevWasOpen = false;
  let optsWasOpen = false;
  setInterval(() => {
    const p = !prev.hidden;
    const o = !opts.hidden;
    if ((prevWasOpen && !p) || (optsWasOpen && !o)) scheduleHide();
    prevWasOpen = p;
    optsWasOpen = o;
  }, 300);
  // the dock went away (or lost its popup's room): the popup goes with it
  listen('dock-layout', (d) => {
    if (d && !d.peek) {
      // the window shrinking back is not the pointer leaving: only close what he is not on
      const u = underPointer();
      if (u !== 'prev' && u !== 'tile' && u !== 'bar') closePrev();
      closeAll();
    }
  });

  listen('features', (f) => {
    if (!f) return;
    feats = f;
    loadFolders();
    drawTimer();
    document.body.dataset.theme = f.theme || 'original';
    applyLook();
    if (!opts.hidden) paintOpts();
    // a folder renamed or emptied on another surface still shows right here
    if (openFolderRef) renderFolderSheet();
    renderTiles();
  });
  listen('backdrop', drawFrame);
  window.addEventListener('resize', alignGlass);

  // ---------------- the app tells us where we are ----------------
  listen('dock-layout', (d) => {
    if (!d) return;
    document.body.classList.toggle('island', d.edge === 'island');
    document.body.classList.toggle('bottom', d.edge !== 'island');
    if (d.size) {
      feats.dockSize = d.size;
      document.body.classList.toggle('sm', d.size === 'sm');
      document.body.classList.toggle('lg', d.size === 'lg');
      document.body.classList.toggle('md', d.size !== 'sm' && d.size !== 'lg');
    }
  });

  // ---------------- start ----------------
  (async () => {
    // (3.6.1) the clock is the app's own time and needs no bridge: it is painted first, so a bar
    // whose bridge is missing or slow still shows the time instead of going blank
    tickClock();
    setInterval(tickClock, 5000);
    // (3.6.1) the app's log carries these lines: a bar that looks wrong can be read, not guessed at
    console.log(`[dock] bridge ${window.dock ? 'ok' : 'MISSING'} · page ${location.href}`);
    try {
      feats = (await ask('features-get')) || {};
    } catch {}
    console.log(`[dock] features keys ${Object.keys(feats).length} · theme ${feats.theme || 'original'} · size ${feats.dockSize || 'md'}`);
    order = String(feats.dockOrder || '').split(',').filter(Boolean);
    document.body.classList.toggle('sm', feats.dockSize === 'sm');
    document.body.classList.toggle('lg', feats.dockSize === 'lg');
    document.body.classList.toggle('md', feats.dockSize !== 'sm' && feats.dockSize !== 'lg');
    document.body.classList.toggle('island', feats.dockEdge === 'island');
    document.body.classList.toggle('bottom', feats.dockEdge !== 'island');
    document.body.dataset.theme = feats.theme || 'original';
    applyLook();
    // a theme with no glass, or the performance switches: a solid surface, no capture needed
    const solid = feats.noBlur === true || feats.noAnimations === true || feats.glassFreeze === true;
    document.body.classList.toggle('no-glass', solid);
    if (solid) document.body.classList.remove('has-glass');
    drawTimer();
    loadFolders();
    await Promise.all([loadPrayer(), loadWeather(), loadApps(), loadNet(), loadStatus(), loadDownloads()]);
    console.log(`[dock] painted · tiles ${document.querySelectorAll('#tiles .tile').length} · prayer ${$('#d-pr-left') ? $('#d-pr-left').textContent : '-'} · clock ${$('#d-time') ? $('#d-time').textContent : '-'}`);
    window.dock.tell('dock-ready');

    setInterval(tickClock, 5000);
    setInterval(drawPrayer, 1000);
    setInterval(drawTimer, 1000);
    setInterval(loadRunning, 5000);
    setInterval(loadNet, 30000);
    setInterval(loadDownloads, 20000);
    setInterval(loadStatus, 30000);
    setInterval(loadWeather, 10 * 60e3);
    setInterval(loadPrayer, 60e3);
    setInterval(async () => {
      try {
        feats = (await window.dock.call('features-get')) || feats;
      } catch {}
    }, 60e3);
  })();

  $('#w-timer').addEventListener('click', timerToggle);
  // (3.6.4) the pause button in the widgets pill, and the "+" beside the countdown
  on('#t-timer', 'click', timerToggle);
  on('#t-add', 'click', (e) => {
    e.stopPropagation();
    timerAdd();
  });
  $('#w-timer').addEventListener('contextmenu', (e) => {
    e.preventDefault();
    window.dock.setFeatures({ timerEnd: 0, timerLeft: 0, timerTotal: 0, timerPhase: '' });
    feats.timerEnd = 0;
    feats.timerLeft = 0;
    feats.timerTotal = 0;
    drawTimer();
  });
})();
