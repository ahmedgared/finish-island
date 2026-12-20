// (3.3.26/3.3.27) Settings › Themes: your account, your password, and the themes the plan unlocks.
//
// The service decides everything: this page asks /api/me and /api/themes, shows what came back, and
// when a premium theme is unlocked it fetches that theme's css and hands it to the same "your own
// theme" path the imported files use. A locked theme's css is refused by the service with 403, so
// nothing is unlocked by editing this page.
//
// Text is written in English and translated here (the Settings window follows prefsLang), because
// the Arabic pass in prefs-i18n.js only reaches text the page itself wrote.
(() => {
  const page = document.getElementById('themes-page');
  if (!page || !window.prefs?.acctCall) return;

  const AR = {
    'Your account': 'حسابك',
    'Not signed in. Sign in to see what your plan unlocks.': 'مش داخل — سجل دخول عشان تعرف اشتراكك بيفتح إيه.',
    'Email': 'الإيميل',
    'Password': 'كلمة السر',
    'Sign in': 'دخول',
    'Create an account': 'حساب جديد',
    'Forgot the password': 'نسيت كلمة السر',
    'Sign out': 'خروج',
    'Change password': 'تغيير كلمة السر',
    'Current password': 'كلمة السر الحالية',
    'New password': 'كلمة السر الجديدة',
    'Save': 'حفظ',
    'Cancel': 'إلغاء',
    'Signed in': 'تم الدخول',
    'Password changed': 'كلمة السر اتغيرت',
    'Password needs 8 characters and a number': 'كلمة السر لازم 8 حروف على الأقل وفيها رقم',
    'Could not reach the service': 'مش قادر أوصل للسيرفيس',
    'Paid themes': 'ثيمات مدفوعة',
    '3 downloads': '٣ تنزيلات',
    '2h 15m left': 'باقي ٢س ١٥د',
    'The service could not be reached': 'مفيش اتصال بالسيرفر',
    'No connection to the service: the Pro themes are listed but cannot be applied right now': 'مفيش اتصال بالسيرفر: الثيمات المدفوعة ظاهرة بس مش هتتطبق دلوقتي',
    'Test the connection': 'اختبر الاتصال',
    'Network report': 'تقرير الشبكة',
    'no answer': 'مفيش رد',
    'Advanced': 'متقدم',
    'Service address': 'عنوان السيرفر',
    'Use the default': 'استخدم الافتراضي',
    'Saved': 'اتحفظ',
    'Trying…': 'بيحاول…',
    'Connected': 'الاتصال شغال',
    // (3.3.44) the states a signed-out or offline user can land in
    'Could not reach the themes service: the Pro themes are listed but cannot be applied right now': 'مش قادر أوصل لخدمة الثيمات: الثيمات المدفوعة ظاهرة بس مش هتتطبق دلوقتي',
    'Sign in, or enter an activation code, to apply one': 'سجّل دخول أو اكتب كود تفعيل عشان تطبّق واحد',
    'This theme needs a live plan': 'الثيم ده محتاج اشتراك ساري',
    'Unlocked by your plan': 'مفتوح باشتراكك',
    'Theme applied': 'الثيم اتطبق',
    'Could not fetch it': 'مش قادر أجيبه',
    'Unlocked by your plan': 'بتتفتح باشتراكك',
    'Sign in to see what your plan unlocks': 'سجل دخول عشان تعرف اشتراكك',
    'Locked': 'مقفول',
    'Unlocked': 'مفتوح',
    'This theme needs a live plan': 'الثيم ده محتاج اشتراك ساري',
    'Pro': 'برو',
    'No plan yet': 'مفيش اشتراك',
    'Lifetime': 'مدى الحياة',
    '3 months': '3 شهور',
    '3 months, ended': '3 شهور — منتهي',
    'until': 'لحد',
    'Theme applied': 'الثيم اتفعّل',
    'Not signed in: sign in from Settings > Themes, then tap the theme again': 'مش داخل بحساب — سجّل دخول من الإعدادات › المظاهر، وبعدها دوس على المظهر تاني',
    'Your session has ended: sign in again, then tap the theme': 'الجلسة انتهت — سجّل دخول تاني وبعدها دوس على المظهر',
    'Your plan is not active: activate it with a code or your account': 'اشتراكك مش ساري — فعّله بكود أو من حسابك',
    'No connection to the themes service: try again in a moment': 'مفيش اتصال بخدمة المظاهر — جرّب تاني بعد شوية',
    'This theme is not in the service any more': 'المظهر ده مش موجود في الخدمة خلاص',
    'Could not fetch the theme': 'مش قادر أجيب المظهر من الخدمة',
    'The theme file was refused: the service sent a format this version does not recognise': 'ملف المظهر مرفوض — الخدمة بعتت صيغة الإصدار ده مش فاهمها',
    'Could not fetch it': 'مش قادر أجيبه',
    'Account created. Sign in.': 'الحساب اتكريت — دوس دخول',
    'If that address has an account, the owner sends a code.': 'لو الإيميل مسجّل هيوصلك كود من صاحب التطبيق',
    'Go Pro': 'اشترك برو',
    'Pro unlocks: the paid themes, three saved themes of your own, and the new card shapes as they come.': 'برو بيفتح: الثيمات المدفوعة، و3 ثيمات من صنعك محفوظة، وأشكال الكارت الجديدة أول ما تنزل.',
    'Ask the owner to open it for you - payment happens with him, not inside the app.': 'اطلب من صاحب التطبيق يفعّلها لك — الدفع بيتم معاه، مش جوه التطبيق.',
    'The four paid themes: Mirage, Lotus, Carbon, Pharaoh': 'الثيمات المدفوعة الأربعة: سراب، لوتس، كربون، فرعون',
    'Every new Pro theme, from the day it ships': 'كل ثيم برو جديد من أول يوم ينزل',
    'The new card shapes, when they land': 'أشكال الكارت الجديدة أول ما تنزل',
    'Your plan is live. Everything above is yours.': 'اشتراكك شغال — كل اللي فوق ليك.',
  };
  let lang = 'ar';
  const t = (s) => (lang === 'ar' ? (AR[s] || s) : s);

  const CSS = `
  #acct-box .acct { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 12px; }
  #acct-box .acct-field { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  #acct-box .acct-field label { font-size: 12px; color: var(--text-3, #8a8f98); margin: 0; }
  #acct-box .acct-field input {
    width: 100%; box-sizing: border-box; padding: 9px 12px; border-radius: 10px;
    border: 1px solid var(--stroke, rgba(255,255,255,.14)); background: rgba(255,255,255,.06);
    color: var(--text-1, #fff); font: inherit; font-size: 13.5px; direction: ltr; text-align: left;
  }
  #acct-box .acct-field input:focus { outline: none; border-color: rgba(255,255,255,.34); background: rgba(255,255,255,.1); }
  #acct-box .acct-btns { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 12px; }
  #acct-box .acct-msg { display: block; margin-top: 8px; font-size: 12px; color: var(--text-3, #8a8f98); min-height: 16px; }
  @media (max-width: 640px) { #acct-box .acct { grid-template-columns: 1fr; } }`;
  const style = document.createElement('style');
  style.textContent = CSS;
  document.head.append(style);

  const box = document.createElement('div');
  box.className = 'group';
  box.id = 'acct-box';
  const premium = document.createElement('div');
  premium.className = 'group';
  premium.id = 'premium-box';
  premium.hidden = true;
  const lead = page.querySelector('p.lead');
  lead?.after(box);
  box.after(premium);

  const $ = (id) => document.getElementById(id);
  let features = {};
  let entitlement = null;
  // (3.3.83) the service's own words when this machine is not the one the plan is bound to
  let deviceNote = '';

  function render() {
    const signed = !!features.acctToken;
    const plan = !entitlement || !entitlement.plan
      ? t('No plan yet')
      : entitlement.plan === 'lifetime'
        ? t('Lifetime')
        : entitlement.active ? t('3 months') : t('3 months, ended');
    // (3.3.85) a lifetime plan reads as a gold chip with no date beside it: there is no end to show
    const life = !!(entitlement && entitlement.active && entitlement.plan === 'lifetime');
    const state = signed
      ? `${features.acctEmail} · ${life ? `<span class="life-chip">${t('Lifetime')}</span>` : plan}${!life && entitlement && entitlement.expires_at ? ' · ' + t('until') + ' ' + entitlement.expires_at.slice(0, 10) : ''}${deviceNote ? `<br><span style="color:#ff8296">${deviceNote}</span>` : ''}`
      : t('Not signed in. Sign in to see what your plan unlocks.');
    box.innerHTML = `
      <div class="row"><div class="txt"><b>${t('Your account')}</b><small id="acct-state">${state}</small></div>
        <!-- (3.3.79) signed out, the card had a lone Sign in up here and the same three actions
             under the fields: two ways to do one thing. The header button now exists only to sign
             out, and the fields carry the single row of actions. -->
        ${signed ? `<button class="btn" id="acct-toggle">${t('Sign out')}</button>` : ''}</div>
      <div id="acct-form" ${signed ? 'hidden' : ''}>
        <div class="acct">
          <div class="acct-field"><label for="acct-email">${t('Email')}</label><input id="acct-email" type="email" autocomplete="username" value="${features.acctEmail || ''}"></div>
          <div class="acct-field"><label for="acct-pass">${t('Password')}</label><input id="acct-pass" type="password" autocomplete="current-password"></div>
        </div>
        <div class="acct-btns">
          <button class="btn accent" id="acct-login">${t('Sign in')}</button>
          <button class="btn" id="acct-signup">${t('Create an account')}</button>
          <button class="btn" id="acct-recover">${t('Forgot the password')}</button>
        </div>
        <small class="acct-msg" id="acct-msg"></small>
        <!-- (3.3.46) a way to see whether the service answers from this line, and what it said -->
        <div class="acct-btns"><button class="btn" id="acct-test">${t('Test the connection')}</button><button class="btn" id="acct-diag">${t('Network report')}</button><button class="btn" id="acct-adv-open">${t('Advanced')}</button></div>
        <pre id="acct-diag-out" hidden dir="ltr" style="margin:10px 0 0;padding:10px 12px;border-radius:10px;background:rgba(0,0,0,.32);border:1px solid rgba(255,255,255,.12);font:12px/1.55 ui-monospace,Consolas,monospace;white-space:pre-wrap;user-select:text;-webkit-user-select:text"></pre>
        <!-- (3.3.46) an address to try first, for a line that blocks the default one -->
        <div id="acct-adv" hidden>
          <div class="acct">
            <div class="acct-field"><label for="acct-base">${t('Service address')}</label><input id="acct-base" type="url" placeholder="https://…" value="${features.acctBase || ''}"></div>
          </div>
          <div class="acct-btns"><button class="btn accent" id="acct-base-save">${t('Save')}</button><button class="btn" id="acct-base-clear">${t('Use the default')}</button></div>
          <small class="acct-msg" id="acct-base-msg"></small>
        </div>
        <small class="acct-msg" id="acct-trouble" hidden></small>
      </div>
      <div id="acct-pass-box" ${signed ? '' : 'hidden'}>
        <div class="acct-btns"><button class="btn" id="acct-pass-open">${t('Change password')}</button></div>
        <div id="acct-pass-form" hidden>
          <div class="acct">
            <div class="acct-field"><label for="acct-cur">${t('Current password')}</label><input id="acct-cur" type="password" autocomplete="current-password"></div>
            <div class="acct-field"><label for="acct-new">${t('New password')}</label><input id="acct-new" type="password" autocomplete="new-password"></div>
          </div>
          <div class="acct-btns">
            <button class="btn accent" id="acct-pass-save">${t('Save')}</button>
            <button class="btn" id="acct-pass-cancel">${t('Cancel')}</button>
          </div>
        </div>
        <small class="acct-msg" id="acct-pass-msg"></small>
      </div>`;
    wire();
  }

  const say = (id, text) => { const el = $(id); if (el) el.textContent = text || ''; };

  // (3.3.46) the last thing the service answered, or the exact way it failed: which address was
  // tried and what it said. Shown under the account box so a bad line can be diagnosed from a
  // screenshot instead of a guess.
  let lastTrouble = '';
  // (3.3.48) The page fetches the service itself first: the webview uses the same network stack the
  // browser does, so it reaches what the app's native WinHTTP path could not. The native call stays
  // as the fallback for a page fetch that is blocked (CORS, offline).
  const SERVICE = 'https://finish-island-accounts.finish-island.workers.dev';
  async function viaPage(path, body) {
    const base = (features.acctBase || '').trim().replace(/\/$/, '') || SERVICE;
    const headers = { 'content-type': 'application/json' };
    if (features.acctToken) headers.authorization = `Bearer ${features.acctToken}`;
    const ctl = new AbortController();
    const timer = setTimeout(() => ctl.abort(), 12000);
    try {
      const res = await fetch(base + path, {
        method: body ? 'POST' : 'GET',
        headers,
        body: body ? JSON.stringify(body) : undefined,
        credentials: 'omit',
        signal: ctl.signal,
      });
      const text = await res.text();
      let parsed = null;
      try { parsed = JSON.parse(text); } catch { parsed = null; }
      return { status: res.status, body: parsed, css: res.headers.get('content-type')?.startsWith('text/css') ? text : undefined, host: 'page' };
    } finally {
      clearTimeout(timer);
    }
  }
  // (3.3.90) a theme stylesheet always goes through the app itself, never the page's own fetch: the
  // app saves the sheet and every window links it, so a 6.5 MB pack is never carried as a string
  // across the page bridge (which is what dropped it before).
  async function callNative(path, body) {
    try {
      return await window.prefs.acctCall({ path, body: body || null, token: features.acctToken || '' });
    } catch (e) {
      return { status: 0, error: 'call failed', detail: String(e && e.message ? e.message : e) };
    }
  }
  async function call(path, body) {
    let r = null;
    try {
      r = await viaPage(path, body || null);
    } catch (e) {
      const why = e && e.name === 'AbortError' ? 'page fetch timed out' : String(e && e.message ? e.message : e);
      r = { status: 0, error: 'page fetch failed', detail: why };
    }
    if (!r || r.status === 0) {
      let n = null;
      try {
        n = await window.prefs.acctCall({ path, body: body || null, token: features.acctToken || '' });
      } catch (e) {
        n = { status: 0, error: 'call failed', detail: String(e && e.message ? e.message : e) };
      }
      if (n && n.status) r = n;
      else if (r) r.detail = `${r.detail || ''} · native: ${(n && (n.detail || n.error)) || 'no answer'}`;
    }
    r = r || { status: 0, error: 'no answer' };
    lastTrouble = r.status === 0 ? (r.detail || r.error || 'unreachable') : '';
    const box = document.getElementById('acct-trouble');
    if (box) {
      box.hidden = !lastTrouble;
      box.textContent = lastTrouble ? `${t('The service could not be reached')}: ${lastTrouble}` : '';
    }
    return r;
  }

  function wire() {
    $('acct-adv-open')?.addEventListener('click', () => {
      const box = document.getElementById('acct-adv');
      if (box) box.hidden = !box.hidden;
    });
    $('acct-base-save')?.addEventListener('click', () => {
      const v = ($('acct-base')?.value || '').trim();
      window.prefs.setFeatures({ acctBase: v });
      features = { ...features, acctBase: v };
      say('acct-base-msg', t('Saved'));
      call('/api/themes');
    });
    $('acct-base-clear')?.addEventListener('click', () => {
      window.prefs.setFeatures({ acctBase: '' });
      features = { ...features, acctBase: '' };
      const el = $('acct-base');
      if (el) el.value = '';
      say('acct-base-msg', t('Saved'));
    });
    // (3.3.48) the whole network story as selectable text, so one screenshot or a copy carries it
    $('acct-diag')?.addEventListener('click', async () => {
      const pre = document.getElementById('acct-diag-out');
      if (!pre) return;
      pre.hidden = false;
      pre.textContent = t('Trying…');
      let text = '';
      try {
        const r = await window.prefs.netDiag();
        text = (r && r.text) || t('no answer');
      } catch (e) {
        text = `${t('no answer')}: ${e && e.message ? e.message : e}`;
      }
      pre.textContent = text;
    });
    $('acct-test')?.addEventListener('click', async () => {
      say('acct-msg', t('Trying…'));
      const r = await call('/api/themes');
      say('acct-msg', r.status === 200 ? `${t('Connected')} · ${r.host || ''}` : '');
      if (r.status !== 200) {
        const box = document.getElementById('acct-trouble');
        if (box) { box.hidden = false; box.textContent = `${t('The service could not be reached')}: ${r.detail || r.error || '?'}`; }
        say('acct-msg', '');
      }
    });
    $('acct-toggle')?.addEventListener('click', async () => {
      if (features.acctToken) {
        await call('/api/logout', {});
        window.prefs.setFeatures({ acctToken: '', acctEmail: '' });
        features = { ...features, acctToken: '', acctEmail: '' };
        entitlement = null;
        render();
        paintPremium();
      } else {
        const f = $('acct-form');
        if (f) f.hidden = !f.hidden;
        $('acct-pass')?.focus();
      }
    });

    $('acct-login')?.addEventListener('click', async () => {
      const r = await call('/api/login', { email: $('acct-email').value, password: $('acct-pass').value });
      if (r.status === 200 && r.body?.token) {
        window.prefs.setFeatures({ acctToken: r.body.token, acctEmail: r.body.email });
        features = { ...features, acctToken: r.body.token, acctEmail: r.body.email };
        await refresh();
      } else {
        say('acct-msg', (r.body && r.body.error) || t('Could not reach the service'));
      }
    });

    $('acct-signup')?.addEventListener('click', async () => {
      const r = await call('/api/signup', { email: $('acct-email').value, password: $('acct-pass').value });
      say('acct-msg', r.status === 201 ? t('Account created. Sign in.') : ((r.body && r.body.error) || t('Could not reach the service')));
    });

    $('acct-recover')?.addEventListener('click', async () => {
      await call('/api/recover', { email: $('acct-email').value });
      say('acct-msg', t('If that address has an account, the owner sends a code.'));
    });

    $('acct-pass-open')?.addEventListener('click', () => {
      const f = $('acct-pass-form');
      if (f) f.hidden = !f.hidden;
    });
    $('acct-pass-cancel')?.addEventListener('click', () => {
      const f = $('acct-pass-form');
      if (f) f.hidden = true;
      say('acct-pass-msg', '');
    });
    $('acct-pass-save')?.addEventListener('click', async () => {
      const r = await call('/api/password', { current: $('acct-cur').value, password: $('acct-new').value });
      if (r.status === 200) {
        say('acct-pass-msg', t('Password changed'));
        $('acct-cur').value = '';
        $('acct-new').value = '';
        const f = $('acct-pass-form');
        if (f) f.hidden = true;
        // the service signs every other device out on a password change, so this one keeps working
        await refresh();
      } else {
        say('acct-pass-msg', (r.body && r.body.error) || t('Could not reach the service'));
      }
    });
  }

  // (3.3.44) The paid set is part of the page for everyone. It used to be hidden when the service
  // answered with nothing - offline, a bad token, a slow network - and then a signed-out user saw
  // no Pro at all. Now the names are always there, and only applying one is locked.
  const PAID_NAMES = [['mirage', 'سراب'], ['lotus', 'لوتس'], ['carbon', 'كربون'], ['pharaoh', 'فرعون'], ['nujum', 'نجوم'], ['ward', 'ورد'], ['bahr', 'بحر'], ['yasmin', 'ياسمين'], ['jamal', 'جمل'], ['qitta', 'قطة'], ['mawj', 'موج']];

  // (3.3.58) every card is drawn by its own theme. The service serves one stylesheet holding each
  // theme's css rescoped to a shop card, so the grid never shows a palette copied into this page.
  let previewsLoaded = false;
  async function loadPreviews() {
    if (previewsLoaded) return;
    previewsLoaded = true;
    try {
      const r = await call('/api/theme-previews');
      if (r.status !== 200 || !r.css) { previewsLoaded = false; return; }
      // this page's CSP allows no inline style, so the sheet is constructed and adopted
      if ('adoptedStyleSheets' in document && typeof CSSStyleSheet === 'function') {
        window.__thPreviewSheet = window.__thPreviewSheet || new CSSStyleSheet();
        window.__thPreviewSheet.replaceSync(r.css);
        if (!document.adoptedStyleSheets.includes(window.__thPreviewSheet)) {
          document.adoptedStyleSheets = [...document.adoptedStyleSheets, window.__thPreviewSheet];
        }
      } else {
        let st = document.getElementById('theme-previews');
        if (!st) {
          st = document.createElement('style');
          st.id = 'theme-previews';
          document.head.append(st);
        }
        st.textContent = r.css;
      }
    } catch {
      previewsLoaded = false;
    }
  }

  async function paintPremium() {
    let r = { status: 0 };
    await loadPreviews();
    try { r = await call('/api/themes'); } catch { r = { status: 0 }; }
    const fromServer = Array.isArray(r.body?.premium) ? r.body.premium : [];
    const list = fromServer.length ? fromServer : PAID_NAMES.map(([id, name]) => ({ id, name, unlocked: false }));
    premium.hidden = false;
    const live = !!entitlement && entitlement.active;
    const offline = !fromServer.length;
    const note = offline
      ? t('No connection to the service: the Pro themes are listed but cannot be applied right now')
      : live
        ? t('Unlocked by your plan')
        : features.acctToken
          ? t('This theme needs a live plan')
          : t('Sign in, or enter an activation code, to apply one');
    premium.innerHTML = `<div class="txt"><b>${t('Paid themes')}</b><small id="premium-note">${note}</small></div>
      <div class="themes" id="premium-themes" style="margin-top:10px"></div>`;
    const grid = $('premium-themes');
    for (const item of list) {
      const b = document.createElement('button');
      b.className = 'th-card';
      b.setAttribute('role', 'radio');
      b.dataset.premium = item.id;
      b.setAttribute('aria-checked', 'false');
      // (3.3.59) a card is a miniature of the island in that theme: the tab strip with its active
      // tab in the theme's accent, the pill with a time (and the mascot, where the theme has one),
      // and a line of sample text. A coloured pill alone made every theme look like every other.
      b.innerHTML = `<span class="th-stage" data-theme="${item.id}">
          <span class="th-mini">
            <span class="th-bar"><i class="th-tab">↓</i><i class="th-tab">◷</i><i class="th-tab on">▤</i><i class="th-tab">✎</i><i class="th-tab">⚙</i></span>
            <span class="th-pill"><b>9:41</b><span>☀ 24°</span></span>
            <span class="th-txt" dir="${lang === 'ar' ? 'rtl' : 'ltr'}"><span class="th-txt-a">${t('3 downloads')}</span><span class="th-txt-d">·</span><span class="th-txt-b">${t('2h 15m left')}</span></span>
          </span>
        </span>
        <span class="th-meta"><b>${item.name || item.id}</b><small>${item.unlocked ? t('Unlocked') : t('Locked')}</small></span>`;
      // (3.3.60) a tap always answers. Before this, a theme that could not be applied said nothing
      // at all - no message, no change - and the app read as dead rather than as a locked theme.
      b.addEventListener('click', async () => {
        const why = (msg) => {
          say('premium-note', t(msg));
          // (3.3.81) a paid theme pressed without a live plan says so where the eye is, and takes
          // the person to the Pro section instead of leaving a line at the bottom of the page
          if (window.__finishPro && !window.__finishPro.entitled()) window.__finishPro.prompt('الثيم ده');
        };
        if (offline) { why('Could not reach the themes service: the Pro themes are listed but cannot be applied right now'); return; }
        if (!item.unlocked) {
          if (!features.acctToken) { why('Not signed in: sign in from Settings > Themes, then tap the theme again'); return; }
          const me = await call('/api/me');
          if (me.status === 401) { why('Your session has ended: sign in again, then tap the theme'); return; }
          if (me.status === 0) { why('No connection to the themes service: try again in a moment'); return; }
          const e = me.body && me.body.entitlement;
          if (me.status === 200 && me.body && me.body.device && me.body.device.message) { why(me.body.device.message); return; }
          if (me.status === 200 && e && !e.active) { why('Your plan is not active: activate it with a code or your account'); return; }
          why('This theme needs a live plan');
          return;
        }
        // (3.3.89) the version goes with the request: the service answers a pack too big for an
        // older build with the lighter sheet instead of one that build would drop in silence
        let ver = '';
        try { ver = ((await window.prefs.general()) || {}).version || ''; } catch {}
        const css = await callNative('/api/theme-css?id=' + encodeURIComponent(item.id) + (ver ? '&v=' + encodeURIComponent(ver) : ''));
        if (css.status === 403) { why('This theme needs a live plan'); return; }
        if (css.status === 404) { why('This theme is not in the service any more'); return; }
        if (css.status === 0) { why('No connection to the themes service: try again in a moment'); return; }
        if (css.status === 200 && css.applied) {
          // (3.3.90) the app fetched the sheet itself and linked it; nothing big came back here
          grid.querySelectorAll('.th-card').forEach((c) => c.setAttribute('aria-checked', String(c === b)));
          why('Theme applied');
          return;
        }
        if (css.status !== 200 || !css.css) { why('Could not fetch the theme'); return; }
        // (3.3.89) 10 MB is what the settings store keeps; say it out loud rather than apply a
        // stylesheet that would be dropped and leave the island painted as nothing
        if (css.css.length > 10 * 1024 * 1024) { why('الثيم ده أكبر من الحد المسموح (١٠ ميجا): مش هيتطبق'); return; }
        if (!/^\s*(\/\*[\s\S]*?\*\/\s*)*(\[data-theme=|body\[data-theme=)/.test(css.css)) {
          why('The theme file was refused: the service sent a format this version does not recognise');
          return;
        }
        window.prefs.setFeatures({ userTheme: item.id, userThemeCss: css.css, theme: 'custom' });
        grid.querySelectorAll('.th-card').forEach((c) => c.setAttribute('aria-checked', String(c === b)));
        why('Theme applied');
      });
      grid.append(b);
    }
  }

  async function refresh() {
    if (features.acctToken) {
      const me = await call('/api/me');
      if (me.status === 401) {
        window.prefs.setFeatures({ acctToken: '', acctEmail: '' });
        features = { ...features, acctToken: '', acctEmail: '' };
        entitlement = null;
      } else if (me.body) {
        entitlement = me.body.entitlement;
        deviceNote = (me.body.device && me.body.device.message) || '';
      }
    }
    render();
    await paintPremium();
  }

  function boot(f) {
    features = f || {};
    lang = features.prefsLang === 'en' ? 'en' : 'ar';
    refresh();
  }

  window.prefs.features().then(boot);
  window.prefs.onFeatures?.((f) => {
    if (!f) return;
    const wasLang = lang;
    features = f;
    lang = f.prefsLang === 'en' ? 'en' : 'ar';
    if (lang !== wasLang) render();
  });
})();
