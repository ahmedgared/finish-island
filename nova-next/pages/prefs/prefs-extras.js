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
