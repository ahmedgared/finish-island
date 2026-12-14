// 3.3.5: the card's shape. Seven ways to wear the open card (style-3.css), plus the classic card
// the app has always had. Chosen from the button in the card's header, from Settings › Themes ›
// Card shape, or from the tray. Kept in features.lookJson.mode, beside the customisation knobs, so
// one pref holds the whole look and switching back is one click.
(() => {
  const MODES = [
    ['classic', 'الكلاسيكية', 'Classic'],
    ['m1', 'الشريط الجانبي', 'Side rail'],
    ['m2', 'الغلاف هو البطاقة', 'Artwork card'],
    ['m3', 'اللوحة الضيقة', 'Narrow panel'],
    ['m4', 'جزيرة تتمدد', 'Capsule'],
    ['m5', 'بطاقة مقسومة', 'Split card'],
    ['m6', 'كومة بطاقات', 'Card stack'],
    ['m7', 'قراءة هادئة', 'Quiet readout'],
  ];

  const shape = (f) => {
    try {
      const v = JSON.parse((f && f.lookJson) || '{}');
      const m = v && typeof v === 'object' ? v.mode : '';
      return MODES.some(([id]) => id === m) ? m : 'classic';
    } catch {
      return 'classic';
    }
  };

  function apply(f) {
    const m = shape(f);
    const was = document.documentElement.dataset.mode;
    if (was === m) return;
    document.documentElement.dataset.mode = m;
    // the narrow panel is a different box, so the island is placed again once the CSS has it
    if (typeof positionIsland === 'function') positionIsland();
    if (typeof wake === 'function') wake();
    settle(was, m);
  }

  // (3.3.9) a new shape is a movement, not a swap: the card's box springs to its new size (the
  // width/height transition #island already has) and its contents come back in with a short fade,
  // so the eye follows one card changing instead of two layouts cutting. Remove animations turns
  // it off, as it does every other movement in the app.
  const still = () => !!(state.features && state.features.noAnimations === true);
  function settle(was, now) {
    if (!was || was === now || still()) return;
    const el = document.getElementById('island');
    if (!el || !el.classList.contains('expanded')) return;
    const box = el.querySelector('.l-expanded');
    if (!box || typeof box.animate !== 'function') return;
    box.animate(
      [{ opacity: 0.35, transform: 'scale(.97)' }, { opacity: 1, transform: 'none' }],
      { duration: 260, easing: 'cubic-bezier(.22, .61, .36, 1)' }
    );
  }

  function save(m) {
    let look = {};
    try {
      look = JSON.parse((state.features && state.features.lookJson) || '{}') || {};
    } catch {
      look = {};
    }
    if (!look || typeof look !== 'object') look = {};
    look.mode = m;
    bridge.setFeatures({ lookJson: JSON.stringify(look) });
  }

  const ar = () => state.features && state.features.prefsLang === 'ar';
  const label = ([, a, e]) => (ar() ? a : e);

  // ---- the button in the header, and the panel it opens ----
  const btn = document.createElement('button');
  btn.className = 'mode-btn';
  btn.id = 'mode-btn';
  btn.setAttribute('aria-label', 'شكل البطاقة');
  btn.title = 'شكل البطاقة';
  btn.innerHTML = '<svg class="s" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">' +
    '<rect x="3" y="4" width="18" height="7" rx="2"/><rect x="3" y="14" width="8" height="6" rx="2"/>' +
    '<rect x="14" y="14" width="7" height="6" rx="2"/></svg>';

  const panel = document.createElement('div');
  panel.className = 'mp';
  panel.hidden = true;
  panel.innerHTML = '<div class="mp-head"><b></b>' +
    '<button class="mp-x" aria-label="Close"><svg class="s" viewBox="0 0 24 24" fill="none" stroke="currentColor" ' +
    'stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg></button></div>' +
    '<div class="mp-grid"></div>';

  function paint() {
    panel.querySelector('.mp-head b').textContent = ar() ? 'شكل البطاقة' : 'Card shape';
    const cur = shape(state.features);
    panel.querySelector('.mp-grid').innerHTML = MODES.map((m) => `
      <button class="mp-card" role="radio" aria-checked="${String(m[0] === cur)}" data-mode="${m[0]}" title="${label(m)}">
        <img src="modes/${m[0]}.png" alt="" loading="lazy"><b>${label(m)}</b>
      </button>`).join('');
  }

  function mount() {
    const clock = document.querySelector('.topbar .clock');
    if (clock && !clock.querySelector('#mode-btn')) clock.prepend(btn);
    const island = document.getElementById('island');
    if (island && !panel.isConnected) island.append(panel);
    paint();
  }

  btn.addEventListener('click', (e) => {
    e.stopPropagation();
    panel.hidden = !panel.hidden;
    if (!panel.hidden) paint();
  });
  panel.addEventListener('click', (e) => {
    const x = e.target.closest('.mp-x');
    if (x) {
      panel.hidden = true;
      return;
    }
    const card = e.target.closest('.mp-card');
    if (!card) return;
    // (3.3.9) the panel closes on the choice, so the card behind shows the shape at once
    panel.hidden = true;
    if (card.dataset.mode === shape(state.features)) return;
    save(card.dataset.mode);
  });

  // features first, then the button (so the panel opens on the right mode)
  mount();
  apply(state.features);
  window.addEventListener('island:features', (e) => {
    apply(e.detail);
    paint(); // the names follow the language
  });
})();
