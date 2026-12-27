// (3.6.29) Dhikr counter with a daily goal, in the prayer view's dhikr panel.
// Tap the ring to count; the count is kept per day in localStorage, goal 100.
(() => {
  const panel = document.querySelector('.pr-panel[data-pr="dhikr"] .pr-adhkar');
  if (!panel) return;
  const GOAL = 100;
  const today = () => new Date().toISOString().slice(0, 10);
  let count = 0;
  try {
    const saved = JSON.parse(localStorage.getItem('dhikr-plus') || '{}');
    if (saved.day === today()) count = saved.count | 0;
  } catch {}
  const save = () => { try { localStorage.setItem('dhikr-plus', JSON.stringify({ day: today(), count })); } catch {} };

  const wrap = document.createElement('div');
  wrap.className = 'dhikr-plus';
  wrap.innerHTML =
    '<button class="dhikr-ring" type="button" aria-label="عدّ الذكر"><i>0</i></button>' +
    '<div class="dhikr-side"><b>سبحان الله وبحمده</b>' +
    '<span class="dhikr-goal"></span>' +
    '<button type="button" class="dhikr-reset">تصفير اليوم</button></div>';
  panel.prepend(wrap);
  const ring = wrap.querySelector('.dhikr-ring');
  const num = ring.querySelector('i');
  const goal = wrap.querySelector('.dhikr-goal');
  const paint = () => {
    num.textContent = String(count);
    ring.style.setProperty('--p', String(Math.min(100, Math.round(count / GOAL * 100))));
    goal.textContent = count >= GOAL
      ? 'أتممت هدف اليوم، تقبل الله'
      : `هدف اليوم ${GOAL} مرة، باقي ${GOAL - count}`;
  };
  ring.addEventListener('click', () => { count++; save(); paint(); });
  wrap.querySelector('.dhikr-reset').addEventListener('click', () => { count = 0; save(); paint(); });
  paint();
})();
