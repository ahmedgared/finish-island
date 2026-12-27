// (3.3.28) The Pro page, in Settings › Themes.
//
// The shape: a header that says what Pro is, what it opens, the plans the owner set (three of them,
// with his prices - empty means he has not priced it yet and the page says so), then the line that
// payment happens outside the app and a code arrives, then "already subscribed?" with the email and
// the code. The code is checked by the service; this page never decides who is Pro.
(() => {
  const page = document.getElementById('themes-page');
  if (!page || !window.prefs?.acctCall) return;

  const AR = {
    'Pro': 'برو',
    'Finish Island Pro': 'Finish Island برو',
    'Everything the island can do, opened at once.': 'كل اللي الجزيرة تقدر تعمله، مفتوح مع بعضه.',
    'What Pro opens': 'برو بيفتح إيه',
    'The paid themes': 'الثيمات المدفوعة',
    'Import a .css file': 'استيراد ملف .css',
    'Adjust its colours with a live preview': 'تعديل ألوانه بمعاينة حية',
    'Keep three themes of your own': 'تحفظ ٣ ثيمات من صنعك',
    'The new card shapes': 'أشكال الكارت الجديدة',
    'As they land': 'أول ما تنزل',
    'Mirage, Lotus, Carbon, Pharaoh': 'سراب، لوتس، كربون، فرعون',
    'Every new Pro theme': 'كل ثيم برو جديد',
    'Four themes of their own: Mirage, Lotus, Carbon, Pharaoh.': 'أربع ثيمات لوحدهم: سراب، لوتس، كربون، فرعون.',
    'Every new Pro theme': 'كل ثيم برو جديد',
    'From the day it ships, without paying again.': 'من أول يوم ينزل، من غير ما تدفع تاني.',
    'New card shapes': 'أشكال الكارت الجديدة',
    'The new island shapes, as they land.': 'أشكال الجزيرة الجديدة أول ما تنزل.',
    'Three themes of your own': '٣ ثيمات من صنعك',
    'Keep three imported theme files instead of one.': 'تحفظ ٣ ملفات ثيم بدل واحد.',
    'Choose a plan': 'اختار الخطة',
    'Best value': 'الأفضل قيمة',
    'Price set by the owner': 'السعر في اللوحة',
    'per year': 'في السنة',
    'once': 'مرة واحدة',
    'for 3 months': 'لـ ٣ شهور',
    'Subscribe': 'اشترك',
    'Ask the owner to activate it': 'اطلب من صاحب التطبيق يفعّلها',
    'Payment happens outside the app, and the code arrives by email.': 'الدفع بيتم بره التطبيق، والكود بيوصلك على إيميلك.',
    'Already subscribed?': 'اشترك بالفعل؟',
    'The email you subscribed with': 'الإيميل اللي اشتركت بيه',
    'FNI-XXXXXX-XXXXXX': 'FNI-XXXXXX-XXXXXX',
    'Activate': 'تفعيل',
    'Your plan is live': 'اشتراكك شغال',
    'Code accepted. Your plan is live.': 'الكود اتحسب — اشتراكك شغال.',
    'No account with that address. Create one first, then activate.': 'مفيش حساب بالإيميل ده. اعمل حساب الأول وبعدين فعّل.',
    'That code is unknown.': 'الكود مش معروف.',
    'That code was already used.': 'الكود ده اتستخدم قبل كده.',
    'That code was made for another account. Ask the owner for a code for your address.': 'الكود ده متعمل لإيميل تاني — الكود مربوط بحساب واحد، اطلب من المالك كود لإيميلك.',
    'Could not reach the service.': 'مش قادر أوصل للسيرفيس.',
    'How to subscribe': 'إزاي تشترك',
    'Step 1 - transfer on Vodafone Cash': '١ — حوّل على فودافون كاش',
    'Step 2 - send the receipt from the subscription page': '٢ — ابعت الوصل من صفحة الاشتراك',
    'Step 3 - type the code and activate': '٣ — اكتب الكود وفعّله',
    'Copy the number': 'انسخ الرقم',
    'Copied': 'اتنسخ',
    'Open the subscription page': 'افتح صفحة الاشتراك',
    'Transfer the price of the plan you picked to this number, then send the receipt on the page - the owner checks it and sends you a code.':
      'حوّل سعر الخطة اللي اخترتها على الرقم ده، وبعدها ابعت الوصل من الصفحة — المالك يراجعه ويبعتلك كود.',
    'On the page: pick the plan, write the number you sent from and the amount, and upload the receipt.':
      'في الصفحة: اختار الخطة، اكتب الرقم اللي حوّلت منه والمبلغ، وارفع صورة الوصل.',
    'When the code arrives, type it here and it opens Pro on this device.': 'لما الكود يوصلك، اكتبه هنا ويفتح برو على الجهاز ده.',
  };
  let lang = 'ar';
  const t = (s) => (lang === 'ar' ? (AR[s] || s) : s);
  const $ = (id) => document.getElementById(id);
  let features = {};
  let plans = [];
  let chosen = 'lifetime';

  const box = document.createElement('div');
  box.className = 'group';
  box.id = 'pro-box';
  const lead = page.querySelector('p.lead');
  const acct = document.getElementById('acct-box');
  (acct || lead)?.after(box);

  // three named things, not a flat list of bullets
  const GROUPS = [
    ['Theme studio', 'استوديو الثيمات', ['Import a .css file', 'Adjust its colours with a live preview', 'Keep three themes of your own']],
    ['Island shapes', 'أشكال الجزيرة', ['The new card shapes', 'As they land']],
    ['Paid themes', 'الثيمات المدفوعة', ['Mirage, Lotus, Carbon, Pharaoh', 'Every new Pro theme']],
  ];


  function money(plan) {
    if (plan.price) return plan.price;
    return t('Price set by the owner');
  }

  function render() {
    const live = !!features.acctToken;
    box.innerHTML = `
      <div class="pro-head">
        <div class="pro-badge">✦ ${t('Pro')}</div>
        <h2>${t('Finish Island Pro')}</h2>
        <p>${t('Everything the island can do, opened at once.')}</p>
      </div>
      <div class="pro-groups">
        ${GROUPS.map(([en, ar, items]) => `<div class="pro-group">
          <h3>${lang === 'ar' ? ar : en}</h3>
          <ul>${items.map((i) => `<li>${t(i)}</li>`).join('')}</ul>
        </div>`).join('')}
      </div>
      <div class="pro-plans" role="radiogroup" aria-label="${t('Choose a plan')}">
        ${plans.map((p) => `
          <button class="pro-plan${p.id === chosen ? ' on' : ''}" role="radio" aria-checked="${p.id === chosen}" data-plan="${p.id}">
            ${p.id === 'lifetime' ? `<em>${t('Best value')}</em>` : ''}
            <b>${p.label}</b>
            <strong>${money(p)}</strong>
            <small>${p.note || ''}</small>
          </button>`).join('')}
      </div>
      <div class="acct-btns" style="margin:14px 0 4px"><button class="btn accent" id="pro-trial">${lang === 'ar' ? 'جرّب مجانًا 14 يوم — من غير إيميل ولا كلمة سر' : 'Try free for 14 days - no email, no password'}</button></div>
      <small class="acct-msg" id="pro-trial-msg"></small>
      <div class="pro-note" style="padding-top:16px;font-weight:600">${t('How to subscribe')}</div>
      <div style="padding:16px 0 2px"><b>${t('Step 1 - transfer on Vodafone Cash')}</b></div>
      <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin:0 0 6px">
        <code dir="ltr" style="font-size:17px;letter-spacing:.06em;padding:8px 12px;border-radius:10px;background:rgba(0,0,0,.28);border:1px solid rgba(255,255,255,.14)">01065480738</code>
        <button class="btn" id="pro-copy">${t('Copy the number')}</button>
        <small id="pro-copy-msg" class="acct-msg" style="margin:0"></small>
      </div>
      <div class="pro-note">${t('Transfer the price of the plan you picked to this number, then send the receipt on the page - the owner checks it and sends you a code.')}</div>
      <div style="padding:16px 0 2px"><b>${t('Step 2 - send the receipt from the subscription page')}</b></div>
      <div class="acct-btns"><button class="btn accent" id="pro-site">${t('Open the subscription page')}</button></div>
      <div class="pro-note">${t('On the page: pick the plan, write the number you sent from and the amount, and upload the receipt.')}</div>
      <div style="padding:16px 0 2px"><b>${t('Step 3 - type the code and activate')}</b></div>
      <div class="pro-note">${t('When the code arrives, type it here and it opens Pro on this device.')}</div>
      <div class="pro-redeem">
        <b>${t('Already subscribed?')}</b>
        <div class="acct">
          <div class="acct-field"><label for="pro-email">${t('The email you subscribed with')}</label><input id="pro-email" type="email" value="${features.acctEmail || ''}"></div>
          <div class="acct-field"><label for="pro-code">${t('Activate')}</label><input id="pro-code" type="text" placeholder="${t('FNI-XXXXXX-XXXXXX')}"></div>
        </div>
        <div class="acct-btns"><button class="btn" id="pro-redeem">${t('Activate')}</button></div>
        <small class="acct-msg" id="pro-msg">${live ? '' : ''}</small>
      </div>`;
    wire();
  }

  function wire() {
    box.querySelectorAll('.pro-plan').forEach((b) => b.addEventListener('click', () => {
      chosen = b.dataset.plan;
      render();
    }));
    $('pro-copy')?.addEventListener('click', async () => {
      const el = $('pro-copy-msg');
      try {
        await navigator.clipboard.writeText('01065480738');
        if (el) el.textContent = t('Copied');
      } catch {
        if (el) el.textContent = '01065480738';
      }
    });
    // (3.3.83) the page where the receipt is sent, straight from here: the whole flow on one screen
    $('pro-site')?.addEventListener('click', () => {
      try { window.prefs.openUrl?.('https://finish-island-accounts.finish-island.workers.dev/#sub'); } catch {}
    });
    $('pro-trial')?.addEventListener('click', async () => {
      const el = $('pro-trial-msg');
      const r = await window.prefs.acctCall({ path: '/api/trial', body: {}, token: '' });
      if (r && r.status === 200) {
        if (el) el.textContent = lang === 'ar' ? 'الفترة التجريبية اشتغلت — استمتع ببرو' : 'Your free trial is live';
        const token = (r.body && r.body.token) || '';
        if (token) window.prefs.setFeatures({ acctToken: token });
      } else if (el) {
        el.textContent = (r && r.body && r.body.error) || t('Could not reach the service.');
      }
    });
    $('pro-redeem')?.addEventListener('click', async () => {
      const email = ($('pro-email').value || '').trim();
      const code = ($('pro-code').value || '').trim();
      const r = await window.prefs.acctCall({ path: '/api/redeem', body: { email, code }, token: features.acctToken || '' });
      if (r && r.status === 200) {
        say(t('Code accepted. Your plan is live.'));
        // (3.3.84) the code is the sign-in too: the service hands back a session with it
        const token = (r.body && r.body.token) || '';
        window.prefs.setFeatures(token ? { acctEmail: email, acctToken: token } : { acctEmail: email });
      } else {
        const msg = (r && r.body && r.body.error) || t('Could not reach the service.');
        say(msg === 'الكود مش معروف' ? t('That code is unknown.')
          : msg.includes('اتستخدم') ? t('That code was already used.')
          : msg.includes('متعمل لإيميل') ? t('That code was made for another account. Ask the owner for a code for your address.')
          : msg.includes('مفيش حساب') ? t('No account with that address. Create one first, then activate.')
          : msg);
      }
    });
  }

  function say(text) { const el = $('pro-msg'); if (el) el.textContent = text || ''; }

  async function load() {
    // install counter: one ping per device, the site shows the total
    try { await window.prefs.acctCall({ path: '/api/install', body: {}, token: '' }); } catch {}
    const r = await window.prefs.acctCall({ path: '/api/plans', body: null, token: '' });
    plans = (r && r.body && r.body.plans) || [];
    render();
  }

  window.prefs.features().then((f) => {
    features = f || {};
    lang = features.prefsLang === 'en' ? 'en' : 'ar';
    load();
  });
  window.prefs.onFeatures?.((f) => {
    if (!f) return;
    const was = lang;
    features = f;
    lang = f.prefsLang === 'en' ? 'en' : 'ar';
    if (lang !== was) render();
  });
})();
