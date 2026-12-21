// (3.4.0) The dock's page. Three surfaces in one row: the widgets, his app tiles, and the tray.
// Everything it shows comes from the app's own channels, so the dock never invents a number:
// the clock and the next prayer are the island's own, the weather is the island's own, and the
// tiles are the same pinned apps with the same real icons the Apps tab shows.
(() => {
  const $ = (s) => document.querySelector(s);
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
  function dateText(d) {
    return new Intl.DateTimeFormat(LOC, { weekday: 'short', day: 'numeric', month: 'short' }).format(d);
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
    $('#d-ring').style.setProperty('--p', done.toFixed(3) + 'turn');
    // the name and its time on one line, the countdown under it: the reference's own split
    $('#d-pr-name').textContent = `${NAMES[next.k] || next.k} ${clockText(next.t)}`;
    const ms = next.t - now;
    const h = Math.floor(ms / 3600e3);
    const m = Math.floor((ms % 3600e3) / 60e3);
    $('#d-pr-left').textContent = h ? `بعد ${h}:${pad(m)}` : `بعد ${m} د`;
    $('#w-prayer').title = `${NAMES[next.k]} ${clockText(next.t)}`;
  }
  async function loadPrayer() {
    try {
      prayer = await window.dock.call('prayer-snapshot');
    } catch {}
    drawPrayer();
  }

  // ---------------- the weather ----------------
  async function loadWeather() {
    try {
      const s = await window.dock.call('system-snapshot');
      const w = s?.weather;
      if (w && typeof w.temp === 'number') {
        $('#w-wx').hidden = false;
        $('#d-wx').textContent = `${Math.round(w.temp)}°`;
        $('#d-wx-name').textContent = WMO(w.code) || 'الآن';
        $('#w-wx').title = `${Math.round(w.temp)}° · ${WMO(w.code) || ''}`.trim();
      } else {
        $('#w-wx').hidden = true;
      }
    } catch {}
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
    $('#w-timer').classList.toggle('on', !!t.end);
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
  const shownApps = () => {
    const mode = feats.dockApps || 'openFirst';
    let list = pinned.slice();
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
  function renderTiles() {
    const box = $('#tiles');
    box.textContent = '';
    for (const a of shownApps()) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'tile';
      b.dataset.id = a.id;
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
      b.addEventListener('click', () => window.dock.tell('apps-launch', a.id));
      b.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        window.dock.tell('apps-launch', a.id, true);
      });
      box.append(b);
    }
    wireDrag();
    alignGlass();
  }
  function wireDrag() {
    let from = null;
    for (const t of document.querySelectorAll('.tile')) {
      t.addEventListener('dragstart', (e) => {
        from = t;
        t.classList.add('drag');
        e.dataTransfer.effectAllowed = 'move';
      });
      t.addEventListener('dragend', () => {
        t.classList.remove('drag');
        for (const o of document.querySelectorAll('.tile.over')) o.classList.remove('over');
      });
      t.addEventListener('dragover', (e) => {
        e.preventDefault();
        if (t !== from) t.classList.add('over');
      });
      t.addEventListener('dragleave', () => t.classList.remove('over'));
      t.addEventListener('drop', (e) => {
        e.preventDefault();
        t.classList.remove('over');
        if (!from || from === t) return;
        const ids = [...document.querySelectorAll('.tile')].map((x) => x.dataset.id);
        const a = ids.indexOf(from.dataset.id);
        const b = ids.indexOf(t.dataset.id);
        if (a < 0 || b < 0) return;
        ids.splice(b, 0, ids.splice(a, 1)[0]);
        order = ids;
        feats.dockOrder = ids.join(',');
        window.dock.setFeatures({ dockOrder: feats.dockOrder });
        renderTiles();
      });
    }
  }
  async function loadApps() {
    try {
      const [list, open] = await Promise.all([window.dock.call('apps-list'), window.dock.call('apps-running')]);
      pinned = Array.isArray(list) ? list : [];
      running = new Set(Array.isArray(open) ? open : []);
      renderTiles();
    } catch {}
  }
  async function loadRunning() {
    try {
      const open = await window.dock.call('apps-running');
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
      const n = await window.dock.call('net-get');
      const ok = !!(n && n.internet);
      $('#t-net').classList.toggle('off', !ok);
      $('#t-net').title = ok ? 'متصل' : 'مفيش اتصال';
    } catch {}
  }
  $('#t-set').addEventListener('click', () => window.dock.tell('open-settings'));

  // ---------------- auto-hide ----------------
  function armAutoHide() {
    clearTimeout(hideTimer);
  }
  $('#dock').addEventListener('mouseenter', () => clearTimeout(hideTimer));
  $('#dock').addEventListener('mouseleave', () => {
    clearTimeout(hideTimer);
    if (feats.dockAutoHide !== false) hideTimer = setTimeout(() => window.dock.tell('dock-hide'), 2500);
  });

  window.dock.on('features', (f) => {
    if (!f) return;
    feats = f;
    drawTimer();
    document.body.dataset.theme = f.theme || 'original';
  });
  window.dock.on('backdrop', drawFrame);
  window.addEventListener('resize', alignGlass);

  // ---------------- the app tells us where we are ----------------
  window.dock.on('dock-layout', (d) => {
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
    try {
      feats = (await window.dock.call('features-get')) || {};
    } catch {}
    order = String(feats.dockOrder || '').split(',').filter(Boolean);
    document.body.classList.toggle('sm', feats.dockSize === 'sm');
    document.body.classList.toggle('lg', feats.dockSize === 'lg');
    document.body.classList.toggle('md', feats.dockSize !== 'sm' && feats.dockSize !== 'lg');
    document.body.classList.toggle('island', feats.dockEdge === 'island');
    document.body.classList.toggle('bottom', feats.dockEdge !== 'island');
    document.body.dataset.theme = feats.theme || 'original';
    // a theme with no glass, or the performance switches: a solid surface, no capture needed
    const solid = feats.noBlur === true || feats.noAnimations === true || feats.glassFreeze === true;
    document.body.classList.toggle('no-glass', solid);
    if (solid) document.body.classList.remove('has-glass');
    tickClock();
    drawTimer();
    await Promise.all([loadPrayer(), loadWeather(), loadApps(), loadNet()]);
    window.dock.tell('dock-ready');

    setInterval(tickClock, 5000);
    setInterval(drawPrayer, 1000);
    setInterval(drawTimer, 1000);
    setInterval(loadRunning, 5000);
    setInterval(loadNet, 30000);
    setInterval(loadWeather, 10 * 60e3);
    setInterval(loadPrayer, 60e3);
    setInterval(async () => {
      try {
        feats = (await window.dock.call('features-get')) || feats;
      } catch {}
    }, 60e3);
  })();

  $('#w-timer').addEventListener('click', timerToggle);
  $('#w-timer').addEventListener('contextmenu', (e) => {
    e.preventDefault();
    window.dock.setFeatures({ timerEnd: 0, timerLeft: 0, timerTotal: 0, timerPhase: '' });
    feats.timerEnd = 0;
    feats.timerLeft = 0;
    feats.timerTotal = 0;
    drawTimer();
  });
})();
