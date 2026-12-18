// (3.3.33) Settings › Connections › Troubleshooting: one line that says whether the glass is
// actually live on this PC, and when it is not, which of the four reasons it is. It reads the
// same facts the island renders from (router.rs "glass-state"), so it says what the app is doing,
// not what the settings suggest it should be doing.
(() => {
  const AR = {
    'Glass': 'الزجاج',
    'Live - the last capture was': 'شغال — آخر صورة اتاخدت من',
    'Nothing captured yet': 'لسه مفيش صورة متاخدة',
    'This theme is solid, so it does not capture the desktop': 'الثيم ده مصمت، مش بيصوّر اللي وراه',
    'Blur is off (Remove blur, or the battery saver), so nothing is captured': 'البلور مقفول (شيل البلور أو موفر البطارية) فمفيش تصوير',
    'A screen recorder is running, so the capture is paused': 'فيه برنامج تسجيل شغال، فالتصوير متوقف',
    'Glass is frozen while the island is closed': 'الزجاج متجمّد والجزيرة مقفولة',
    'seconds': 'ثانية',
    'minutes': 'دقيقة',
    'Check again': 'افحص تاني',
  };
  const lang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'en');
  const t = (s) => (lang() === 'ar' ? AR[s] || s : s);

  function build() {
    const anchor = document.getElementById('open-log');
    const card = anchor?.closest('.card');
    if (!card || document.getElementById('glass-row')) return;
    const row = document.createElement('div');
    row.className = 'row';
    row.id = 'glass-row';
    const txt = document.createElement('div');
    txt.className = 'txt';
    const b = document.createElement('b');
    b.textContent = t('Glass');
    const small = document.createElement('small');
    small.id = 'glass-state';
    small.textContent = '…';
    txt.append(b, small);
    const again = document.createElement('button');
    again.className = 'btn';
    again.textContent = t('Check again');
    again.addEventListener('click', () => {
      small.textContent = '…';
      window.prefs?.glassState?.().then(paint);
    });
    row.append(txt, again);
    card.prepend(row);
  }

  function human(ms) {
    if (ms == null) return '';
    const s = Math.max(0, Math.round(ms / 1000));
    if (s < 90) return `${s} ${t('seconds')}`;
    return `${Math.round(s / 60)} ${t('minutes')}`;
  }

  function paint(s) {
    const el = document.getElementById('glass-state');
    if (!el) return;
    if (!s) { el.textContent = '—'; return; }
    let text;
    if (!s.glassTheme) text = t('This theme is solid, so it does not capture the desktop');
    else if (!s.blur) text = t('Blur is off (Remove blur, or the battery saver), so nothing is captured');
    else if (s.recording) text = t('A screen recorder is running, so the capture is paused');
    else if (!s.hasFrame) text = t('Nothing captured yet');
    else {
      // the sentence is built for the language it is written in: Arabic puts the age after "من",
      // English needs its "ago" at the end
      const age = human(s.captureAgeMs);
      const head = t('Live - the last capture was');
      text = lang() === 'ar' ? `${head} ${age}` : `${head} ${age} ago`;
    }
    // the observer below watches the card's children: writing the same words again would wake it
    // for nothing, and that is a loop
    if (el.textContent !== text) el.textContent = text;
  }

  build();
  window.prefs?.glassState?.().then(paint);
  // (3.3.36) no observer on the whole document: the words are written again when the language
  // switch is used, and that is the only thing that can change them
  for (const b of document.querySelectorAll('[data-lang]')) {
    b.addEventListener('click', () => setTimeout(() => { build(); paint(window.__glassLast); }, 0));
  }
  window.prefs?.glassState?.().then((s) => { window.__glassLast = s; paint(s); });
})();
