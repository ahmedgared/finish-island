// Hadith of the day: one short hadith from an-Nawawi's Forty, once a day, on the island.
// The text lives in views/hadith-data.js (copied from the hadith-api dataset, never retyped).
// Settings › Prayer & Dhikr › "Hadith of the day" turns it off; window.showHadith() shows one now.
(() => {
  const KEY = 'nova-hadith-day';
  const today = () => new Date().toDateString();
  const done = () => { try { return localStorage.getItem(KEY) === today(); } catch { return true; } };
  const markDone = () => { try { localStorage.setItem(KEY, today()); } catch {} };

  // the same hadith for the whole day, and the next one tomorrow
  function pick() {
    const d = new Date();
    const days = Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86400000);
    return HADITHS[((days % HADITHS.length) + HADITHS.length) % HADITHS.length];
  }

  // the dataset carries the isnad's quotes and the takhrij's brackets: the card shows neither
  const clean = (s) => String(s || '').replace(/["“”«»]/g, '').replace(/\s+/g, ' ').trim();

  function show() {
    const h = pick();
    const src = `الأربعون النووية — الحديث ${h.n}` + (h.src ? ` · ${clean(h.src)}` : '');
    return playScene({
      who: 'nova', props: ['cap'], arms: 'hold', tone: 'gold', lang: 'ar',
      badge: 'حديث اليوم',
      title: h.title,
      sub: `${clean(h.text)}<span class="src">${src}</span>`,
      ms: 45000,
      button: { label: 'تم', onClick: markDone },
      onClose: markDone,
    });
  }
  window.showHadith = show;

  // a calm moment: nothing else on the island, and the app has been up for a while
  const started = Date.now();
  const timer = setInterval(() => {
    if (!feat('hadithCard')) return clearInterval(timer);
    if (done()) return clearInterval(timer);
    if (Date.now() - started < 60000) return;
    if (!state.visible || focusing() || sceneShowing() || cardShowing()) return;
    if (state.toast && Date.now() < state.toastUntil) return;
    if (lastMode === 'expanded') return;
    if (show()) clearInterval(timer);
  }, 15000);
})();
