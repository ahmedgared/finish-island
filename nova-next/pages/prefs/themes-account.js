// (3.3.26) Settings › Themes: your account, and the themes it unlocks.
//
// The service decides everything: this page asks for /api/me and /api/themes, shows what came back,
// and when a premium theme is unlocked it fetches that theme's css and hands it to the same
// "your own theme" path the imported files use. A locked theme is not merely hidden here - the
// service refuses its css with 403, so nothing is unlocked by editing this page.
(() => {
  const page = document.getElementById('themes-page');
  if (!page || !window.prefs?.acctCall) return;
  const BASE = 'https://finish-island-accounts.finish-island.workers.dev';

  const box = document.createElement('div');
  box.className = 'group';
  box.id = 'acct-box';
  box.innerHTML = `
    <div class="row"><div class="txt"><b>حسابك</b><small id="acct-state">مش داخل</small></div>
      <button class="btn" id="acct-go">دخول</button></div>
    <div id="acct-form" hidden>
      <div class="row" style="margin-top:10px">
        <div><label>الإيميل</label><input id="acct-email" type="email" autocomplete="username"></div>
        <div><label>كلمة السر</label><input id="acct-pass" type="password" autocomplete="current-password"></div>
      </div>
      <div class="row" style="margin-top:8px">
        <button class="btn" id="acct-login">دخول</button>
        <button class="btn" id="acct-signup">حساب جديد</button>
        <button class="btn" id="acct-recover">نسيت كلمة السر</button>
      </div>
      <small id="acct-msg" style="display:block;margin-top:8px"></small>
    </div>`;
  const premium = document.createElement('div');
  premium.className = 'group';
  premium.id = 'premium-box';
  premium.hidden = true;
  premium.innerHTML = '<div class="txt"><b>ثيمات مدفوعة</b><small id="premium-note">بتتفتح بالاشتراك</small></div><div class="themes" id="premium-themes" style="margin-top:10px"></div>';

  const lead = page.querySelector('p.lead');
  lead?.after(box);
  box.after(premium);

  const $ = (id) => document.getElementById(id);
  const say = (t) => { const m = $('acct-msg'); if (m) m.textContent = t || ''; };
  let features = {};

  async function call(path, body) {
    const r = await window.prefs.acctCall({ path, body: body || null, token: features.acctToken || '' });
    return r || { status: 0, error: 'no answer' };
  }

  function paintState(ent) {
    const s = $('acct-state');
    if (!features.acctToken) { s.textContent = 'مش داخل — سجّل دخول عشان الثيمات المدفوعة'; return; }
    const plan = !ent || !ent.plan ? 'مفيش اشتراك' : ent.plan === 'lifetime' ? 'مدى الحياة' : (ent.active ? '3 شهور' : '3 شهور — منتهي');
    s.textContent = features.acctEmail + ' · ' + plan + (ent && ent.expires_at ? ' · لحد ' + ent.expires_at.slice(0, 10) : '');
  }

  async function paintPremium() {
    const r = await call('/api/themes');
    const list = r.body?.premium || [];
    if (!list.length) { premium.hidden = true; return; }
    premium.hidden = false;
    const grid = $('premium-themes');
    grid.innerHTML = '';
    for (const t of list) {
      const b = document.createElement('button');
      b.className = 'th-card';
      b.setAttribute('role', 'radio');
      b.dataset.premium = t.id;
      b.setAttribute('aria-checked', 'false');
      b.innerHTML = `<span class="th-stage" data-theme="${t.id}"><span class="th-pill"><b>9:41</b><span>☀ 24°</span></span></span>
        <span class="th-meta"><b>${t.name || t.id}</b><small>${t.unlocked ? 'مفتوح' : 'مقفول'}</small></span>`;
      b.addEventListener('click', async () => {
        if (!t.unlocked) { $('premium-note').textContent = 'الثيم ده محتاج اشتراك ساري — سجّل دخول أو فعّل اشتراكك'; return; }
        const css = await call('/api/theme-css?id=' + encodeURIComponent(t.id));
        if (css.status !== 200 || !css.css) { $('premium-note').textContent = 'مش قادر أجيب الثيم (' + (css.status || css.error) + ')'; return; }
        window.prefs.setFeatures({ userTheme: t.id, userThemeCss: css.css, theme: 'custom' });
        grid.querySelectorAll('.th-card').forEach((c) => c.setAttribute('aria-checked', String(c === b)));
        $('premium-note').textContent = 'الثيم ' + (t.name || t.id) + ' اتفعّل';
      });
      grid.append(b);
    }
    if (!features.acctToken) $('premium-note').textContent = 'سجّل دخول عشان تعرف اشتراكك';
  }

  async function refresh() {
    let ent = null;
    if (features.acctToken) {
      const me = await call('/api/me');
      if (me.status === 401) {
        window.prefs.setFeatures({ acctToken: '', acctEmail: '' });
        features = { ...features, acctToken: '', acctEmail: '' };
      } else if (me.body) {
        ent = me.body.entitlement;
      }
    }
    paintState(ent);
    await paintPremium();
  }

  $('acct-go').addEventListener('click', () => {
    const f = $('acct-form');
    f.hidden = !f.hidden;
    if (!f.hidden) { $('acct-email').value = features.acctEmail || ''; $('acct-pass').focus(); }
  });

  $('acct-login').addEventListener('click', async () => {
    const r = await call('/api/login', { email: $('acct-email').value, password: $('acct-pass').value });
    if (r.status === 200 && r.body?.token) {
      window.prefs.setFeatures({ acctToken: r.body.token, acctEmail: r.body.email });
      features = { ...features, acctToken: r.body.token, acctEmail: r.body.email };
      say('تم الدخول');
      $('acct-form').hidden = true;
      refresh();
    } else {
      say((r.body && r.body.error) || ('مش قادر أدخل (' + (r.status || r.error) + ')'));
    }
  });

  $('acct-signup').addEventListener('click', async () => {
    const r = await call('/api/signup', { email: $('acct-email').value, password: $('acct-pass').value });
    say(r.status === 201 ? 'الحساب اتكريت — دوس دخول' : ((r.body && r.body.error) || ('مش قادر (' + (r.status || r.error) + ')')));
  });

  $('acct-recover').addEventListener('click', async () => {
    const r = await call('/api/recover', { email: $('acct-email').value });
    say((r.body && r.body.note) || 'لو الإيميل مسجّل هيوصلك كود من صاحب التطبيق');
  });

  window.prefs.features().then((f) => { features = f || {}; refresh(); });
  window.prefs.onFeatures?.((f) => { if (f) { features = f; paintState(null); } });
})();
