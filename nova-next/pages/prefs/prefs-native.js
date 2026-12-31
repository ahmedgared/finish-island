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
  function applyRows() {
    for (const id of ['music-folder-row', 'nf-row']) {
      const row = document.getElementById(id);
      if (!row || row.dataset.nativeOff) continue;
      row.dataset.nativeOff = '1';
      row.querySelectorAll('button, input').forEach((b) => { b.disabled = true; });
      row.style.opacity = '.5';
      const small = document.createElement('small');
      small.textContent = note();
      (row.querySelector('.txt') || row).appendChild(small);
    }
    // the look customise knobs: only the card shape reaches the native island yet
    const looks = document.querySelectorAll('[data-look]:not([disabled])');
    if (looks.length) {
      looks.forEach((el) => { el.disabled = true; el.closest('.row')?.style.setProperty('opacity', '.5'); });
      const first = looks[0].closest('.group, .card');
      if (first && !first.dataset.nativeOff) {
        first.dataset.nativeOff = '1';
        const lead = document.createElement('p');
        lead.className = 'lead';
        lead.textContent = note();
        first.prepend(lead);
      }
    }
    // Games switches except the live CPU/memory one
    document.querySelectorAll('#games .row').forEach((row) => {
      const input = row.querySelector('input.sw');
      if (!input || input.disabled) return;
      if (/CPU|المعالج/.test(row.textContent)) return;
      input.disabled = true;
      row.style.opacity = '.5';
    });
  }
  apply(); applySegs(); applyGames(); applyRows();
  new MutationObserver(() => { apply(); applySegs(); applyGames(); applyRows(); }).observe(document.body, { childList: true, subtree: true });
})();
