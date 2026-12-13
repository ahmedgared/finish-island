// 3.0: the prayer method, the Hijri calendar, and the two daily cards.
// Loaded before prefs.js so the rows below are in the page when prefs.js binds every
// [data-feature] switch and every [data-num] stepper; the two choices are wired here.
(() => {
  const card = document.querySelector('#faith .group .card');
  if (!card) return;

  const METHODS = [
    ['auto', 'Auto'],
    ['EGYPT', 'Egypt'],
    ['MAKKAH', 'Umm al-Qura'],
    ['MWL', 'MWL'],
  ];
  const HIJRI = [
    ['islamic-umalqura', 'Umm al-Qura'],
    ['islamic-civil', 'Tabular'],
  ];

  const seg = (key, title, note, items) => `
    <div class="row"><div class="txt"><b>${title}</b><small>${note}</small></div>
      <div class="ios-seg" data-seg="${key}" role="radiogroup" aria-label="${title}">
        ${items.map(([v, label]) => `<button type="button" role="radio" aria-checked="false" data-val="${v}">${label}</button>`).join('')}
      </div>
    </div>`;

  card.insertAdjacentHTML('beforeend', [
    seg('prayerMethod', 'Calculation method', 'Auto follows the country', METHODS),
    seg('hijriCalendar', 'Hijri calendar', 'Umm al-Qura, or the tabular reckoning', HIJRI),
    '<label class="row"><div class="txt"><b>Hadith of the day</b><small>One short hadith on the island, once a day</small></div><input type="checkbox" class="sw" data-feature="hadithCard"></label>',
    '<label class="row"><div class="txt"><b>Qur\'an reading (wird)</b><small>Pages a day, with the week so far</small></div><input type="checkbox" class="sw" data-feature="quranTracker"></label>',
    '<div class="row sub" data-needs="quranTracker"><b>Daily goal</b>' +
      '<div class="stepper" data-num="quranGoalPages" data-steps="1,2,3,4,5,10,15,20" data-unit="page"><button data-dir="-1" aria-label="Less">−</button><output></output><button data-dir="1" aria-label="More">+</button></div>' +
      '</div>',
  ].join(''));

  const paint = (f) => {
    if (!f) return;
    card.querySelectorAll('.ios-seg[data-seg]').forEach((group) => {
      const value = f[group.dataset.seg];
      group.querySelectorAll('button').forEach((b) => b.setAttribute('aria-checked', String(b.dataset.val === value)));
    });
  };
  card.querySelectorAll('.ios-seg[data-seg]').forEach((group) => {
    group.addEventListener('click', (e) => {
      const b = e.target.closest('button[data-val]');
      if (!b || b.getAttribute('aria-checked') === 'true') return;
      group.querySelectorAll('button').forEach((x) => x.setAttribute('aria-checked', String(x === b)));
      window.prefs.setFeatures({ [group.dataset.seg]: b.dataset.val });
    });
  });

  if (window.prefs) {
    window.prefs.features().then(paint).catch(() => {});
    window.prefs.onFeatures(paint);
  }
})();

// 3.2: Settings > Island > Customise. Every part of the island on its own knobs; the island applies
// them live (views/look.js) and they are kept in features.lookJson, validated in the app.
(() => {
  const page = document.getElementById('island');
  if (!page) return;

  const GROUPS = [
    ['The closed pill', [
      ['pillBg', 'Colour', 'color'],
      ['pillAlpha', 'Opacity', 'range', 0, 1, 0.05, 100, '%'],
      ['pillR', 'Corner radius', 'range', 0, 40, 1, 1, 'px'],
      ['pillH', 'Height', 'range', 24, 56, 1, 1, 'px'],
    ]],
    ['The open card', [
      ['expBg', 'Colour', 'color'],
      ['expAlpha', 'Opacity', 'range', 0, 1, 0.05, 100, '%'],
      ['expR', 'Corner radius', 'range', 0, 64, 1, 1, 'px'],
    ]],
    ['Tabs', [
      ['tabAccent', 'Thumb colour', 'color'],
      ['tabR', 'Corner radius', 'range', 0, 30, 1, 1, 'px'],
      ['tabScale', 'Text size', 'range', 0.75, 1.4, 0.05, 1, '×'],
    ]],
    ['Artwork', [
      ['artScale', 'Size', 'range', 0.5, 1.6, 0.05, 1, '×'],
      ['artR', 'Corner radius', 'range', 0, 48, 1, 1, 'px'],
    ]],
    ['Progress bar', [
      ['progColor', 'Colour', 'color'],
      ['progH', 'Thickness', 'range', 1, 12, 1, 1, 'px'],
    ]],
    ['Text', [
      ['textColor', 'Colour', 'color'],
      ['textScale', 'Size', 'range', 0.75, 1.5, 0.05, 1, '×'],
      ['accent', 'Accent', 'color'],
    ]],
    ['Buttons', [
      ['btnR', 'Corner radius', 'range', 0, 24, 1, 1, 'px'],
      ['btnH', 'Size', 'range', 20, 44, 1, 1, 'px'],
    ]],
    ['Place on the screen', [
      ['x', 'Move sideways', 'range', -400, 400, 2, 1, 'px'],
      ['y', 'Move down', 'range', -100, 400, 2, 1, 'px'],
    ]],
  ];

  const row = ([key, label, kind, min, max, step, mul, unit]) => {
    if (kind === 'color') {
      return `<div class="row"><div class="txt"><b>${label}</b></div><input class="lk" type="color" data-look="${key}"></div>`;
    }
    return `<div class="row"><div class="txt"><b>${label}</b><small class="lk-val" data-val="${key}"></small></div>` +
      `<input class="lk-range" type="range" data-look="${key}" min="${min}" max="${max}" step="${step}" data-mul="${mul}" data-unit="${unit}"></div>`;
  };

  page.insertAdjacentHTML('beforeend', GROUPS.map(([title, rows]) => `
    <div class="group">
      <h2>${title}</h2>
      <div class="card">${rows.map(row).join('')}</div>
    </div>`).join('') + `
    <div class="group">
      <div class="actions"><button class="btn" id="lk-reset">Back to the theme's own look</button></div>
    </div>`);

  const inputs = [...page.querySelectorAll('[data-look]')];
  const read = () => {
    try {
      const v = JSON.parse(window.__lookJson || '{}');
      return v && typeof v === 'object' ? v : {};
    } catch {
      return {};
    }
  };
  let look = {};

  function paint() {
    for (const el of inputs) {
      const key = el.dataset.look;
      const v = look[key];
      if (el.type === 'color') el.value = v || '#000000';
      else {
        el.value = v === undefined ? (Number(el.min) + Number(el.max)) / 2 : v;
        const out = el.parentElement.querySelector(`.lk-val[data-val="${key}"]`);
        if (out) {
          const n = Number(el.value) * Number(el.dataset.mul || 1);
          out.textContent = v === undefined ? 'theme' : `${Math.round(n)}${el.dataset.unit || ''}`;
        }
      }
    }
  }

  function save() {
    window.prefs.setFeatures({ lookJson: JSON.stringify(look) });
  }

  for (const el of inputs) {
    el.addEventListener('input', () => {
      const key = el.dataset.look;
      look[key] = el.type === 'color' ? el.value : Number(el.value);
      const out = el.parentElement.querySelector(`.lk-val[data-val="${key}"]`);
      if (out) out.textContent = `${Math.round(Number(el.value) * Number(el.dataset.mul || 1))}${el.dataset.unit || ''}`;
      save();
    });
  }
  document.getElementById('lk-reset')?.addEventListener('click', () => {
    look = {};
    window.__lookJson = '{}';
    paint();
    save();
  });

  const load = (f) => {
    if (!f) return;
    window.__lookJson = f.lookJson || '{}';
    look = read();
    paint();
  };
  window.prefs.features().then(load).catch(() => {});
  window.prefs.onFeatures(load);
})();
