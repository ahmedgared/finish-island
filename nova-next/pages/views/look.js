// 3.2: Settings › Island › Customise. One JSON string in features.lookJson holds the knobs; this
// turns them into the --lk-* variables style-3.css reads, so a change shows on the island at once.
// (3.3.5) the same string also carries the card's shape; views/modes.js applies that part.
// Nothing here writes settings: the Settings window does that, and the island follows.
(() => {
  const root = document.documentElement.style;

  // a colour with its own opacity, as the CSS wants one value
  function rgba(hex, alpha) {
    const m = /^#?([0-9a-f]{6})$/i.exec(String(hex || ''));
    if (!m) return '';
    const n = parseInt(m[1], 16);
    const a = alpha === undefined || alpha === null || alpha === '' ? 1 : Math.max(0, Math.min(1, Number(alpha)));
    return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${a})`;
  }
  // "#rrggbb" -> "r, g, b", for the accent (it is used as an rgb triple everywhere)
  function triple(hex) {
    const m = /^#?([0-9a-f]{6})$/i.exec(String(hex || ''));
    if (!m) return '';
    const n = parseInt(m[1], 16);
    return `${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}`;
  }
  const num = (v, unit = '') => (v === undefined || v === null || v === '' || Number.isNaN(Number(v)) ? '' : `${Number(v)}${unit}`);

  function apply(look) {
    const set = (name, value) => {
      if (value === '' || value === undefined || value === null) root.removeProperty(name);
      else root.setProperty(name, value);
    };
    set('--lk-pill-bg', look.pillBg ? rgba(look.pillBg, look.pillAlpha) : '');
    set('--lk-pill-r', num(look.pillR, 'px'));
    set('--lk-pill-h', num(look.pillH, 'px'));
    set('--lk-exp-bg', look.expBg ? rgba(look.expBg, look.expAlpha) : '');
    set('--lk-exp-r', num(look.expR, 'px'));
    set('--lk-text', look.textColor || '');
    set('--lk-text-fs', look.textScale ? String(look.textScale) : '');
    set('--lk-accent', look.accent ? triple(look.accent) : '');
    set('--lk-tab-accent', look.tabAccent || '');
    set('--lk-tab-r', num(look.tabR, 'px'));
    set('--lk-tab-fs', look.tabScale ? String(look.tabScale) : '');
    set('--lk-art', look.artScale ? String(look.artScale) : '');
    set('--lk-art-r', num(look.artR, 'px'));
    set('--lk-prog-h', num(look.progH, 'px'));
    set('--lk-prog', look.progColor || '');
    set('--lk-btn-r', num(look.btnR, 'px'));
    set('--lk-btn-h', num(look.btnH, 'px'));
    set('--lk-x', num(look.x, 'px'));
    set('--lk-y', num(look.y, 'px'));
  }

  function read() {
    try {
      const v = JSON.parse(state.features.lookJson || '{}');
      return v && typeof v === 'object' ? v : {};
    } catch {
      return {};
    }
  }

  const paint = () => apply(read());
  paint();
  window.addEventListener('island:features', paint);
})();
