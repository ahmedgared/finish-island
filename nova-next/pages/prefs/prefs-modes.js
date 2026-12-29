// 3.3.5: Settings › Themes › Card shape. The nine shapes the island can wear, each with a picture
// of the real thing so the choice is made by looking rather than by name. Kept in
// features.lookJson.mode, the same pref the island's own button writes.
(() => {
  const page = document.getElementById('themes-page');
  if (!page) return;

  const MODES = [
    ['classic', 'Classic', 'The card as it has always been'],
    ['m1', 'Side rail', 'A vertical icon rail down the side instead of a tab row'],
    ['m2', 'Artwork card', 'The artwork fills the card and the controls float on it'],
    ['m3', 'Narrow panel', 'A portrait panel: artwork on top, controls under it'],
    ['m4', 'Capsule', 'One capsule: the pill and the open card are the same shape'],
    ['m5', 'Split card', 'A hairline cuts the card in two: information, then controls'],
    ['m6', 'Card stack', 'Two cards peek above the open one'],
    ['m7', 'Quiet readout', 'Text-only tabs, hairlines, nothing filled in'],
    ['m8', 'Bottom dock', "A dock of icons along the card's bottom edge, the way the Mac's dock sits"],
  ];
  // (3.6.49) the classic card and the bottom dock are free; the rest are Pro
  const FREE = ['classic', 'm8'];

  const group = document.createElement('div');
  group.className = 'group';
  group.innerHTML = '<h2>Card shape</h2>' +
    '<p class="lead">The open card, nine ways. Each one keeps Arabic, your theme, the glass and ' +
    'everything on the Island page; switching is instant and nothing else changes.</p>' +
    '<div class="modes" id="modes" role="radiogroup" aria-label="Card shape"></div>';
  page.insertBefore(group, page.querySelector('.group'));

  const grid = group.querySelector('#modes');
  grid.innerHTML = MODES.map(([id, name, desc]) => `
    <button class="mode-card" role="radio" data-mode="${id}" aria-checked="false"${FREE.includes(id) ? '' : ' data-pro="1"'}>
      <img src="../modes/${id}.png" alt="" loading="lazy">
      <b>${name}${FREE.includes(id) ? '' : '<span class="pro-chip">PRO</span>'}</b><small>${desc}</small>
    </button>`).join('');

  let look = {};
  const read = (f) => {
    try {
      const v = JSON.parse((f && f.lookJson) || '{}');
      look = v && typeof v === 'object' ? v : {};
    } catch {
      look = {};
    }
  };
  const cur = () => (MODES.some(([id]) => id === look.mode) ? look.mode : 'classic');
  const paint = () => grid.querySelectorAll('.mode-card')
    .forEach((c) => c.setAttribute('aria-checked', String(c.dataset.mode === cur())));

  grid.addEventListener('click', (e) => {
    const card = e.target.closest('.mode-card');
    if (!card || card.dataset.mode === cur()) return;
    // (3.3.81) the card shapes are Pro: not a silent no-op, a line that says why and where to go
    if (card.dataset.pro && window.__finishPro && !window.__finishPro.entitled()) {
      window.__finishPro.prompt('شكل البطاقة');
      return;
    }
    look.mode = card.dataset.mode;
    paint();
    window.prefs.setFeatures({ lookJson: JSON.stringify(look) });
    if (typeof saved === 'function') saved(`${card.querySelector('b').textContent} card`);
  });

  const api = window.prefs;
  if (!api) return;
  api.features().then((f) => {
    read(f);
    paint();
  });
  api.onFeatures((f) => {
    read(f);
    paint();
  });
})();
