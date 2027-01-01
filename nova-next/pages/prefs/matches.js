// (3.6.67) Settings › الماتشات: the team and the leagues the island follows, and its
// alerts. The bridge (matches-get/set, team-search, match-pictures) was already in
// settings.rs from the Notchy port; the page itself was dropped, so Ahmed could not
// change the team or the leagues at all. Adapted from Notchy's prefs/matches.js,
// Arabic-first, in Finish Island's deep-green identity. Pictures come from the app,
// asked for the first time this page is on screen.
(() => {
  const api = window.prefs;
  const content = document.getElementById('content');
  if (!content || document.getElementById('matches')) return;

  const lang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'en');
  const T = {
    ar: {
      title: 'الماتشات',
      lead: 'اختار فريقك والدوريات اللي الجزيرة تتابعها. النتائج والمواعيد من ESPN والدوري المصري من 365Scores — مصادر مجانية، ممكن تتأخر أو تقف، والتنبيهات بتشتغل والبرنامج مفتوح بس.',
      on: 'إظهار الماتشات في الجزيرة',
      onSmall: 'تبويب «الماتشات» والتنبيهات',
      team: 'فريقك',
      change: 'غيّر الفريق',
      searchPh: 'ابحث عن فريق… الأهلي، برشلونة، Liverpool',
      search: 'ابحث',
      searching: 'جاري البحث…',
      failed: 'البحث فشل، اتأكد من النت وجرّب تاني',
      none: 'لا توجد نتائج',
      leagues: 'الدوريات اللي تتابعها',
      leaguesSmall: 'ماتشاتها بتظهر في تبويب الماتشات، والجدول بتاعها هناك',
      alerts: 'التنبيهات',
      goals: 'تنبيه الأهداف',
      goalsSmall: 'شريط الهدف لما فريقك يجيب جول',
      kickoff: 'تنبيه قبل المباراة',
      kickoffSmall: 'قبل ماتش فريقك بربع ساعة، والبرنامج مفتوح',
      saved: 'اتحفظ',
    },
    en: {
      title: 'Matches',
      lead: 'Choose your team and the leagues the island follows. Scores and fixtures come from ESPN, the Egyptian league from 365Scores — free feeds that can lag or stop, and alerts only work while the app is running.',
      on: 'Show matches in the island',
      onSmall: 'The Matches tab and its alerts',
      team: 'Your team',
      change: 'Change team',
      searchPh: 'Search for a team… Al Ahly, Barcelona, Liverpool',
      search: 'Search',
      searching: 'Searching…',
      failed: 'Search failed. Check your connection and try again.',
      none: 'No results',
      leagues: 'Leagues to follow',
      leaguesSmall: 'Their matches show in the Matches tab, with their standings',
      alerts: 'Alerts',
      goals: 'Goal alerts',
      goalsSmall: 'The goal banner when your team scores',
      kickoff: 'Kickoff reminder',
      kickoffSmall: 'A quarter of an hour before your team plays, while the app is running',
      saved: 'Saved',
    },
  };
  const t = (k) => T[lang()][k];

  const page = document.createElement('section');
  page.id = 'matches';
  page.className = 'page';
  page.innerHTML = `
    <h1 data-mt="title"></h1>
    <p class="lead" data-mt="lead"></p>
    <div class="group"><div class="card">
      <label class="row"><div class="txt"><b data-mt="on"></b><small data-mt="onSmall"></small></div>
        <input type="checkbox" class="sw" id="mt-on"></label>
    </div></div>
    <div class="group mt-more">
      <h2 data-mt="team"></h2>
      <div class="card">
        <div class="row mt-team-row">
          <img id="mt-pic" class="mt-crest" width="40" height="40" alt="">
          <b id="mt-name" data-no-i18n></b>
          <button type="button" class="btn" id="mt-change" data-mt="change"></button>
        </div>
        <div class="row field mt-find" id="mt-find" hidden>
          <input type="search" id="mt-q" spellcheck="false" autocomplete="off">
          <button type="button" class="btn" id="mt-go" data-mt="search"></button>
        </div>
        <div class="mt-results" id="mt-results" hidden></div>
      </div>
    </div>
    <div class="group mt-more">
      <h2 data-mt="leagues"></h2>
      <p class="lead" data-mt="leaguesSmall"></p>
      <div class="chips" id="mt-leagues"></div>
    </div>
    <div class="group mt-more">
      <h2 data-mt="alerts"></h2>
      <div class="card">
        <label class="row"><div class="txt"><b data-mt="goals"></b><small data-mt="goalsSmall"></small></div>
          <input type="checkbox" class="sw" id="mt-goals"></label>
        <label class="row"><div class="txt"><b data-mt="kickoff"></b><small data-mt="kickoffSmall"></small></div>
          <input type="checkbox" class="sw" id="mt-kickoff"></label>
      </div>
    </div>`;
  // before Alerts, where the strip's ORDER puts it
  const alerts = document.getElementById('alerts');
  alerts ? alerts.before(page) : content.append(page);

  const $ = (s) => page.querySelector(s);
  const [find, box, q] = ['#mt-find', '#mt-results', '#mt-q'].map($);
  let now = null;
  let pictured = false;

  function words() {
    page.querySelectorAll('[data-mt]').forEach((e) => { e.textContent = t(e.dataset.mt); });
    q.placeholder = t('searchPh');
    if (now) leagueNames();
  }
  function leagueNames() {
    page.querySelectorAll('#mt-leagues .chip').forEach((c) => {
      const league = now.all.find(([slug]) => slug === c.querySelector('input').value);
      if (league) c.querySelector('b').textContent = lang() === 'ar' ? league[3] : league[1];
    });
  }

  function show(v) {
    now = v;
    $('#mt-on').checked = v.on;
    $('#mt-goals').checked = v.goalAlerts !== false;
    $('#mt-kickoff').checked = v.kickoffAlerts !== false;
    page.querySelectorAll('.mt-more').forEach((e) => { e.hidden = !v.on; });
    if (!v.on) find.hidden = box.hidden = true;
    $('#mt-name').textContent = v.team[1];
    const chips = $('#mt-leagues');
    if (!chips.children.length) {
      chips.append(...v.all.map(([slug, name, id]) => {
        const c = document.createElement('label');
        c.className = 'chip mt-chip';
        c.innerHTML = '<input type="checkbox"><img width="20" height="20" alt=""><b></b>';
        c.querySelector('input').value = slug;
        c.querySelector('img').dataset.id = id;
        c.querySelector('b').textContent = name;
        return c;
      }));
      chips.addEventListener('change', () => set({ leagues: [...chips.querySelectorAll('input:checked')].map((i) => i.value) }));
      if (pictured) pictures(true, [...chips.querySelectorAll('img')]);
    }
    chips.querySelectorAll('input').forEach((i) => { i.checked = v.leagues.includes(i.value); });
    leagueNames();
  }
  async function set(v) {
    show(await api.setMatches(v));
    if (typeof saved === 'function') saved(t('saved'));
  }
  async function pictures(leagues, imgs) {
    if (!imgs.length) return;
    const got = await api.matchPictures(leagues, imgs.map((i) => i.dataset.id));
    // a team changed meanwhile has another number by now
    imgs.forEach((i) => { if (got && got[i.dataset.id]) i.src = got[i.dataset.id]; });
  }
  function team() {
    const pic = $('#mt-pic');
    pic.removeAttribute('src');
    pic.dataset.id = now.team[0];
    pictures(false, [pic]);
  }

  let searching = 0;
  async function search() {
    const text = q.value.trim();
    if (text.length < 2) return;
    const mine = ++searching;
    const say = (s) => { box.innerHTML = '<div class="mt-none"></div>'; box.firstChild.textContent = s; };
    box.hidden = false;
    say(t('searching'));
    const found = await api.searchTeam(text);
    if (mine !== searching) return;
    if (!found) return say(t('failed'));
    if (!found.length) return say(t('none'));
    box.replaceChildren(...found.map((teamRow) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'mt-result';
      b.dir = 'ltr';
      b.innerHTML = '<img width="24" height="24" alt=""><b data-no-i18n></b><span data-no-i18n></span>';
      b.querySelector('img').dataset.id = teamRow[0];
      b.querySelector('b').textContent = teamRow[1];
      b.querySelector('span').textContent = teamRow[2];
      b.addEventListener('click', async () => {
        find.hidden = box.hidden = true;
        q.value = '';
        await set({ team: [teamRow[0], teamRow[1]] });
        team();
      });
      return b;
    }));
    pictures(false, [...box.querySelectorAll('img')]);
  }

  $('#mt-on').addEventListener('change', (e) => set({ on: e.target.checked }));
  $('#mt-goals').addEventListener('change', (e) => set({ goalAlerts: e.target.checked }));
  $('#mt-kickoff').addEventListener('change', (e) => set({ kickoffAlerts: e.target.checked }));
  $('#mt-change').addEventListener('click', () => {
    find.hidden = !find.hidden;
    box.hidden = true;
    if (!find.hidden) q.focus();
  });
  $('#mt-go').addEventListener('click', search);
  q.addEventListener('keydown', (e) => { if (e.key === 'Enter') search(); });
  let debounce = null;
  q.addEventListener('input', () => {
    clearTimeout(debounce);
    debounce = setTimeout(search, 500);
  });
  for (const b of document.querySelectorAll('[data-lang]')) {
    b.addEventListener('click', () => setTimeout(words, 0));
  }
  words();

  if (api && api.matches) {
    api.matches().then((v) => {
      show(v);
      new IntersectionObserver((l, o) => {
        if (!l.some((e) => e.isIntersecting)) return;
        o.disconnect();
        pictured = true;
        team();
        pictures(true, [...page.querySelectorAll('#mt-leagues img')]);
      }).observe(page);
    });
  }
})();
