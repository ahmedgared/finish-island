// (3.6.53) Settings must not lie to the island: controls whose native feature is not
// built yet are disabled with the reason, instead of silently doing nothing.
(() => {
  const DEAD = ['tabApps', 'tabShelf', 'glassFreeze', 'batterySaver', 'noAnimations',
    'mediaTitle', 'novaPrayer', 'novaFocus', 'celebrate', 'morningBrief', 'welcomeBack',
    'wellbeing', 'water', 'dlToasts', 'hadithCard', 'quranTracker'];
  const note = () => document.documentElement.lang === 'ar'
    ? 'قريباً في الجزيرة — لسه مش شغال في النسخة دي'
    : 'Coming to the island — not working in this version yet';
  function apply() {
    for (const key of DEAD) {
      for (const input of document.querySelectorAll(`[data-feature="${key}"]`)) {
        input.disabled = true;
        const row = input.closest('.row, .chip');
        if (!row || row.dataset.nativeOff) continue;
        row.dataset.nativeOff = '1';
        row.style.opacity = '.5';
        const small = document.createElement('small');
        small.className = 'native-off-note';
        small.textContent = note();
        (row.querySelector('.txt') || row).appendChild(small);
      }
    }
  }
  function applySegs() {
    for (const key of ['prayerMethod', 'hijriCalendar']) {
      const group = document.querySelector(`[data-seg="${key}"]`);
      if (!group || group.dataset.nativeOff) continue;
      group.dataset.nativeOff = '1';
      group.querySelectorAll('button').forEach((b) => { b.disabled = true; });
      const row = group.closest('.row');
      if (row) {
        row.style.opacity = '.5';
        const small = document.createElement('small');
        small.textContent = note();
        (row.querySelector('.txt') || row).appendChild(small);
      }
    }
  }
  function applyGames() {
    const page = document.getElementById('games');
    if (!page || page.dataset.nativeOff) return;
    page.dataset.nativeOff = '1';
    page.querySelectorAll('.seg button, input[type="range"]').forEach((b) => { b.disabled = true; });
    const lead = document.createElement('p');
    lead.className = 'lead';
    lead.textContent = note();
    page.querySelector('h1')?.after(lead);
  }
  apply(); applySegs(); applyGames();
  new MutationObserver(() => { apply(); applySegs(); applyGames(); }).observe(document.body, { childList: true, subtree: true });
})();
