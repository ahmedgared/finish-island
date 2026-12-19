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
      <button class="btn accent pro-cta" id="pro-cta">${t('Subscribe')}${plans.find((p) => p.id === chosen)?.price ? ' · ' + plans.find((p) => p.id === chosen).price : ''}</button>
      <div class="pro-note">${t('Payment happens outside the app, and the code arrives by email.')}</div>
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
    $('pro-cta')?.addEventListener('click', () => {
      say(t('Ask the owner to activate it'));
    });
    $('pro-redeem')?.addEventListener('click', async () => {
      const email = ($('pro-email').value || '').trim();
      const code = ($('pro-code').value || '').trim();
      const r = await window.prefs.acctCall({ path: '/api/redeem', body: { email, code }, token: features.acctToken || '' });
      if (r && r.status === 200) {
        say(t('Code accepted. Your plan is live.'));
        window.prefs.setFeatures({ acctEmail: email });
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
