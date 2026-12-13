// Wird: how much of the Qur'an you read today, and the week so far. Pages a day, kept in the
// app's own storage the same way the water reminder keeps glasses (views/water.js).
// Settings › Prayer & Dhikr sets the daily goal and turns it off; window.showWird() shows the
// card now, window.logQuran(n) adds pages without the card.
(() => {
  const KEY = 'nova-quran';
  const DAY = 86400000;
  const dayKey = (d = new Date()) =>
    `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

  function load() {
    try {
      const v = JSON.parse(localStorage.getItem(KEY) || 'null');
      if (v && typeof v === 'object' && v.pages && typeof v.pages === 'object') {
        return { pages: v.pages, asked: v.asked || '' };
      }
    } catch {}
    return { pages: {}, asked: '' };
  }
  const save = (v) => { try { localStorage.setItem(KEY, JSON.stringify(v)); } catch {} };
  const goal = () => Math.max(1, Math.round(state.features.quranGoalPages || 2));
  const pagesToday = () => load().pages[dayKey()] || 0;

  // the last seven days, oldest first
  function week() {
    const v = load();
    const out = [];
    for (let i = 6; i >= 0; i--) out.push(v.pages[dayKey(new Date(Date.now() - i * DAY))] || 0);
    return out;
  }

  function chart() {
    const g = goal();
    const bars = week()
      .map((n) => `<i class="${n >= g ? 'on' : ''}" style="height:${Math.max(8, Math.min(100, (n / g) * 100))}%"></i>`)
      .join('');
    return `<span class="qn-bars">${bars}</span>`;
  }

  function add(n) {
    const v = load();
    const k = dayKey();
    v.pages[k] = Math.max(0, (v.pages[k] || 0) + n);
    v.asked = k;
    save(v);
    return v.pages[k];
  }
  window.logQuran = (n = 1) => {
    const total = add(n);
    const g = goal();
    showToast('done', `الورد: ${total} / ${g}`, '', 0, 2200);
    if (total === g) celebrate(['#30d158', '#a5f3fc', '#ffd479']);
  };

  function show() {
    const n = pagesToday();
    const g = goal();
    return playScene({
      who: 'nova', props: ['rug'], arms: 'hold', tone: 'gold', lang: 'ar',
      badge: 'الورد اليومي',
      title: n >= g ? 'أتممت وردك' : n ? 'وردك اليوم' : 'ابدأ وردك',
      sub: `<span class="qn-line">${n} من ${g} ${g === 1 ? 'صفحة' : 'صفحات'} اليوم</span>${chart()}`,
      ms: 45000,
      button: {
        label: 'قرأت صفحة',
        onClick: () => {
          const total = add(1);
          showToast('done', `الورد: ${total} / ${g}`, '', 0, 2000);
        },
      },
      onClose: () => { const v = load(); v.asked = dayKey(); save(v); },
    });
  }
  window.showWird = show;

  // once a day, ten minutes in, and only in a calm moment (the hadith card goes first)
  const started = Date.now();
  const timer = setInterval(() => {
    if (!feat('quranTracker')) return clearInterval(timer);
    if (load().asked === dayKey()) return clearInterval(timer);
    if (Date.now() - started < 10 * 60000) return;
    if (!state.visible || focusing() || sceneShowing() || cardShowing()) return;
    if (state.toast && Date.now() < state.toastUntil) return;
    if (lastMode === 'expanded') return;
    if (show()) clearInterval(timer);
  }, 30000);
})();
