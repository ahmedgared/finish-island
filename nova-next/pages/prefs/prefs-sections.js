// (3.3.37) Settings reads as a strip of sections, the way Nova's does: every section is a tab with
// an icon and a name, and each tab is its own page of rows. The pages themselves are the ones the
// app already had - nothing here invents a setting - and this file adds the two things the strip
// needs: the bar itself, and the About page (version, Pro, an activation code, the update check,
// a problem report, and the links).
(() => {
  const content = document.getElementById('content');
  if (!content) return;

  const AR = {
    'General': 'عام',
    'Island': 'الجزيرة',
    'Themes': 'المظاهر',
    'Prayer & Dhikr': 'الصلاة والأذكار',
    'Alerts & Privacy': 'التنبيهات',
    'Matches': 'الماتشات',
    'Connections': 'الاتصالات',
    'Plugins': 'الإضافات',
    'About': 'حول',
    'Support': 'الدعم',
    'Credits': 'الحقوق',
    'Dock': 'الرصيف',
    'The dock': 'الرصيف',
    'One row of widgets and app tiles at the edge of the screen': 'صف واحد فيه الأدوات ومربعات التطبيقات على حرف الشاشة',
    'Where it sits': 'مكانه',
    'The bottom of the screen, or under the island': 'تحت الشاشة، أو تحت الجزيرة',
    'Bottom of the screen': 'تحت الشاشة',
    'Under the island': 'تحت الجزيرة',
    'Which apps': 'أنهي تطبيقات',
    'What the tiles hold': 'اللي بيتعرض في المربعات',
    'Open first': 'المفتوحة الأول',
    'Open only': 'المفتوحة بس',
    'Every pinned app': 'كل المثبتة',
    'Hide by itself': 'يختفي لوحده',
    'It goes away 2.5 s after the pointer leaves it, and never while you are on it': 'بيغيب بعد 2.5 ثانية من ما الماوس يسيب، ومش بيغيب وانت عليه',
    'Size': 'الحجم',
    'The height of the dock and its tiles': 'ارتفاع الرصيف ومربعاته',
    'Small': 'صغير',
    'Medium': 'وسط',
    'Large': 'كبير',
    'Be the taskbar': 'يكون هو التاسك بار',
    'Takes the bottom edge: the strip is reserved so maximised windows stop above it, and the Windows taskbar goes on auto-hide. Bottom edge only. Off by default.': 'بياخد حرف الشاشة: بيحجز شريط تحته فالنوافذ الكبيرة بتقف فوقه، وتاسك بار ويندوز بيتحول لإخفاء تلقائي. لما يكون تحت بس. مقفول في الأصل.',
    'Turning "Be the taskbar" off puts the Windows taskbar back exactly as it was, and the screen space with it.': 'لما تقفل «يكون هو التاسك بار» تاسك بار ويندوز بيرجع زي ما كان بالظبط، والمساحة اللي كان واخدها كمان.',
    'Ctrl+Alt+D shows or hides the dock. Drag a tile to move it: the order is kept.': 'Ctrl+Alt+D يظهر أو يخفي الرصيف. اسحب المربع تحرّكه: الترتيب بيتحفظ.',
    'Games': 'الألعاب',
    'Game mode': 'وضع الألعاب',
    'A fullscreen window in front counts as a game': 'أي نافذة ملء الشاشة في المقدمة بتتحسب لعبة',
    'While playing': 'أثناء اللعب',
    'Shrink the island': 'تصغير الجزيرة',
    'A dot only': 'نقطة بس',
    'Mute the island': 'اسكت تنبيهات الجزيرة',
    'No download, network or battery cards while a game is up': 'مفيش كروت تحميل أو شبكة أو بطارية وانت بتلعب',
    'Update less often': 'قلّل التحديثات',
    'The clock and the slides change far less while playing': 'الساعة والشرائح بتتغير أقل بكتير وانت بتلعب',
    'CPU and memory': 'المعالج والذاكرة',
    'Keep them in the pill while playing': 'يفضلوا ظاهرين في الشريط وانت بتلعب',
    'Island opacity': 'شفافية الجزيرة',
    'Music folder': 'مجلد الموسيقى',
    'Could not reach the themes service: the Pro themes are listed but cannot be applied right now': 'مش قادر أوصل لخدمة الثيمات: الثيمات المدفوعة ظاهرة بس مش هتتطبق دلوقتي',
    'Sign in, or enter an activation code, to apply one': 'سجّل دخول أو اكتب كود تفعيل عشان تطبّق واحد',
    'Choose': 'اختار',
    'Clear': 'مسح',
    'No folder yet. The island plays its own music from a folder you pick here.': 'مفيش مجلد لسه. الجزيرة بتشغّل موسيقاها من مجلد تختاره من هنا.',
    'That folder is gone: pick another one.': 'المجلد مش موجود: اختار غيره.',
    'no audio or video in it': 'مفيش فيه صوت ولا فيديو',
    'files': 'ملف',
    'How solid the island is while playing': 'قد إيه الجزيرة مصمتة وانت بتلعب',
    'Version': 'الإصدار',
    'Pro': 'برو',
    'Nova Pro': 'Finish Island برو',
    'The paid themes, three saved themes of your own, and the new card shapes': 'الثيمات المدفوعة، و3 ثيمات من صنعك، وأشكال الكارت الجديدة',
    'Get Pro': 'احصل على برو',
    'Have an activation code?': 'لديك كود تفعيل؟',
    'Enter the email you subscribed with and the code': 'أدخل الإيميل اللي اشتركت بيه والكود',
    'Activate': 'تفعيل',
    'Check for updates': 'البحث عن تحديثات',
    'A new version is ready': 'فيه إصدار جديد',
    'Update downloaded - press Update now; the app closes and reopens on': 'التحديث اتنزل — اضغط «حدّث الآن»، والتطبيق هيقفل ويفتح على',
    'You have the latest version': 'عندك آخر إصدار',
    'Report a problem': 'الإبلاغ عن مشكلة',
    'Copies the error log and the app details': 'بينسخ سجل الأخطاء وبيانات التطبيق',
    'Copy': 'نسخ',
    'Follow us': 'تابعنا',
    'GitHub': 'GitHub',
    'The original project': 'المشروع الأصلي',
    'This build is free, with no ads': 'النسخة دي مجانية ومن غير إعلانات',
  };
  const lang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'en');
  const t = (s) => (lang() === 'ar' ? AR[s] || s : s);

  // ---- the strip ------------------------------------------------------------------------------
  const ICONS = {
    general: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-2.9 1.2V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-2.9-1.2l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1A1.7 1.7 0 0 0 3 15H3a2 2 0 1 1 0-4h.1A1.7 1.7 0 0 0 4.6 8L4.5 8a2 2 0 1 1 2.8-2.8l.1.1A1.7 1.7 0 0 0 10 4.6V4a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 2.9 1.2l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1A1.7 1.7 0 0 0 21 11h.1a2 2 0 1 1 0 4H21Z"/>',
    island: '<rect x="2" y="7" width="20" height="10" rx="5"/>',
    'themes-page': '<path d="M12 22a10 10 0 1 1 10-10c0 2.8-2.2 4-4.5 4H15a2 2 0 0 0-1.5 3.3A1.6 1.6 0 0 1 12 22Z"/><circle cx="7.5" cy="10.5" r="1.2"/><circle cx="12" cy="7" r="1.2"/><circle cx="16.5" cy="10.5" r="1.2"/>',
    faith: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>',
    alerts: '<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.94 1.94 0 0 0 3.4 0"/>',
    matches: '<circle cx="12" cy="12" r="9.5"/><path d="M12 7.5l4.3 3.1-1.6 5H9.3l-1.6-5ZM12 7.5V2.6M16.3 10.6l4.8-1.5M14.7 15.6l2.9 4M9.3 15.6l-2.9 4M7.7 10.6 2.9 9.1"/>',
    connections: '<path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7L12 5"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7L12 19"/>',
    plugins: '<path d="M19.4 13.6a2.4 2.4 0 1 0 0-3.2H18V7a1 1 0 0 0-1-1h-3.4V4.6a2.4 2.4 0 1 0-3.2 0V6H7a1 1 0 0 0-1 1v3.4H4.6a2.4 2.4 0 1 0 0 3.2H6V17a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1v-3.4Z"/>',
    games: '<path d="M7 12h4M9 10v4M15.5 12h.01M17.5 14h.01"/><rect x="2" y="6" width="20" height="12" rx="4"/>',
    dock: '<rect x="2" y="13" width="7" height="7" rx="2"/><rect x="10" y="13" width="7" height="7" rx="2"/><rect x="18" y="13" width="4" height="7" rx="2"/><rect x="2" y="4" width="20" height="6" rx="3"/>',
    about: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>',
    // (3.3.78) Pro: a four-point sparkle, the shape a paid tier usually wears
    'pro-page': '<path d="M12 2.6l2.3 6.4 6.4 2.3-6.4 2.3L12 21.4l-2.3-7.8-6.4-2.3 6.4-2.3z"/>',
    support: '<path d="M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5C2 10.8 3.5 12.5 5 14l7 7Z"/>',
    credits: '<rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/>',
  };
  // (3.3.77) About is the last tab: Support and Credits are gone, so they are not built at all
  // (3.3.97) Plugins is a section again: the strip is built from this list alone, so a page that is
  // not named here never gets a tab however present it is in the document. That is why the import
  // button was unreachable even after the removal above was taken out.
  // (3.6.8) the Dock page is gone with the dock itself; the code below stays for the later pass
  const ORDER = ['general', 'island', 'themes-page', 'faith', 'matches', 'alerts', 'games', 'connections', 'plugins', 'pro-page', 'about'];

  const labelOf = (p) => (p.querySelector('h1')?.textContent || p.id).trim();

  function strip() {
    let nav = document.getElementById('sections');
    if (!nav) {
      nav = document.createElement('div');
      nav.id = 'sections';
      nav.className = 'sections';
      nav.setAttribute('role', 'tablist');
      const bar = document.querySelector('.topbar');
      bar ? bar.after(nav) : content.before(nav);
    }
    nav.textContent = '';
    for (const id of ORDER) {
      const page = document.getElementById(id);
      if (!page) continue;
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'sec';
      b.dataset.section = id;
      b.setAttribute('role', 'tab');
      b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[id] || ICONS.general}</svg>`;
      const name = document.createElement('b');
      name.className = 'sec-name';
      name.textContent = t(labelOf(page));
      b.append(name);
      // (3.3.38) an icon on its own says nothing until you hover it
      b.title = name.textContent;
      b.setAttribute('aria-label', name.textContent);
      b.addEventListener('click', () => open(id));
      nav.append(b);
    }
    paint();
  }

  function paint() {
    const on = document.querySelector('.page.on')?.id;
    // (3.3.97) one page on screen, said in the only way no other layer can overrule: the stylesheet
    // hides every page, the old two-tab pass hides the ones it does not know, and Plugins is one of
    // those. An inline display on the page that is open settles it.
    for (const p of document.querySelectorAll('.page')) {
      // the page keeps its own hidden attribute from prefs.js, and one of the stylesheet's own rules
      // hides a page with !important: only an important inline display settles which page is shown
      p.hidden = p.id !== on;
      if (p.id === on) p.style.setProperty('display', 'block', 'important');
      else p.style.removeProperty('display');
    }
    for (const b of document.querySelectorAll('#sections .sec')) {
      const on_ = b.dataset.section === on;
      b.classList.toggle('on', on_);
      b.setAttribute('aria-selected', String(on_));
    }
  }

  function open(id) {
    const page = document.getElementById(id);
    if (!page) return;
    const find = document.getElementById('find');
    if (find && find.value) { find.value = ''; find.dispatchEvent(new Event('input')); }
    document.body.classList.remove('searching');
    // (3.3.97) the strip and the old two-tab pass both decide what is on screen, and the second one
    // hides every page that is not in its tab: the page opened here is marked for both, so a section
    // the tabs never knew about (Plugins) is really shown instead of being selected and invisible.
    for (const p of document.querySelectorAll('.page')) {
      const on = p === page;
      p.classList.toggle('on', on);
      p.classList.toggle('tab-on', on);
      p.hidden = !on;
      if (on) p.style.setProperty('display', 'block', 'important');
      else p.style.removeProperty('display');
    }
    try { localStorage.setItem('prefs-page', id); } catch {}
    content.scrollTop = 0;
    paint();
  }


  // ---- (3.3.74) the licence and the source ------------------------------------------------
  // Two things live here and nowhere else when the admin switch is off:
  //   · the legal line: what this build is, the licence, and where the source is. Permanent.
  //   · an admin switch that hides the source name and its link from the rest of the interface.
  //     Off means the Credits page and the row that points at it are hidden, and the About screen
  //     is the only place the licence and the source live.
  // the nav entry and the Credits page are marked here, at runtime, so the build's own page
  // patches (which rewrite that markup) are left alone
  // (3.3.75) the Credits page and its nav entry are gone: the notice lives on About, with no links
  // and no follow-us block around it. Removed here, at runtime, so the build's own page patches
  // (which rewrite that markup) keep matching.
  function markSource() {
    // (3.3.77) the Credits page, its nav entry and its tab are gone
    const nav = document.querySelector('a[data-page="credits"]');
    if (nav) nav.remove();
    const sec = document.getElementById('credits');
    if (sec) sec.remove();
    const tab = document.querySelector('.tabs [data-tab="credits"]');
    if (tab) tab.remove();
    // (3.3.77) and the Support section goes the same way: the section, its nav entry and its tab
    // icon, removed from the page rather than hidden, so nothing brings it back on a tab or a
    // language switch. The licence lives in NOTICE and LICENSE in the repository.
    const snav = document.querySelector('a[data-page="support"]');
    if (snav) snav.remove();
    const ssec = document.getElementById('support');
    if (ssec) ssec.remove();
    const stab = document.querySelector('.tabs [data-tab="support"]');
    if (stab) stab.remove();
    // (3.3.96) Plugins stays. 3.3.80 removed the nav entry, the page and its tab from the document,
    // which is why the section was nowhere in the app - the import button was being deleted with it
    // on every open. The section now always shows: the list says when it cannot be read.
  }
  function applySource(f) {
    markSource();
    const on = !f || f.showSource !== false;
    document.body.classList.toggle('no-source', !on);
  }
  async function isAdmin() {
    try {
      const r = await window.prefs.acctCall({ path: '/api/me' });
      return !!(r && r.body && r.body.admin);
    } catch {
      return false;
    }
  }
  function legal() {
    const page = document.getElementById('about');
    if (!page || page.querySelector('#about-legal')) return;
    const g = document.createElement('div');
    g.className = 'group';
    g.id = 'about-legal';
    const h = document.createElement('h2');
    put(h, 'Licence and source');
    const card = document.createElement('div');
    card.className = 'card';
    const box = document.createElement('div');
    box.className = 'about-legal';
    const b = document.createElement('b');
    put(b, 'Finish Island is built on Nova Island');
    const l1 = document.createElement('small');
    put(l1, 'GNU General Public License v3. The original copyright notices stay in the source.');
    // the notice, in his own words, the same text as NOTICE in the repository
    const n1 = document.createElement('small');
    n1.textContent = 'Original Project:';
    const n2 = document.createElement('small');
    n2.textContent = 'Copyright © 2026 Nova Island by AmerTech.';
    const n3 = document.createElement('small');
    n3.textContent = 'Redesign and Original Contributions:';
    const n4 = document.createElement('small');
    n4.textContent = 'Copyright © 2026 Ahmed Rabie.';
    const n5 = document.createElement('small');
    n5.textContent = 'Licensed under GNU GPL v3.0.';
    const l2 = document.createElement('small');
    l2.textContent = 'github.com/NOVA-TECH-KIT/nova-island · GPL v3';
    const l3 = document.createElement('small');
    l3.textContent = 'github.com/ahmedgared/finish-island';
    box.append(b, n1, n2, n3, n4, n5);
    card.append(box);
    g.append(h, card);
    page.append(g);
  }
  async function adminRow() {
    const page = document.getElementById('about');
    if (!page || page.querySelector('#about-source-sw')) return;
    if (!(await isAdmin())) return;
    const g = document.createElement('div');
    g.className = 'group';
    const h = document.createElement('h2');
    put(h, 'Admin');
    const card = document.createElement('div');
    card.className = 'card';
    const r = document.createElement('div');
    r.className = 'row';
    r.id = 'about-source-sw';
    const txt = document.createElement('div');
    txt.className = 'txt';
    const b = document.createElement('b');
    put(b, 'Show the source name in the interface');
    const small = document.createElement('small');
    put(small, 'Off hides the source name and its link everywhere except this screen');
    txt.append(b, small);
    const input = document.createElement('input');
    input.type = 'checkbox';
    input.className = 'sw';
    window.prefs.general().then((f) => { input.checked = !f || f.showSource !== false; });
    input.addEventListener('change', () => {
      window.prefs.setFeatures({ showSource: input.checked });
      applySource({ showSource: input.checked });
    });
    r.append(txt, input);
    card.append(r);
    g.append(h, card);
    page.append(g);
  }
  // (3.3.75) the interface carries no legal block for now: he is designing where it goes. The
  // notice itself lives in NOTICE and LICENSE in the repository, which is what covers the build.
  // One line to bring it back, on the About screen, exactly as it was.
  const SHOW_LEGAL = false;
  if (SHOW_LEGAL) {
    const sourceTimer = setInterval(() => {
      if (!document.getElementById('about')) return;
      clearInterval(sourceTimer);
      legal();
      adminRow();
    }, 400);
  }
  window.prefs.general().then(applySource).catch(() => applySource({}));

  // ---- the About page -------------------------------------------------------------------------
  function row(html) {
    const d = document.createElement('div');
    d.className = 'row';
    d.innerHTML = html;
    return d;
  }

  // the words this file writes, kept so a language switch can re-letter them where they stand
  function put(el, key) {
    el.dataset.key = key;
    el.textContent = t(key);
    return el;
  }
  function relabel() {
    for (const el of document.querySelectorAll('#about [data-key]')) el.textContent = t(el.dataset.key);
  }

  // ---- (3.3.77) Pro, read from the account ----------------------------------------------
  // One answer, shared by everything that mentions subscribing: 'entitled', 'free', or 'unknown'
  // until the service has spoken. Unknown behaves like free, so nothing is hidden on a guess.
  let proState = 'free';
  const proListeners = new Set();
  let proParked = null;
  const proPaint = () => {
    if (proState === 'entitled') {
      // the subscribe panel goes, and so does the hint line that counts the paid themes
      for (const el of document.querySelectorAll('#pro-box, #pro-hint')) {
        if (el.id === 'pro-box') proParked = el;
        el.remove();
      }
      return;
    }
    // signed out or free: the panel comes back, in the Pro section
    const page = document.getElementById('pro-page');
    if (proParked && page && !document.getElementById('pro-box')) { page.append(proParked); proParked = null; }
    proHint();
  };
  // (3.3.80) the app enforces this too: features.rs keeps a Pro switch as it was set but hands out
  // its default unless the account is entitled, so a Pro feature cannot work on a free account.
  const pushEntitled = (on) => { try { window.prefs?.setFeatures?.({ entitled: on }); } catch {} };
  function setProState(next) {
    if (next === proState) return;
    proState = next;
    pushEntitled(next === 'entitled');
    for (const f of proListeners) { try { f(next === 'entitled'); } catch {} }
    proPaint();
    gatePro();
  }
  async function readPro() {
    let f = null;
    try { f = await window.prefs?.features?.(); } catch {}
    if (!f || !f.acctToken) { setProState('free'); return; }
    try {
      const r = await window.prefs.acctCall({ path: '/api/me', body: null, token: f.acctToken });
      // an unreachable service keeps what we last knew: no wording flips on a network blip
      if (!r || r.status !== 200) return;
      const e = r.body && r.body.entitlement;
      setProState(e && e.active ? 'entitled' : 'free');
    } catch { /* keep the last known state */ }
  }
  // ---- (3.3.80) the Pro switches -----------------------------------------------------------------
  // A Pro row keeps its badge and stays visible. Pressing it while the account is not entitled
  // says in Arabic why, and offers the way there: never a switch that flips and does nothing.
  const PRO_FEATURES = ['clickOnly'];
  function proWhy(row) {
    let why = row.querySelector('.pro-why');
    if (!why) {
      why = document.createElement('small');
      why.className = 'pro-why';
      row.append(why);
    }
    why.textContent = lang() === 'ar'
      ? 'دي ميزة برو — سجّل دخول بحساب مشترك، أو فعّل كود، من قسم برو.'
      : 'This is a Pro feature - sign in on a subscribed account, or enter a code, in the Pro section.';
    if (!why.querySelector('button')) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'btn';
      b.textContent = lang() === 'ar' ? 'افتح قسم برو' : 'Open Pro';
      b.addEventListener('click', () => open('pro-page'));
      why.append(' ', b);
    }
  }
  function gatePro() {
    const locked = proState !== 'entitled';
    for (const input of document.querySelectorAll('[data-feature]')) {
      if (!PRO_FEATURES.includes(input.dataset.feature)) continue;
      const row = input.closest('.row');
      if (!row) continue;
      row.classList.toggle('pro-locked', locked);
      if (input.dataset.proHooked) continue;
      input.dataset.proHooked = '1';
      input.addEventListener('click', (e) => {
        if (proState === 'entitled') return;
        e.preventDefault();
        e.stopImmediatePropagation();
        input.checked = !input.checked;
        proWhy(row);
      }, true);
    }
  }

  // (3.3.81) one prompt, used by every Pro control: the card shapes, the imported theme and the
  // paid themes. It says why in Arabic and takes the person to the Pro section.
  window.__finishPro = {
    entitled: () => proState === 'entitled',
    open: () => open('pro-page'),
    prompt: (what) => {
      const msg = lang() === 'ar'
        ? `${what || 'ده'} من حاجات برو — اشترك أو فعّل كود من قسم برو عشان يفتح.`
        : `${what || 'This'} is part of Pro - subscribe or enter a code in the Pro section to open it.`;
      open('pro-page');
      const page = document.getElementById('pro-page');
      if (!page) return;
      let line = document.getElementById('pro-prompt');
      if (!line) {
        line = document.createElement('div');
        line.id = 'pro-prompt';
        line.className = 'pro-prompt';
        page.insertBefore(line, page.children[1] || null);
      }
      line.textContent = msg;
      setTimeout(() => line.scrollIntoView({ block: 'center', behavior: 'smooth' }), 80);
    },
  };

  // the panel is built later by its own file: catch it when it lands
  const proWatch = new MutationObserver(() => { if (proState === 'entitled') proPaint(); });

  // ---- (3.3.78) the Pro section --------------------------------------------------------------
  // One place for everything about the account: who is signed in, the sign-in and the sign-out,
  // the activation code and the plan. Support used to own a tab like this; this one takes it.
  // The two cards are built by their own files on the Themes page, so they are moved here rather
  // than written again: one implementation, one entry point.
  function proPage() {
    if (document.getElementById('pro-page')) return;
    const page = document.createElement('section');
    page.id = 'pro-page';
    page.className = 'page';
    const h1 = document.createElement('h1');
    put(h1, 'Pro');
    page.append(h1);
    const lead = document.createElement('p');
    lead.className = 'lead';
    lead.textContent = lang() === 'ar'
      ? 'حسابك واشتراكك في مكان واحد: الدخول، الكود، والخطة.'
      : 'Your account and your plan in one place: the sign-in, the code, and the plan.';
    page.append(lead);
    const aboutPage = document.getElementById('about');
    aboutPage ? aboutPage.before(page) : content.append(page);

    const move = () => {
      for (const id of ['acct-box', 'pro-box']) {
        if (id === 'pro-box' && proState === 'entitled') continue;
        const el = document.getElementById(id);
        if (el && el.parentElement !== page) page.append(el);
      }
    };
    move();
    new MutationObserver(move).observe(document.body, { childList: true, subtree: true });
  }

  function about() {
    if (document.getElementById('about')) return;
    const page = document.createElement('section');
    page.id = 'about';
    page.className = 'page';
    page.innerHTML = '<h1></h1>';
    put(page.querySelector('h1'), 'About');
    const g1 = document.createElement('div');
    g1.className = 'group';
    const head = document.createElement('div');
    head.className = 'about-head';
    head.innerHTML = '<span class="logo" aria-hidden="true"><i></i></span>';
    const ht = document.createElement('div');
    ht.className = 'txt';
    const name = document.createElement('b');
    name.textContent = 'Finish Island';
    // (3.3.75) the publisher of this build, under the app's own name
    const pub = document.createElement('small');
    pub.id = 'about-pub';
    pub.textContent = 'Ahmed Rabie';
    const ver = document.createElement('small');
    ver.id = 'about-ver';
    ver.textContent = (lang() === 'ar' ? 'الإصدار' : 'Version') + ' …';
    ht.append(name, pub, ver);
    head.append(ht);
    g1.append(head);

    // (3.3.78) the Pro row and the activation row are not here any more: the account, the
    // sign-in, the code and the plan live in the Pro section and nowhere else.
    page.append(g1);

    const g2 = document.createElement('div');
    g2.className = 'group';
    const upd = document.getElementById('update-check-row');
    if (upd) g2.append(upd);
    const report = row(`<div class="txt"><b data-key="Report a problem"></b><small data-key="Copies the error log and the app details"></small></div>`);
    const copy = document.createElement('button');
    copy.className = 'btn';
    put(copy, 'Copy');
    copy.addEventListener('click', () => document.getElementById('copy-report')?.click());
    report.append(copy);
    g2.append(report);
    page.append(g2);

    // (3.3.76) the follow-us block is gone from the About screen: no GitHub button, no
    // original-project button, nothing around the notice.


    // the update-notes panel belongs under the update row it was written for
    const panel = document.getElementById('un-panel');
    if (panel && panel.parentElement === document.getElementById('update-check-row')?.parentElement) {
      // it is already a sibling of the row, and both moved together
    }
    content.append(page);
    relabel();
    window.prefs?.general?.().then((g) => {
      const v = document.getElementById('about-ver');
      if (v && g?.version) v.textContent = `${t('Version')} ${g.version}`;
    });
  }

  // ---- the Dock page (3.4.0) -------------------------------------------------------------------
  // Four settings, each his to change and each applied without a restart: where the dock sits,
  // which apps it holds, whether it hides itself, and how big it is. They are the same four keys
  // the dock window reads (dockOn, dockEdge, dockApps, dockAutoHide, dockSize in features.json).
  function dockPage(features) {
    // (3.6.8) the dock is out of the product: its page is never built
    if (true) return;
    if (document.getElementById('dock')) return;
    const page = document.createElement('section');
    page.id = 'dock';
    page.className = 'page';
    const h1 = document.createElement('h1');
    put(h1, 'Dock');
    page.append(h1);

    const sw = (key, title, note, on) => {
      const r = document.createElement('label');
      r.className = 'row';
      const txt = document.createElement('div');
      txt.className = 'txt';
      const b = document.createElement('b');
      put(b, title);
      txt.append(b);
      if (note) {
        const small = document.createElement('small');
        put(small, note);
        txt.append(small);
      }
      const input = document.createElement('input');
      input.type = 'checkbox';
      input.className = 'sw';
      input.checked = !!on;
      input.addEventListener('change', () => window.prefs.setFeatures({ [key]: input.checked }));
      r.append(txt, input);
      return r;
    };

    const segRow = (title, note, key, current, options) => {
      const r = document.createElement('div');
      r.className = 'row';
      const txt = document.createElement('div');
      txt.className = 'txt';
      const b = document.createElement('b');
      put(b, title);
      txt.append(b);
      if (note) {
        const small = document.createElement('small');
        put(small, note);
        txt.append(small);
      }
      const seg = document.createElement('div');
      seg.className = 'seg';
      seg.setAttribute('role', 'radiogroup');
      for (const [value, label] of options) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.setAttribute('role', 'radio');
        put(btn, label);
        btn.setAttribute('aria-checked', String((current || options[0][0]) === value));
        btn.addEventListener('click', () => {
          window.prefs.setFeatures({ [key]: value });
          for (const o of seg.querySelectorAll('button')) o.setAttribute('aria-checked', String(o === btn));
        });
        seg.append(btn);
      }
      r.append(txt, seg);
      return r;
    };

    const g1 = document.createElement('div');
    g1.className = 'group';
    const c1 = document.createElement('div');
    c1.className = 'card';
    c1.append(sw('dockOn', 'The dock', 'One row of widgets and app tiles at the edge of the screen', features.dockOn !== false));
    c1.append(segRow('Where it sits', 'The bottom of the screen, or under the island', 'dockEdge', features.dockEdge, [['bottom', 'Bottom of the screen'], ['island', 'Under the island']]));
    c1.append(segRow('Which apps', 'What the tiles hold', 'dockApps', features.dockApps, [['openFirst', 'Open first'], ['open', 'Open only'], ['all', 'Every pinned app']]));
    c1.append(sw('dockAutoHide', 'Hide by itself', 'It goes away 2.5 s after the pointer leaves it, and never while you are on it', features.dockAutoHide !== false));
    c1.append(segRow('Size', 'The height of the dock and its tiles', 'dockSize', features.dockSize, [['sm', 'Small'], ['md', 'Medium'], ['lg', 'Large']]));
    // (3.5.0) the dock as the taskbar: off by default, and only for the bottom edge
    c1.append(sw('dockTaskbar', 'Be the taskbar', 'Takes the bottom edge: the strip is reserved so maximised windows stop above it, and the Windows taskbar goes on auto-hide. Bottom edge only. Off by default.', features.dockTaskbar === true));
    g1.append(c1);
    page.append(g1);

    const p = document.createElement('p');
    p.className = 'note';
    put(p, 'Ctrl+Alt+D shows or hides the dock. Drag a tile to move it: the order is kept.');
    const p2 = document.createElement('p');
    p2.className = 'note';
    put(p2, 'Turning "Be the taskbar" off puts the Windows taskbar back exactly as it was, and the screen space with it.');
    page.append(p2);
    page.append(p);

    content.append(page);
    relabel();
    strip();
  }

  // ---- the Games page (3.3.38) ----------------------------------------------------------------
  // Every row here changes what the island does while a game is up. Nothing is a placeholder: the
  // detection is in nova-app/game.rs, the behaviour is in renderer.js, and each row is one of the
  // six settings that drive it.
  function gamesPage(features) {
    if (document.getElementById('games')) return;
    const page = document.createElement('section');
    page.id = 'games';
    page.className = 'page';
    const h1 = document.createElement('h1');
    put(h1, 'Games');
    page.append(h1);

    const sw = (key, title, note, on) => {
      const r = document.createElement('label');
      r.className = 'row';
      const txt = document.createElement('div');
      txt.className = 'txt';
      const b = document.createElement('b');
      put(b, title);
      txt.append(b);
      if (note) {
        const small = document.createElement('small');
        put(small, note);
        txt.append(small);
      }
      const input = document.createElement('input');
      input.type = 'checkbox';
      input.className = 'sw';
      input.checked = !!on;
      input.addEventListener('change', () => window.prefs.setFeatures({ [key]: input.checked }));
      r.append(txt, input);
      return r;
    };

    const g1 = document.createElement('div');
    g1.className = 'group';
    const c1 = document.createElement('div');
    c1.className = 'card';
    c1.append(sw('gameMode', 'Game mode', 'A fullscreen window in front counts as a game', features.gameMode !== false));
    // what it does about it
    const actionRow = document.createElement('div');
    actionRow.className = 'row';
    const at = document.createElement('div');
    at.className = 'txt';
    const ab = document.createElement('b');
    put(ab, 'While playing');
    at.append(ab);
    const seg = document.createElement('div');
    seg.className = 'seg';
    seg.setAttribute('role', 'radiogroup');
    for (const [value, key] of [['compact', 'Shrink the island'], ['dot', 'A dot only']]) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.setAttribute('role', 'radio');
      put(btn, key);
      const on = (features.gameAction || 'compact') === value;
      btn.setAttribute('aria-checked', String(on));
      btn.addEventListener('click', () => {
        window.prefs.setFeatures({ gameAction: value });
        for (const b of seg.querySelectorAll('button')) b.setAttribute('aria-checked', String(b === btn));
      });
      seg.append(btn);
    }
    actionRow.append(at, seg);
    c1.append(actionRow);
    g1.append(c1);
    page.append(g1);

    const g2 = document.createElement('div');
    g2.className = 'group';
    const c2 = document.createElement('div');
    c2.className = 'card';
    c2.append(sw('gameQuiet', 'Mute the island', 'No download, network or battery cards while a game is up', features.gameQuiet !== false));
    c2.append(sw('gameSlow', 'Update less often', 'The clock and the slides change far less while playing', features.gameSlow !== false));
    c2.append(sw('gameStats', 'CPU and memory', 'Keep them in the pill while playing', features.gameStats !== false));
    // opacity
    const opRow = document.createElement('div');
    opRow.className = 'row';
    const ot = document.createElement('div');
    ot.className = 'txt';
    const ob = document.createElement('b');
    put(ob, 'Island opacity');
    const os = document.createElement('small');
    put(os, 'How solid the island is while playing');
    ot.append(ob, os);
    const stepper = document.createElement('div');
    stepper.className = 'stepper';
    const minus = document.createElement('button');
    minus.type = 'button';
    minus.textContent = '−';
    const out = document.createElement('output');
    const plus = document.createElement('button');
    plus.type = 'button';
    plus.textContent = '+';
    let value = Number(features.gameOpacity) || 92;
    const show = () => { out.textContent = `${value}%`; };
    const set = (v) => { value = Math.min(100, Math.max(40, v)); show(); window.prefs.setFeatures({ gameOpacity: value }); };
    minus.addEventListener('click', () => set(value - 10));
    plus.addEventListener('click', () => set(value + 10));
    show();
    stepper.append(minus, out, plus);
    opRow.append(ot, stepper);
    c2.append(opRow);
    g2.append(c2);
    page.append(g2);

    // where the page goes: after Alerts, where the strip lists it
    const alerts = document.getElementById('alerts');
    if (alerts && alerts.parentElement) alerts.after(page);
    else content.append(page);
    strip(); // the page exists now, so the strip can list it
    relabel();
  }

  // ---- the music folder (3.3.40) ---------------------------------------------------------------
  // The island's own player needs one folder to play. This row picks it, shows it, and can forget
  // it; the choice is a setting, so it survives updates, and a folder that vanished says so.
  function folderRow() {
    if (document.getElementById('music-folder-row')) return;
    const island = document.getElementById('island');
    const card = island?.querySelector('.group .card') || island?.querySelector('.card');
    if (!card) return;
    const r = document.createElement('div');
    r.className = 'row';
    r.id = 'music-folder-row';
    const txt = document.createElement('div');
    txt.className = 'txt';
    const b = document.createElement('b');
    put(b, 'Music folder');
    const small = document.createElement('small');
    small.id = 'music-folder-path';
    txt.append(b, small);
    const btns = document.createElement('div');
    btns.className = 'seg';
    const pick = document.createElement('button');
    pick.type = 'button';
    pick.id = 'music-folder-pick';
    put(pick, 'Choose');
    const clear = document.createElement('button');
    clear.type = 'button';
    put(clear, 'Clear');
    btns.append(pick, clear);
    r.append(txt, btns);
    card.append(r);

    const show = (v) => {
      small.textContent =
        !v || !v.folder
          ? t('No folder yet. The island plays its own music from a folder you pick here.')
          : v.state === 'missing'
            ? t('That folder is gone: pick another one.')
            : v.state === 'empty'
              ? `${v.folder} · ${t('no audio or video in it')}`
              : `${v.folder} · ${v.tracks.length} ${t('files')}`;
      clear.hidden = !v || !v.folder;
    };
    window.prefs?.musicList?.().then(show);
    pick.addEventListener('click', () => window.prefs?.musicPick?.('pick').then(show));
    clear.addEventListener('click', () => window.prefs?.musicPick?.('clear').then(show));
  }
  window.prefs?.features?.().then(folderRow);
  window.prefs?.features?.().then(gamesPage);
  window.prefs?.features?.().then(dockPage);
  // (3.3.41) the themes page opens with the grid, the way the reference page does; the account box,
  // the import row and the Pro panel keep their place in the file but follow the grid
  const tp = document.getElementById('themes-page');
  const grid = tp?.querySelector('#themes')?.closest('.group');
  if (tp && grid) {
    const head = [tp.querySelector('h1'), tp.querySelector('.lead')].filter(Boolean);
    const after = [...tp.children].filter((c) => !head.includes(c) && c !== grid);
    tp.append(...after);
  }

  // (3.3.44) a line at the top so the paid themes cannot be missed: it says how many there are and
  // takes you to them. Signed out, the count is still real - the section lists all of them.
  function proHint() {
    const page = document.getElementById('themes-page');
    const lead = page?.querySelector('.lead');
    if (!page || !lead || document.getElementById('pro-hint')) return;
    const line = document.createElement('button');
    line.type = 'button';
    line.id = 'pro-hint';
    line.className = 'pro-hint';
    line.innerHTML = '<span class="pro-chip">PRO</span><span class="pro-hint-text"></span>';
    const set = () => {
      const n = document.querySelectorAll('#premium-themes .th-card').length;
      const ar = lang() === 'ar';
      line.querySelector('.pro-hint-text').textContent = ar
        ? `${n || 8} ثيمات مدفوعة تحت — اضغط تشوفها`
        : `${n || 8} paid themes below — tap to see them`;
    };
    set();
    line.addEventListener('click', () => {
      document.getElementById('premium-box')?.scrollIntoView({ block: 'center', behavior: 'smooth' });
    });
    lead.after(line);
    // the count arrives with the paid list
    const box = document.getElementById('premium-box');
    if (box) new MutationObserver(set).observe(box, { childList: true, subtree: true });
  }
  // (3.3.50) the taskbar follows the theme, if he turns it on. The two limits are written on the
  // row itself: no custom corner radius, and transparency is on or off rather than a strength.
  function taskbarRow() {
    const page = document.getElementById('themes-page');
    const lead = page?.querySelector('.lead');
    if (!page || !lead || document.getElementById('tb-row')) return;
    const row = document.createElement('div');
    row.id = 'tb-row';
    row.className = 'tb-row';
    row.innerHTML = '<div class="tb-txt"><b></b><small></small></div>' +
      '<button type="button" class="tb-switch" role="switch" aria-checked="false"><i></i></button>';
    lead.after(row);
    const on = () => !!window.__tbOn;
    const paint = () => {
      row.querySelector('b').textContent = lang() === 'ar' ? 'تلوين شريط المهام مع الثيم' : 'Tint the taskbar with the theme';
      row.querySelector('small').textContent = lang() === 'ar'
        ? 'اللون والشفافية يتبعوا الثيم. الشفافية تشتغل أو لأ، ومفيش تحكم في درجة التمويه، والحواف المدورة هي بتاعة ويندوز ١١ ومش بتتغير.'
        : 'Colour and transparency follow the theme. Transparency is on or off (no blur strength), and the rounded corners are Windows 11 own and cannot be changed.';
      const sw = row.querySelector('.tb-switch');
      sw.classList.toggle('on', on());
      sw.setAttribute('aria-checked', on() ? 'true' : 'false');
      sw.disabled = !!window.__tbBusy;
    };
    const themeColor = () => {
      // (3.6.55) the selected theme's own preview stage, not the pinned body
      const stage = document.querySelector('.th-card[aria-checked="true"] .th-stage') || document.body;
      const v = getComputedStyle(stage).getPropertyValue('--th-prev').trim()
        || getComputedStyle(stage).getPropertyValue('--th-bg').trim();
      return /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.test(v) ? v : '#22232b';
    };
    const applyNow = async () => {
      window.__tbBusy = true;
      paint();
      // (3.3.100) the light/dark sense is the colour's own luminance, decided in the app: this page's
      // guess ("does the body carry th-light") was wrong for his theme, and the bar was told to be
      // light while the theme was dark
      const r = await window.prefs.taskbarTheme({ action: 'set', transparency: true, color: themeColor() });
      window.__tbBusy = false;
      paint();
      const small = row.querySelector('small');
      if (r && r.tint === false && small) {
        small.textContent = lang() === 'ar'
          ? 'اللون اتطبق من إعدادات ويندوز، والتلوين المباشر مش متاح على النسخة دي من ويندوز.'
          : 'The colour went in through Windows settings; the direct tint is not available on this Windows build.';
      }
      return r;
    };
    row.querySelector('.tb-switch').addEventListener('click', async () => {
      window.__tbOn = !on();
      window.prefs.setFeatures({ taskbarTheme: on() });
      if (on()) await applyNow();
      else { await window.prefs.taskbarTheme({ action: 'restore' }); paint(); }
    });
    paint();
    document.addEventListener('theme:applied', () => { if (on()) applyNow(); });
    window.__tbPaint = paint;
  }
  // (3.3.51) mirroring Windows notifications: off by default, and Windows asks once for permission
  function notifRow() {
    const page = document.getElementById('themes-page');
    const tb = document.getElementById('tb-row');
    if (!page || !tb || document.getElementById('nf-row')) return;
    const row = document.createElement('div');
    row.id = 'nf-row';
    row.className = 'tb-row';
    row.innerHTML = '<div class="tb-txt"><b></b><small></small></div>' +
      '<button type="button" class="tb-switch" role="switch" aria-checked="false"><i></i></button>';
    tb.after(row);
    const on = () => !!window.__nfOn;
    const paint = (extra) => {
      row.querySelector('b').textContent = lang() === 'ar' ? 'مرايا إشعارات ويندوز في الجزيرة' : 'Mirror Windows notifications in the island';
      const base = lang() === 'ar'
        ? 'إشعارات تيليجرام وواتساب تظهر ككروت جوه الجزيرة، وتقدر تفتح التطبيق أو تمسح الإشعار. مفيش رد من جوه الجزيرة لأن ويندوز مش بيسمح بملء خانة الرد، ومقفولة وقت اللعب.'
        : 'Telegram and WhatsApp notifications show as cards inside the island, and you can open the app or dismiss the notification. There is no reply from inside the island because Windows gives no way to fill the reply field. It stays quiet while a game is up.';
      row.querySelector('small').textContent = extra ? `${base} ${extra}` : base;
      const sw = row.querySelector('.tb-switch');
      sw.classList.toggle('on', on());
      sw.setAttribute('aria-checked', on() ? 'true' : 'false');
    };
    row.querySelector('.tb-switch').addEventListener('click', async () => {
      window.__nfOn = !on();
      window.prefs.setFeatures({ notifMirror: on() });
      if (!on()) { paint(); return; }
      const a = await window.prefs.notifAccess(true);
      const st = (a && a.status) || 'error';
      paint(st === 'allowed'
        ? (lang() === 'ar' ? 'ويندوز وافق على القراءة.' : 'Windows allowed the app to read them.')
        : st === 'denied'
          ? (lang() === 'ar' ? 'ويندوز رفض الإذن، وتقدر تسمحه من إعدادات ويندوز › الخصوصية › الإشعارات.' : 'Windows refused: allow it in Windows Settings › Privacy › Notifications.')
          : (lang() === 'ar' ? `حالة الإذن: ${st}` : `Permission: ${st}`));
    });
    paint();
  }
  readPro();
  gatePro();
  window.prefs?.onFeatures?.(() => { gatePro(); readPro(); });
  proWatch.observe(document.body, { childList: true, subtree: true });

  window.prefs?.features?.().then((f) => {
    window.__tbOn = !!(f && f.taskbarTheme);
    window.__nfOn = !!(f && f.notifMirror);
    taskbarRow();
    notifRow();
  });

  about();
  proPage();
  strip();
  // (3.6.57) opened from the capsule's Pro tab: land on the Pro section
  if (location.hash === '#pro-page') open('pro-page');
  // the pages write their own words when the language changes: the strip follows
  for (const b of document.querySelectorAll('[data-lang]')) {
    b.addEventListener('click', () => setTimeout(() => { relabel(); strip(); }, 0));
  }
  // (3.3.37) the paid themes really are paid: they carry the chip, on the heading that says so
  const chipPremium = () => {
    const box = document.getElementById('premium-box');
    const head = box?.querySelector('.txt b');
    if (!head || head.querySelector('.pro-chip')) return;
    const chip = document.createElement('span');
    chip.className = 'pro-chip';
    chip.textContent = 'PRO';
    head.append(chip);
  };
  chipPremium();
  setTimeout(chipPremium, 800);

  // the search box shows matching rows from every page: the strip follows what is on screen
  document.getElementById('find')?.addEventListener('input', () => paint());

  // the old column of pages is still in the file (patches add a link to it) but never shown
  const side = document.querySelector('.side');
  if (side) side.style.display = 'none';

  // the line at the end that says nothing needs saving by hand
  if (!document.getElementById('autosave')) {
    const foot = document.createElement('p');
    foot.className = 'autosave';
    foot.id = 'autosave';
    foot.textContent = lang() === 'ar' ? 'التغييرات بتتحفظ أول ما تعملها' : 'Changes are saved as you make them';
    content.append(foot);
  }
})();
