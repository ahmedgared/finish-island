// Prayer tab: today's times, next prayer with a live countdown, Hijri date, and reminders
// (10 minutes before and at the time). Also feeds the idle pill and the vertical pill.
(() => {
  const ORDER = ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha'];
  const NAMES = { imsak: 'الإمساك', fajr: 'الفجر', sunrise: 'الشروق', dhuhr: 'الظهر', asr: 'العصر', maghrib: 'المغرب', isha: 'العشاء' };
  const PRAYERS = ORDER.filter((k) => k !== 'sunrise');
  const isRamadan = (d) => d?.today?.hijriMonth === 9;
  const SOON_MIN = 10;

  const view = $('#v-prayer');
  const listEl = $('#pr-list');
  const bell = $('#pr-alerts');

  // (3.3.17) chips switch the three sections inside the tab, like the newest Nova
  const chips = [...view.querySelectorAll('.pr-chip')];
  const panels = [...view.querySelectorAll('.pr-panel')];
  chips.forEach((c) => c.addEventListener('click', () => {
    chips.forEach((x) => {
      const on = x === c;
      x.classList.toggle('on', on);
      x.setAttribute('aria-pressed', String(on));
    });
    panels.forEach((pn) => { pn.hidden = pn.dataset.pr !== c.dataset.pr; });
  }));

  // the tab is labelled with the city, in Arabic, and falls back to "الصلاة"
  const CITY_AR = {
    minya: 'المنيا', 'el minya': 'المنيا', 'al minya': 'المنيا', cairo: 'القاهرة', giza: 'الجيزة',
    alexandria: 'الإسكندرية', asyut: 'أسيوط', assiut: 'أسيوط', sohag: 'سوهاج', qena: 'قنا', luxor: 'الأقصر',
    aswan: 'أسوان', tanta: 'طنطا', mansoura: 'المنصورة', 'el mansoura': 'المنصورة', suez: 'السويس',
    ismailia: 'الإسماعيلية', 'port said': 'بورسعيد', damietta: 'دمياط', zagazig: 'الزقازيق', banha: 'بنها',
    fayoum: 'الفيوم', 'beni suef': 'بني سويف', 'beni sueif': 'بني سويف', 'kafr el sheikh': 'كفر الشيخ',
    damanhur: 'دمنهور', 'marsa matruh': 'مرسى مطروح', hurghada: 'الغردقة', 'sharm el sheikh': 'شرم الشيخ',
    arish: 'العريش', makkah: 'مكة المكرمة', mecca: 'مكة المكرمة', madinah: 'المدينة المنورة', medina: 'المدينة المنورة',
    riyadh: 'الرياض', jeddah: 'جدة', dammam: 'الدمام', khartoum: 'الخرطوم', amman: 'عمّان', dubai: 'دبي',
    'abu qurqas': 'أبو قرقاص', mallawi: 'ملوي', 'beni mazar': 'بني مزار',
  };
  const cityAr = (name) => {
    const n = String(name || '').trim();
    if (!n) return '';
    if (/[\u0600-\u06FF]/.test(n)) return n;
    return CITY_AR[n.toLowerCase()] || '';
  };
  let tabLabel = null;
  const setTabLabel = (city) => {
    tabLabel = tabLabel || document.querySelector('[data-tab="prayer"] span');
    if (!tabLabel) return;
    const want = cityAr(city) || 'الصلاة';
    if (tabLabel.textContent !== want) tabLabel.textContent = want;
  };

  let data = null;
  const fired = new Set(); // reminders already shown this run

  // the bell and the Settings window share one switch (prayerAlerts)
  let alertsOn = true;
  const showBell = () => bell.classList.toggle('on', alertsOn);
  showBell();
  window.addEventListener('island:features', (e) => {
    alertsOn = e.detail.prayerAlerts !== false;
    showBell();
  });
  bell.addEventListener('click', () => {
    alertsOn = !alertsOn;
    showBell();
    bridge.setFeatures({ prayerAlerts: alertsOn });
  });

  const pad = (n) => String(n).padStart(2, '0');
  const ymd = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  // "HH:MM" on `date` in the location's time zone -> the real moment (the PC may be elsewhere)
  let zone = '';
  function at(date, hhmm) {
    const [y, mo, d] = date.split('-').map(Number);
    const [h, mi] = hhmm.split(':').map(Number);
    const guess = Date.UTC(y, mo - 1, d, h, mi);
    if (!zone) return new Date(y, mo - 1, d, h, mi);
    try {
      const p = Object.fromEntries(new Intl.DateTimeFormat('en-US', {
        timeZone: zone, hourCycle: 'h23', year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric',
      }).formatToParts(new Date(guess)).map((x) => [x.type, Number(x.value)]));
      const shown = Date.UTC(p.year, p.month - 1, p.day, p.hour, p.minute);
      return new Date(guess - (shown - guess));
    } catch {
      return new Date(y, mo - 1, d, h, mi);
    }
  }
  // shown in the location's own time, like a mosque timetable
  // (3.6.8) 12 hours with ص/م, as he asked: the cards, the countdown line, the strip and the adhan
  // all read "5:14 ص" / "2:49 م". Its own formatter rather than toLocaleTimeString, because the
  // time-format shim would put it straight back on 24 hours whenever the clock is set that way.
  const tf12 = (() => {
    try {
      return new Intl.DateTimeFormat('ar-EG-u-nu-latn', { hour: 'numeric', minute: '2-digit', hour12: true });
    } catch {
      return null;
    }
  })();
  const clock = (d) => {
    try {
      const o = { hour: 'numeric', minute: '2-digit', hour12: true, ...(zone ? { timeZone: zone } : {}) };
      return zone ? new Intl.DateTimeFormat('ar-EG-u-nu-latn', o).format(d) : tf12 ? tf12.format(d) : d.toLocaleTimeString([], o);
    } catch {
      try {
        return d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit', hour12: true });
      } catch {
        return d.toLocaleTimeString();
      }
    }
  };
  // (3.6.8) The adhan in the island's own capsule: the prayer that has just come, "حان الآن" beside
  // it, and the thin amber line filling as the adhan runs. When it is over the capsule lets go and
  // goes back to counting down to the next prayer.
  const ADHAN_TEXT = 'حي على الفلاح';
  const ADHAN_MS = 15 * 60 * 1000;
  function startAdhan(name) {
    window.adhan = { name, until: Date.now() + ADHAN_MS };
    const pill = document.getElementById('island');
    if (pill) pill.classList.add('adhan');
    window.nextPrayer = { name, time: ADHAN_TEXT, left: 0 };
    paintAdhan();
    window.dispatchEvent(new CustomEvent('island:mode'));
  }
  function paintAdhan() {
    const a = window.adhan;
    const pill = document.getElementById('island');
    const fill = document.getElementById('c-adhan-fill');
    if (!a) {
      if (pill) pill.classList.remove('adhan');
      if (fill) fill.style.width = '0%';
      return;
    }
    const rest = a.until - Date.now();
    if (rest <= 0) {
      window.adhan = null;
      if (pill) pill.classList.remove('adhan');
      if (fill) fill.style.width = '0%';
      window.dispatchEvent(new CustomEvent('island:mode'));
      return;
    }
    // (3.6.8) the words stay put for the whole adhan; the amber line carries the timing
    window.nextPrayer = { name: a.name, time: ADHAN_TEXT, left: 0 };
    if (fill) fill.style.width = `${((1 - rest / ADHAN_MS) * 100).toFixed(1)}%`;
  }
  setInterval(paintAdhan, 1000);

  const left = (ms) => {
    const s = Math.max(0, Math.floor(ms / 1000));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    return h ? `${h}:${pad(m)}:${pad(s % 60)}` : `${m}:${pad(s % 60)}`;
  };
  const shortLeft = (ms) => {
    const m = Math.max(0, Math.ceil(ms / 60000));
    return m >= 60 ? `${Math.floor(m / 60)}:${pad(m % 60)}` : `${m}m`;
  };

  // The cached set may be from yesterday; pick the entries that belong to today/tomorrow.
  function days() {
    if (!data) return null;
    const today = ymd(new Date());
    if (data.today?.date === today) return { today: data.today, tomorrow: data.tomorrow };
    if (data.tomorrow?.date === today) return { today: data.tomorrow, tomorrow: null };
    return null;
  }

  function nextPrayer(d, now) {
    for (const k of PRAYERS) {
      const t = at(d.today.date, d.today.times[k]);
      if (t > now) return { key: k, time: t };
    }
    if (d.tomorrow) return { key: 'fajr', time: at(d.tomorrow.date, d.tomorrow.times.fajr) };
    return null;
  }

  function renderList(d, next, now) {
    listEl.innerHTML = '';
    // in Ramadan the list starts with imsak (cached data from before may lack it)
    const order = isRamadan(d) && d.today.times.imsak ? ['imsak', ...ORDER] : ORDER;
    for (const k of order) {
      const t = at(d.today.date, d.today.times[k]);
      const row = document.createElement('div');
      row.className = 'pr-row';
      if (k === 'sunrise' || k === 'imsak') row.classList.add('sunrise');
      if (k === 'maghrib' && isRamadan(d)) row.classList.add('iftar');
      if (next && next.key === k && next.time.toDateString() === t.toDateString()) row.classList.add('next');
      else if (t <= now) row.classList.add('past');
      row.innerHTML = `<b>${NAMES[k]}</b><span dir="ltr">${clock(t)}</span>`;
      listEl.append(row);
    }
  }

  function remind(d, now) {
    for (const k of PRAYERS) {
      const diff = at(d.today.date, d.today.times[k]) - now;
      const id = `${d.today.date}-${k}-ev`;
      if (diff <= 0 && diff > -60000 && !fired.has(id)) {
        fired.add(id);
        window.dispatchEvent(new CustomEvent('island:adhan', { detail: { prayer: k } }));
      }
    }
    if (!alertsOn) return;
    for (const k of PRAYERS) {
      const t = at(d.today.date, d.today.times[k]);
      const diff = t - now;
      const id = `${d.today.date}-${k}`;
      if (diff <= 0 && diff > -60000 && !fired.has(`${id}-now`)) {
        fired.add(`${id}-now`);
        note('🕌', `أذان ${NAMES[k]} ${clock(t)}`);
        chime();
        // (3.6.8) the adhan is the island's own capsule now: the prayer that has just come, its
        // name on the right, "حان الآن" beside it, and the thin amber line filling under it.
        // No toast and no second box - he asked for the pill he already likes at prayer time.
        startAdhan(NAMES[k]);
      } else if (diff > 0 && diff <= SOON_MIN * 60000 && diff > (SOON_MIN - 1) * 60000 && !fired.has(`${id}-soon`)) {
        fired.add(`${id}-soon`);
        showToast('prayer-soon', `${NAMES[k]} بعد ${SOON_MIN} دقائق`, clock(t), 0, 5000);
      }
    }
  }

  // Ramadan: until maghrib count down to iftar, after it to the next imsak
  function ramadan(d, now) {
    const on = isRamadan(d) && d.today.times.imsak && feat('slidePrayer');
    $('.rmd-slide').hidden = !on;
    $('#pr-ramadan').hidden = !on;
    view.classList.toggle('ramadan', !!on);
    if (!on) return;
    const imsak = at(d.today.date, d.today.times.imsak);
    const iftar = at(d.today.date, d.today.times.maghrib);
    let label;
    let target;
    if (now >= imsak && now < iftar) {
      label = 'الإفطار';
      target = iftar;
    } else {
      label = 'الإمساك';
      target = now < imsak ? imsak : d.tomorrow?.times?.imsak ? at(d.tomorrow.date, d.tomorrow.times.imsak) : null;
    }
    if (!target) return;
    $('#i-rmd-name').textContent = label;
    $('#i-rmd-time').textContent = clock(target);
    $('#i-rmd-left').textContent = left(target - now);
    const ltr = (t) => `⁦${t}⁩`;
    $('#pr-ramadan').textContent = `رمضان كريم · ${label} ${ltr(clock(target))} · بعد ${ltr(left(target - now))}`;
  }

  // soft descending three-note bell (shared AudioContext, renderer.js playTones)
  const chime = () => playTones([[0, 784], [0.35, 659], [0.7, 523]], { peak: 0.18, attack: 0.03, decay: 1.4 });

  let lastListKey = '';
  function tick() {
    const d = days();
    zone = d?.today?.tz || '';
    view.classList.toggle('loading', !d);
    $('.pr-slide').hidden = !d;
    $('#v-pr-item').hidden = !d;
    if (!d) return;

    const now = new Date();
    const next = nextPrayer(d, now);
    if (next) {
      const ms = next.time - now;
      $('#pr-next-name').textContent = NAMES[next.key];
      $('#pr-count').textContent = left(ms);
      $('#pr-next-time').textContent = `${next.time.toDateString() === now.toDateString() ? 'اليوم' : 'غدًا'} ${clock(next.time)}`;
      // (3.1) the compact pill shows it beside what is playing (views/quick.js)
      window.nextPrayer = { key: next.key, name: NAMES[next.key], time: clock(next.time), left: left(ms) };
      $('#i-pr-name').textContent = NAMES[next.key];
      $('#i-pr-time').textContent = clock(next.time);
      $('#i-pr-left').textContent = left(ms);
      $('#v-pr-name').textContent = NAMES[next.key];
      $('#v-pr-left').textContent = shortLeft(ms);
    }
    $('#pr-hijri').textContent = d.today.hijri || '';
    ramadan(d, now);
    $('#pr-city').textContent = cityAr(data.city) || data.city || '';
    setTabLabel(data.city);

    // the list only changes when a prayer passes
    const key = `${d.today.date}-${next?.key}`;
    if (key !== lastListKey) {
      lastListKey = key;
      renderList(d, next, now);
    }
    remind(d, now);
  }

  // for the morning card: the next prayer as text
  window.nextPrayerText = () => {
    const d = days();
    if (!d) return '';
    const now = new Date();
    const n = nextPrayer(d, now);
    return n ? `${NAMES[n.key]} ${clock(n.time)}` : '';
  };

  bridge.onPrayer((p) => {
    data = p;
    lastListKey = '';
    tick();
  });
  bridge.prayerSnapshot().then((p) => {
    if (p && !data) {
      data = p;
      tick();
    }
  });
  setInterval(tick, 1000);
  tick();
})();
