// Pomodoro (3.3.17): the timer tab's face, the way the newest Nova shows it. 25 minutes of focus,
// a 5 minute break, a long break every fourth; ten blocks show where the cycle is. The plain
// countdown timer is still there behind "فتح".
(() => {
  const FOCUS = 25 * 60;
  const SHORT = 5 * 60;
  const LONG = 15 * 60;
  const BLOCKS = 10;
  const LONG_EVERY = 4;
  const KEY = 'finish.pomodoro';

  const $d = $('#pm-digits');
  if (!$d) return;
  const play = $('#pm-play');
  const bar = $('#pm-bar');
  const nextEl = $('#pm-next');

  const LEN = { focus: FOCUS, short: SHORT, long: LONG };
  const NAME = { focus: 'تركيز', short: 'استراحة قصيرة', long: 'استراحة طويلة' };
  const LEN_AR = { focus: '٢٥ د', short: '٥ د', long: '١٥ د' };

  let st = { phase: 'focus', left: FOCUS, running: false, done: 0, endsAt: 0 };
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) || 'null');
    if (saved && LEN[saved.phase] != null) {
      st.phase = saved.phase;
      st.done = Math.max(0, Math.min(BLOCKS, Number(saved.done) || 0));
      st.running = !!saved.running;
      st.left = Math.max(0, Math.min(LEN[st.phase], Number(saved.left) || 0)) || LEN[st.phase];
      st.endsAt = Date.now() + st.left * 1000;
    }
  } catch {}

  const save = () => {
    try {
      localStorage.setItem(KEY, JSON.stringify({ phase: st.phase, done: st.done, running: st.running, left: st.left }));
    } catch {}
  };

  // ten blocks: the finished focus sessions, the one running, the rest waiting
  for (let i = 0; i < BLOCKS; i++) bar.append(document.createElement('i'));

  const pad = (n) => String(n).padStart(2, '0');
  const mmss = (s) => `${pad(Math.floor(s / 60))}:${pad(s % 60)}`;
  const at = (ms) => {
    const d = new Date(Date.now() + ms);
    return d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
  };

  function draw() {
    $d.textContent = mmss(st.left);
    $('#pm-phase').textContent = st.running ? NAME[st.phase] : 'جاهز';
    $('#pm-len').textContent = LEN_AR[st.phase];
    play.classList.toggle('on', st.running);
    play.innerHTML = st.running
      ? '<svg class="s" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 5h4v14H7zM13 5h4v14h-4z"/></svg>'
      : '<svg class="s" viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5v14l11-7z"/></svg>';
    [...bar.children].forEach((b, i) => {
      b.className = i < st.done ? 'done' : i === st.done && st.phase === 'focus' ? 'now' : '';
    });
    // what comes next and when it starts
    const after = st.phase === 'focus' ? (st.done + 1) % LONG_EVERY === 0 ? 'long' : 'short' : 'focus';
    nextEl.textContent = `${NAME[after]} ${at(st.left * 1000)}`;
  }

  function finish() {
    if (st.phase === 'focus') {
      st.done = Math.min(BLOCKS, st.done + 1);
      st.phase = st.done % LONG_EVERY === 0 ? 'long' : 'short';
    } else {
      st.phase = 'focus';
    }
    st.left = LEN[st.phase];
    st.endsAt = Date.now() + st.left * 1000;
    try {
      playTones([[0, 784], [0.22, 659], [0.44, 523]], { peak: 0.16, attack: 0.02, decay: 1 });
    } catch {}
    showToast('pomodoro', st.phase === 'focus' ? 'التركيز يبدأ الآن' : 'وقت الاستراحة', mmss(st.left), 0, 6000);
    save();
    draw();
  }

  play.addEventListener('click', () => {
    st.running = !st.running;
    if (st.running) st.endsAt = Date.now() + st.left * 1000;
    save();
    draw();
  });

  // "فتح": the plain countdown timer, unchanged, over the pomodoro
  const drawer = $('#tm-drawer');
  $('#pm-open').addEventListener('click', () => { drawer.hidden = false; });
  drawer.addEventListener('click', (e) => { if (e.target === drawer) drawer.hidden = true; });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') drawer.hidden = true; });

  setInterval(() => {
    if (!st.running) return;
    st.left = Math.max(0, Math.round((st.endsAt - Date.now()) / 1000));
    if (st.left <= 0) finish();
    else draw();
  }, 250);

  // the tab is named after what it is now, like the video
  const label = document.querySelector('[data-tab="timer"] span');
  if (label) label.textContent = 'Pomodoro';

  draw();
})();
