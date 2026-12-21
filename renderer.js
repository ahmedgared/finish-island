const $ = (s) => document.querySelector(s);
const $$ = (s) => document.querySelectorAll(s);
const bridge = window.nova;
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

const island = $('#island');
const ICON_X = '<svg class="s" viewBox="0 0 24 24"><path d="M18 6 6 18M6 6l12 12"/></svg>';
const ICON_PLUS = '<svg class="s" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>';

const state = {
  hover: false,
  pinned: false,
  moving: false,
  mediaFront: false, // the player showing the media is the window in front
  dragging: false,
  tab: 'media',
  media: { has: false },
  mediaAt: 0,
  vol: null,
  muted: false,
  bright: -1,
  volLockUntil: 0,
  brightLockUntil: 0,
  peekUntil: 0,
  toast: null,
  toastUntil: 0,
  timer: { total: 0, remaining: 0, endAt: 0, running: false },
  dl: { active: false, title: '', tab: false }, // IDM Nova, filled by views/downloads.js
  features: {}, // switches from the Settings window; a missing key means on
  visible: true, // false while hidden (fullscreen app, or hidden from the menu)
  fullscreen: false, // a fullscreen app is in front (the main process watches it)
  reminderUntil: 0, // a dhikr / du'a / verse card is on screen until then (views/reminders.js)
  reminderSize: [500, 140],
  sceneUntil: 0, // the island is a character (views/scene.js) until then
  radio: { on: false, name: '' }, // Quran Radio (plugin) playing, filled by views/radio.js
  radioTab: false, // the Quran Radio plugin is installed and on
};
const feat = (key) => state.features[key] !== false;

// Good news: sparkles fly out of the island's edges.
function celebrate(colors = ['#ffd479', '#30d158', '#8ab4ff', '#ff6b9d']) {
  if (!feat('celebrate') || anchor.vertical || state.features.noAnimations) return;
  const r = island.getBoundingClientRect();
  const cx = r.left + r.width / 2;
  const cy = r.top + r.height / 2;
  for (let i = 0; i < 18; i++) {
    const a = (Math.PI * 2 * i) / 18 + Math.random() * 0.3;
    // start on the pill's outline, fly outward
    const sx = cx + Math.cos(a) * r.width / 2;
    const sy = cy + Math.sin(a) * r.height / 2;
    const dist = 18 + Math.random() * 34;
    const p = document.createElement('i');
    p.className = 'spark';
    p.style.cssText = `left:${sx}px;top:${sy}px;background:${colors[i % colors.length]};--s:${(3 + Math.random() * 3).toFixed(1)}px`;
    document.body.append(p);
    p.animate([
      { transform: 'translate(-50%, -50%) scale(1)', opacity: 1 },
      { transform: `translate(calc(-50% + ${Math.cos(a) * dist}px), calc(-50% + ${Math.sin(a) * dist}px)) scale(.2)`, opacity: 0 },
    ], { duration: 700 + Math.random() * 400, easing: 'cubic-bezier(.2,.8,.2,1)' }).onfinish = () => p.remove();
  }
}

// Things worth telling the user when they come back to the computer (views call note()).
const happenings = [];
function note(icon, text) {
  happenings.push({ at: Date.now(), icon, text });
  if (happenings.length > 40) happenings.shift();
}
let internalDrag = false; // set by the shelf while dragging a file out

const fmt = (sec) => {
  sec = Math.max(0, Math.floor(sec));
  const m = Math.floor(sec / 60);
  const s = String(sec % 60).padStart(2, '0');
  return m >= 60 ? `${Math.floor(m / 60)}:${String(m % 60).padStart(2, '0')}:${s}` : `${m}:${s}`;
};

// ---------------- mode ----------------
const SIZE = { idle: 1, compact: 2, toast: 3, peek: 4, reminder: 4, scene: 4, expanded: 5 };

function timerActive() {
  return state.timer.running || state.timer.remaining > 0;
}

// What the compact pill shows, by priority: timer, playing media, a running download. (The radio
// doesn't take the pill: the idle info keeps rotating, with a small "on air" mark by the prayer.)
function compactKind() {
  if (timerActive()) return 'timer';
  if (feat('mediaPill') && state.media.has && state.media.playing && !state.mediaFront) return 'media';
  if (state.dl.active) return 'dl';
  return '';
}

function currentMode() {
  const now = Date.now();
  // a character scene (adhan, water, focus) owns the island until it ends or is closed
  if (state.sceneUntil > now && !anchor.vertical) return 'scene';
  // a toast with a button (Join) stays under the cursor so it can be clicked
  if (state.toastAction && state.toast && now < state.toastUntil && !state.pinned) return 'toast';
  // a reminder stays put under the cursor so it can be read (hovering pauses it)
  if (state.reminderUntil > now && !state.pinned && !state.dragging) {
    return state.toast && now < state.toastUntil ? 'toast' : 'reminder';
  }
  // (3.3.68) Pro: open on a click only. The hover still drives the island's other hover work
  // (the eyes, the cards), it just no longer opens the panel; the click, the reminder and the
  // notification states are untouched.
  // (3.3.69) with "stay over fullscreen" on, the island keeps its small form over a fullscreen
  // app: the panel does not open there, and a notification still shows.
  if (state.fullscreen && feat('fullscreenKeep')) {
    return state.toast && now < state.toastUntil ? 'toast' : 'compact';
  }
  if (!state.moving && ((state.hover && !feat('clickOnly')) || state.pinned || state.dragging)) return 'expanded';
  if (state.toast && now < state.toastUntil) return 'toast';
  if (now < state.peekUntil && !state.mediaFront) return 'peek';
  if (compactKind()) return 'compact';
  return 'idle';
}

// (3.3.61) The island's outline is the only shape a theme may paint in. The island carries its own
// radius and the layers inherit it, but a layer that still ends up larger than the island - a
// full-window layer in one state, which is how a theme showed a sharp rectangle behind a rounded
// pill - is rounded to the island's radius and clipped to it here, whatever it is.
function guardThemeLayers() {
  if (!island) return;
  const ir = island.getBoundingClientRect();
  if (!ir.width || !ir.height) return;
  const radius = getComputedStyle(island).borderRadius || '16px';
  for (const el of island.children) {
    const cs = getComputedStyle(el);
    const painted = (cs.backgroundColor && cs.backgroundColor !== 'rgba(0, 0, 0, 0)') || cs.backgroundImage !== 'none';
    if (!painted) continue;
    const r = el.getBoundingClientRect();
    if (r.width > ir.width + 2 || r.height > ir.height + 2) {
      // an oversized layer is snapped onto the island itself: rounding its own corners would still
      // leave a panel behind the pill, and a fixed or absolutely placed layer would keep its own box
      if (!el.dataset.guardedShape) {
        el.dataset.guardedShape = JSON.stringify({ position: el.style.position, inset: el.style.inset, width: el.style.width, height: el.style.height, borderRadius: el.style.borderRadius, overflow: el.style.overflow });
      }
      el.style.position = 'absolute';
      el.style.inset = '0';
      el.style.width = '';
      el.style.height = '';
      el.style.borderRadius = radius;
      el.style.overflow = 'hidden';
    } else if (el.dataset.guardedShape) {
      const o = JSON.parse(el.dataset.guardedShape);
      el.style.position = o.position;
      el.style.inset = o.inset;
      el.style.width = o.width;
      el.style.height = o.height;
      el.style.borderRadius = o.borderRadius;
      el.style.overflow = o.overflow;
      delete el.dataset.guardedShape;
    }
  }
}

// (3.3.61) the guard must not depend on a mode change: a theme's layer can appear, or grow, while the
// island stays in the same state. Re-check whenever the island's box changes, whenever the theme
// changes, and on every render after a size change.
let lastGuardKey = '';
function maybeGuardThemeLayers(force) {
  if (!island) return;
  const ir = island.getBoundingClientRect();
  const key = `${Math.round(ir.width)}x${Math.round(ir.height)}`;
  if (!force && key === lastGuardKey) return;
  lastGuardKey = key;
  guardThemeLayers();
}
function watchIslandShape() {
  if (!island) return;
  if (typeof ResizeObserver === 'function') {
    new ResizeObserver(() => maybeGuardThemeLayers(true)).observe(island);
  }
  if (typeof MutationObserver === 'function') {
    new MutationObserver(() => maybeGuardThemeLayers(true)).observe(document.body, { attributes: true, attributeFilter: ['data-theme'] });
  }
  maybeGuardThemeLayers(true);
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', watchIslandShape, { once: true });
else watchIslandShape();

let lastMode = '';
function render() {
  const mode = currentMode();
  if (mode !== lastMode) {
    island.classList.toggle('shrinking', !!lastMode && SIZE[mode] < SIZE[lastMode]);
    island.classList.remove('idle', 'compact', 'toast', 'peek', 'reminder', 'scene', 'expanded');
    island.classList.add(mode);
    const prev = lastMode;
    lastMode = mode;
    if (typeof positionIsland === 'function') positionIsland();
    if (typeof wake === 'function') wake();
    maybeGuardThemeLayers(true);
    window.dispatchEvent(new CustomEvent('island:mode', { detail: { mode, prev } }));
    // (3.4.0) the dock steps out of the way while the island is open
    try { bridge.islandMode?.(mode); } catch {}
  }
  island.classList.toggle('has-media', !!state.media.has);
  island.classList.toggle('playing', !!state.media.playing);
  const kind = compactKind();
  for (const el of [$('.l-compact'), $('.l-vcompact')]) {
    el.classList.toggle('timer', kind === 'timer');
    el.classList.toggle('dl', kind === 'dl');
  }
  const showTitle = kind === 'dl' || (kind === 'media' && feat('mediaTitle'));
  const wide = showTitle;
  if (wide !== island.classList.contains('c-wide')) {
    island.classList.toggle('c-wide', wide);
    if (typeof positionIsland === 'function') positionIsland();
  }
  setCompactTitle(!showTitle ? '' : kind === 'media' ? state.media.title : state.dl.title);
  $('.c-title').hidden = !showTitle;
}

// Title between the art and the equalizer; scrolls back and forth when it doesn't fit.
let cTitle = null;
let fitTimer = null;
function setCompactTitle(text) {
  text = text || '';
  if (text === cTitle) return;
  cTitle = text;
  $('#c-title').textContent = text;
  fitCompactTitle();
}
function fitCompactTitle() {
  const box = $('.c-title');
  box.classList.remove('scroll');
  clearTimeout(fitTimer);
  // measure once the pill has finished morphing to its width
  fitTimer = setTimeout(() => {
    const span = $('#c-title');
    const over = span.scrollWidth - box.clientWidth;
    if (over <= 2 || lastMode !== 'compact') return;
    box.style.setProperty('--dist', `${-over - 12}px`);
    box.style.setProperty('--dur', `${Math.max(5, over / 22 + 3)}s`);
    box.classList.toggle('rtl', getComputedStyle(span).direction === 'rtl');
    box.classList.add('scroll');
  }, 560);
}
window.addEventListener('island:mode', (e) => {
  if (e.detail.mode === 'compact') fitCompactTitle();
});

// ---------------- the player's waveform (3.3.38) ----------------
// Decoration, not a meter: 56 bars on a fixed pattern, so it looks the same every time the panel
// opens, and it breathes slowly. Nothing here claims to follow the sound.
// (3.3.68) The bars stop at the artwork and start again after it: the artwork's own rect stays
// clear, and the two runs keep the same spacing and the same pattern, so they still read as one
// waveform with a hole where the art is.
function buildWave() {
  const wave = $('.m-wave');
  if (!wave) return;
  const n = 56, w = 548, bw = 4, gap = (w - 8 - bw) / (n - 1);
  let skipL = Infinity, skipR = -Infinity;
  const art = document.querySelector('#v-media .art-wrap');
  const wr = wave.getBoundingClientRect();
  if (art && wr.width > 0) {
    const ar = art.getBoundingClientRect();
    if (ar.width > 0) {
      const scale = w / wr.width;
      skipL = (ar.left - wr.left) * scale - 3;
      skipR = (ar.right - wr.left) * scale + 3;
    }
  }
  let rects = '';
  for (let i = 0; i < n; i++) {
    const h = 10 + Math.abs(Math.sin(i * 0.71) * Math.cos(i * 0.23)) * 46;
    const x = 4 + i * gap;
    // the artwork's rect is left completely clear: a bar that would touch it is not drawn
    if (x + bw > skipL && x < skipR) continue;
    rects += `<rect x="${x.toFixed(1)}" y="${(50 - h / 2).toFixed(1)}" width="${bw}" height="${h.toFixed(1)}" rx="2"><animate attributeName="height" values="${h.toFixed(1)};${(h * 1.35).toFixed(1)};${h.toFixed(1)}" dur="${(2.2 + (i % 7) * 0.22).toFixed(2)}s" begin="${((i % 11) * 0.12).toFixed(2)}s" repeatCount="indefinite"/><animate attributeName="y" values="${(50 - h / 2).toFixed(1)};${(50 - (h * 1.35) / 2).toFixed(1)};${(50 - h / 2).toFixed(1)}" dur="${(2.2 + (i % 7) * 0.22).toFixed(2)}s" begin="${((i % 11) * 0.12).toFixed(2)}s" repeatCount="indefinite"/></rect>`;
  }
  wave.innerHTML = `<svg viewBox="0 0 ${w} 100" preserveAspectRatio="none" aria-hidden="true">${rects}</svg>`;
  wave.dataset.built = '1';
}
buildWave();
// the art is a different size in the taller media panel, and the island changes width between
// states: both move the hole, so the wave is rebuilt when either happens
window.addEventListener('resize', () => { clearTimeout(window.__waveT); window.__waveT = setTimeout(buildWave, 60); });
window.addEventListener('island:mode', () => setTimeout(buildWave, 80));

// ---------------- the island's own player (3.3.40) ----------------
// A folder picked in Settings, played by the island itself: its own next and previous walk the
// folder, and the counter is the real position out of the real total. When another app is playing,
// this stays out of the way and the transport goes back to that app.
state.own = { tracks: [], at: 0, folder: '', state: 'none', active: false, el: null };

function ownLabel(ar, en) {
  return document.documentElement.lang === 'ar' ? ar : en;
}

function ownPaint() {
  const bar = $('#own-bar');
  const note = $('#own-note');
  const play = $('#own-play');
  if (!bar) return;
  const has = state.own.state === 'ok' && state.own.tracks.length > 0;
  bar.hidden = state.own.state === 'none' || state.own.active;
  if (play) {
    play.hidden = !has;
    play.textContent = ownLabel('شغّل مجلد الموسيقى', 'Play the music folder');
  }
  if (note) {
    note.hidden = has || state.own.state === 'none';
    note.textContent =
      state.own.state === 'missing'
        ? ownLabel('المجلد اللي اخترته مش موجود. اختار مجلد تاني من الإعدادات › الجزيرة.', 'That folder is gone. Pick another one in Settings › Island.')
        : state.own.state === 'empty'
          ? ownLabel('المجلد فاضي من ملفات صوت أو فيديو.', 'That folder has no audio or video in it.')
          : '';
  }
  const count = $('#m-count');
  if (count) {
    count.hidden = !state.own.active || state.own.tracks.length === 0;
    count.textContent = state.own.active ? `${state.own.at + 1}/${state.own.tracks.length}` : '';
  }
}

async function ownLoad() {
  try {
    const r = await bridge.musicList();
    state.own.tracks = (r && r.tracks) || [];
    state.own.folder = (r && r.folder) || '';
    state.own.state = (r && r.state) || 'none';
  } catch {
    state.own.state = 'none';
  }
  ownPaint();
}

function ownShow() {
  const tr = state.own.tracks[state.own.at];
  if (!tr) return;
  const name = tr.name.replace(/\.[^.]+$/, '');
  $('#m-title').textContent = $('#p-title').textContent = name;
  $('#m-artist').textContent = $('#p-artist').textContent = state.own.folder.split(/[\\/]/).filter(Boolean).pop() || '';
  $('#v-media').classList.remove('none');
  $('#v-media').classList.add('own');
  $('#m-progress').classList.remove('hidden');
  setPlayingUI(true);
  ownPaint();
}

function ownStart(i = 0) {
  if (!state.own.tracks.length) return;
  state.own.at = Math.max(0, Math.min(i, state.own.tracks.length - 1));
  if (!state.own.el) {
    const el = new Audio();
    el.preload = 'auto';
    el.addEventListener('ended', () => ownStep(1));
    el.addEventListener('timeupdate', () => {
      if (!state.own.active) return;
      const d = el.duration || 0;
      $('#m-pos').textContent = fmt(el.currentTime || 0);
      $('#m-dur').textContent = fmt(d);
      const f = $('#m-bar .fill');
      if (f && d > 0) f.style.width = `${Math.min(100, (el.currentTime / d) * 100)}%`;
    });
    state.own.el = el;
  }
  state.own.active = true;
  state.own.el.src = state.own.tracks[state.own.at].url;
  state.own.el.play().catch(() => {});
  ownShow();
  render();
}

function ownStop() {
  if (state.own.el) state.own.el.pause();
  state.own.active = false;
  $('#v-media').classList.remove('own');
  ownPaint();
}

function ownStep(d) {
  if (!state.own.active) return;
  const next = state.own.at + d;
  if (next < 0) {
    state.own.el.currentTime = 0;
    return;
  }
  if (next >= state.own.tracks.length) {
    state.own.el.pause();
    ownStop();
    return;
  }
  ownStart(next);
}

function ownToggle() {
  if (!state.own.el) return;
  if (state.own.el.paused) state.own.el.play().catch(() => {});
  else state.own.el.pause();
  setPlayingUI(!state.own.el.paused);
  render();
}

// the transport buttons: ours while the island is playing, the other app's otherwise
document.addEventListener(
  'click',
  (e) => {
    const b = e.target.closest('[data-cmd]');
    if (!b || !state.own.active) return;
    const c = b.dataset.cmd;
    if (c === 'toggle') { e.stopPropagation(); e.preventDefault(); ownToggle(); }
    else if (c === 'next') { e.stopPropagation(); e.preventDefault(); ownStep(1); }
    else if (c === 'prev') { e.stopPropagation(); e.preventDefault(); ownStep(-1); }
  },
  true,
);

$('#own-play')?.addEventListener('click', () => ownStart(0));
ownLoad();
bridge.onMusicList?.((r) => {
  state.own.tracks = (r && r.tracks) || [];
  state.own.folder = (r && r.folder) || '';
  state.own.state = (r && r.state) || 'none';
  if (state.own.active && !state.own.tracks.length) ownStop();
  ownPaint();
});

// ---------------- game mode (3.3.38) ----------------
// The main process watches the window in front (twice a second, fullscreen is the signal) and
// says when a game is up. What the island does about it is decided here, from the settings:
// shrink, go quiet, update less, and keep the CPU and memory in view.
state.game = { on: false };
function gameOpacity() {
  const v = Number(feat('gameOpacity'));
  document.body.style.setProperty('--game-op', String((Number.isFinite(v) && v > 0 ? v : 92) / 100));
}
bridge.onGame?.((g) => {
  const on = !!(g && g.on);
  if (on === state.game.on) return;
  state.game.on = on;
  document.body.classList.toggle('gaming', on);
  document.body.classList.toggle('game-dot', on && feat('gameAction') === 'dot');
  if (on) {
    gameOpacity();
    if (feat('gameStats')) {
      const stats = [...$$('.info-slide')].findIndex((s) => s.querySelector('#i-cpu'));
      if (stats >= 0) showSlide(stats);
    }
    if (feat('gameSlow')) tickClock(true);
  } else {
    showSlide(0);
    tickClock(true);
  }
  render();
});

// ---------------- hover (main process polls the cursor with hover intent) ----------------
let hoverTimer = null;
// (3.3.69) a fullscreen app in front: with "stay over fullscreen" on the island shows there, but
// only in its small form. The flag is read here and never hides the island by itself.
if (bridge.onFullscreen) {
  bridge.onFullscreen((v) => {
    state.fullscreen = !!v;
    // (3.3.84) over a fullscreen window the capsule sits on someone else's content: the soft
    // shadow that reads well on the desktop turns into a dark band there, and when the capsule's
    // own background is a paused glass capture the shadow was all that painted. No shadow there.
    document.body.classList.toggle('fs', !!v);
    // the shadow is set with !important by a later stylesheet and by themes, so it is cleared
    // inline while a fullscreen window is in front: nothing else outranks an inline !important
    const clip = document.querySelector('#island .clip');
    if (clip) {
      if (v) clip.style.setProperty('box-shadow', 'none', 'important');
      else clip.style.removeProperty('box-shadow');
    }
    render();
  });
}
// (3.3.72) In click mode the panel is open while the pointer is on the island: it closes by itself
// as soon as the pointer leaves for anywhere else on screen. The grace is there so a one-pixel
// overshoot at the edge does not slam it shut, and a drag (a slider taken out of bounds) never
// closes it. A reminder or a notification is not the opened panel and is left alone.
let leaveTimer = null;
function closeOnLeave() {
  if (!feat('clickOnly') || !state.pinned) return;
  clearTimeout(leaveTimer);
  leaveTimer = setTimeout(() => {
    if (!feat('clickOnly') || !state.pinned) return;
    if (state.hover || state.moving || state.dragging) return;
    if (lastMode === 'reminder' || lastMode === 'scene' || lastMode === 'toast') return;
    if (document.querySelector('.slider.drag')) return;
    state.pinned = false;
    bridge.setPinned(false);
    render();
  }, 220);
}
// (3.3.72) the pointer leaving the window is the same thing as leaving the island: the window is
// the island's own rect, so this closes the panel even when the hover line from the main process
// does not arrive.
function pointerLeft() {
  clearTimeout(hoverTimer);
  state.hover = false;
  render();
  closeOnLeave();
}
document.addEventListener('mouseleave', pointerLeft);
document.documentElement.addEventListener('mouseleave', pointerLeft);
bridge.onHover((v) => {
  clearTimeout(hoverTimer);
  if (v) {
    clearTimeout(leaveTimer);
    state.hover = true;
    render();
  } else {
    hoverTimer = setTimeout(() => {
      state.hover = false;
      render();
      closeOnLeave();
    }, 160);
  }
});

let lastRect = '';
let lastClickable = false;
function reportRect() {
  // something on the island to click (a toast with a button, a reminder or a scene): over the
  // browser in "Stay in place" it takes the mouse again for as long as it's there
  const clickable = (lastMode === 'toast' && !!state.toastAction && Date.now() < state.toastUntil) || lastMode === 'reminder' || lastMode === 'scene';
  if (clickable !== lastClickable) {
    lastClickable = clickable;
    bridge.setClickable(clickable);
  }
  let r = island.getBoundingClientRect();
  // during a scene the card beside the character must take the mouse too
  if (lastMode === 'scene') {
    const c = $('#scene-card').getBoundingClientRect();
    const left = Math.min(r.left, c.left);
    const top = Math.min(r.top, c.top);
    r = { left, top, width: Math.max(r.right, c.right) - left, height: Math.max(r.bottom, c.bottom) - top };
  }
  const rect = { x: Math.round(r.left), y: Math.round(r.top), width: Math.round(r.width), height: Math.round(r.height) };
  const key = JSON.stringify(rect);
  if (key !== lastRect) {
    lastRect = key;
    bridge.setRect(rect);
  }
}
// The rect only changes while the island morphs or moves (the frame loop is running then), so it's
// read 20 times a second during a change and 4 times a second while it sits still; with the
// performance options on it only has to keep pace with the hover intent.
const light = () => !!(state.features.noBlur || state.features.noAnimations || state.features.glassFreeze);
setTimeout(function reportLoop() {
  reportRect();
  setTimeout(reportLoop, frameRunning || state.moving ? 50 : light() ? 300 : 250);
}, 0);

bridge.onToggle(() => {
  state.pinned = !state.pinned;
  if (!state.pinned) state.hover = false;
  bridge.setPinned(state.pinned);
  render();
});

// ---------------- drag to move (docks when dropped at the top edge) ----------------
const NO_DRAG = 'button, input, .slider, .file, .app, .pick, .picker, .clip-item, .shelf-items';
let press = null;
let justMoved = false;

island.addEventListener('pointerdown', (e) => {
  if (e.button !== 0 || e.target.closest(NO_DRAG)) return;
  press = { x: e.screenX, y: e.screenY, id: e.pointerId };
});
window.addEventListener('pointermove', (e) => {
  if (!press || state.moving) return;
  if (Math.hypot(e.screenX - press.x, e.screenY - press.y) < 5) return; // drag threshold
  state.moving = true;
  island.setPointerCapture(press.id);
  island.classList.add('moving');
  render();
  bridge.dragStart();
});
function endMove() {
  if (state.moving) {
    state.moving = false;
    state.hover = false;
    justMoved = true;
    setTimeout(() => (justMoved = false), 50);
    island.classList.remove('moving');
    bridge.dragEnd();
    render();
  }
  press = null;
}
// (3.3.70) A real click opens the island and a real click closes it. Until now the only way in
// was hover, so "open on click only" left no way to open the island at all: the click had nothing
// to do. A press that did not move is a click; the drag path above has already taken the moves.
let clickFrom = null;
island.addEventListener('pointerdown', (e) => {
  clickFrom = e.button === 0 ? { x: e.screenX, y: e.screenY } : null;
  // (3.3.71) an open panel closes on the press, anywhere on the island that is not a control.
  // Waiting for the release made closing unreliable: the release can be taken by the panel, by a
  // capture, or by the window becoming active, and then the panel never closed at all.
  if (e.button === 0 && state.pinned && !e.target.closest(NO_DRAG)) {
    state.pinned = false;
    state.hover = false;
    clickFrom = null;
    bridge.setPinned(false);
    render();
  }
});
island.addEventListener('pointerup', (e) => {
  const from = clickFrom;
  clickFrom = null;
  if (!from || justMoved) return;
  if (Math.hypot(e.screenX - from.x, e.screenY - from.y) > 5) return;
  if (e.target.closest(NO_DRAG)) return; // a button, a slider or a card does its own thing
  state.pinned = !state.pinned;
  if (!state.pinned) state.hover = false;
  bridge.setPinned(state.pinned);
  render();
});
window.addEventListener('pointerup', endMove);
island.addEventListener('lostpointercapture', endMove);

// a plain click on the collapsed island opens it (also right after a move)
island.addEventListener('click', (e) => {
  if (!justMoved && lastMode === 'toast' && state.toastAction) {
    const act = state.toastAction;
    state.toastAction = null;
    state.toastUntil = 0;
    render();
    act();
    return;
  }
  if (justMoved || lastMode === 'expanded' || lastMode === 'reminder' || lastMode === 'scene' || e.target.closest(NO_DRAG)) return;
  state.hover = true;
  render();
});

// ---------------- placement inside the window ----------------
// Main sends the pill's anchor (top-center) in window coordinates. Each mode is centered
// on it, then pushed back inside the window, so near the bottom or the sides the island
// opens upward / inward instead of off screen. Sizes mirror style.css.
const DIMS = {
  idle: [236, 32], compact: [300, 32], toast: [340, 34], peek: [400, 78], expanded: [548, 232],
};
const COMPACT_WIDE = 380; // compact with a title (media / download)
const VDIMS = { ...DIMS, idle: [44, 244], compact: [44, 136], toast: [44, 168] };
let anchor = { x: window.innerWidth / 2, y: 8, docked: false, vertical: false, side: 'right' };

function positionIsland() {
  let [w, h] = (anchor.vertical ? VDIMS : DIMS)[lastMode] || DIMS.idle;
  if (lastMode === 'compact' && !anchor.vertical && island.classList.contains('c-wide')) w = COMPACT_WIDE;
  if (lastMode === 'reminder') [w, h] = state.reminderSize;
  // in the browser's address bar: a slim pill, or a thin line while the user types there
  if (anchor.addr && !anchor.vertical && (lastMode === 'idle' || lastMode === 'compact')) {
    [w, h] = anchor.addr === 'line' ? [90, 3] : [anchor.sw, anchor.sh];
  }
  if (lastMode === 'scene') {
    // the body on the right, the card on its left: [card 430][gap 22][body 64], kept inside the window
    const CW = 516;
    const left = Math.min(Math.max(anchor.x - CW / 2, 8), window.innerWidth - CW - 8);
    const top = anchor.docked ? 30 : Math.min(Math.max(anchor.y + 22, 10), window.innerHeight - 130);
    island.style.setProperty('--x', `${Math.round(left + CW - 64)}px`);
    island.style.setProperty('--y', `${Math.round(top)}px`);
    const card = $('#scene-card');
    card.style.left = `${Math.round(left)}px`;
    card.style.top = `${Math.round(top - 14)}px`;
    wake();
    return;
  }
  const W = window.innerWidth;
  const H = window.innerHeight;
  const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);
  let x;
  let y;
  // (3.5.1) standing on a side edge: the closed pill is laid out as it always is and style-3.css
  // turns the whole island upright, so no theme has to know about the side. The box the page
  // places is the pill before the turn, and the turn is about its middle, so the page puts the
  // middle where the upright pill's middle belongs.
  const V_UP = { idle: [244, 44], compact: [136, 44], toast: [168, 44] };
  const upright = !!anchor.vertical && !!V_UP[lastMode];
  island.classList.toggle('v-upright', upright);
  if (upright) {
    const [lw, lh] = V_UP[lastMode];
    const vx = anchor.side === 'left' ? 0 : W - lh;
    const vy = clamp(anchor.y - lw / 2, 4, H - lw - 4);
    x = vx + lh / 2 - lw / 2;
    y = vy + lw / 2 - lh / 2;
  } else if (anchor.vertical) {
    // open, on a side edge: the card comes inward flat, flush against the edge
    x = anchor.side === 'left' ? 0 : W - w;
    y = clamp(anchor.y - h / 2, 4, H - h - 4);
  } else {
    x = clamp(anchor.x - w / 2, 4, W - w - 4);
    y = anchor.docked ? 0 : clamp(anchor.y, 0, H - h - 6);
  }
  island.style.setProperty('--x', `${Math.round(x)}px`);
  island.style.setProperty('--y', `${Math.round(y)}px`);
  wake(); // the glass must follow the island while it slides into place
}

bridge.onAnchor((a) => {
  anchor = a;
  island.classList.toggle('addr-slim', a.addr === 'slim');
  island.classList.toggle('addr-line', a.addr === 'line');
  if (a.addr) {
    island.style.setProperty('--sw', `${a.sw}px`);
    island.style.setProperty('--sh', `${a.sh}px`);
  }
  island.classList.toggle('docked', !!a.docked);
  island.classList.toggle('vertical', !!a.vertical);
  island.classList.toggle('side-left', !!a.vertical && a.side === 'left');
  island.classList.toggle('side-right', !!a.vertical && a.side === 'right');
  positionIsland();
});

island.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  if (e.target.closest('.apps-grid, .file, input')) return;
  bridge.contextMenu();
});

// ---------------- glass backdrop ----------------
const bd = $('#bd');
const bdCtx = bd.getContext('2d');
const off = document.createElement('canvas');
const offCtx = off.getContext('2d');
let fadeFrames = 0;

function sizeCanvases() {
  [bd, off].forEach((c) => {
    c.width = window.innerWidth;
    c.height = window.innerHeight;
  });
  bd.style.width = `${window.innerWidth}px`;
  bd.style.height = `${window.innerHeight}px`;
}
sizeCanvases();
window.addEventListener('resize', sizeCanvases);

// the backdrop arrives as raw pixels (BGRA, Windows' order): swapped to RGBA, then drawn blurred
bridge.onBackdrop(async (frame) => {
  let img;
  if (typeof frame === 'string') {
    img = new Image();
    img.src = frame;
    await img.decode();
  } else {
    const px = new Uint8ClampedArray(frame.bgra.buffer, frame.bgra.byteOffset, frame.bgra.byteLength);
    for (let i = 0; i < px.length; i += 4) {
      const b = px[i];
      px[i] = px[i + 2];
      px[i + 2] = b;
      px[i + 3] = 255;
    }
    img = await createImageBitmap(new ImageData(px, frame.w, frame.h));
  }
  const { width: w, height: h } = off;
  offCtx.filter = 'none';
  offCtx.drawImage(img, 0, 0, w, h);
  offCtx.filter = 'blur(22px) saturate(180%) brightness(.92)';
  offCtx.drawImage(img, -24, -24, w + 48, h + 48);
  img.close?.();
  fadeFrames = 10;
  wake(300);
});

const segThumb = $('.seg-thumb');
function placeSegThumb() {
  const a = $('.tab.active');
  if (!a) return;
  segThumb.style.width = `${a.offsetWidth}px`;
  segThumb.style.transform = `translateX(${a.offsetLeft}px)`;
}

// (3.3.60) A narrow window has room for fewer tabs than the island can show, and the strip scrolls.
// Left as it was, the strip cut the tab at each end in half: one showed as a single stray glyph, the
// other as half an icon. Now the strip drops the open tab's label when it is full (so the icons fit
// evenly), snaps to whole tabs, and brings the open tab into view instead of leaving it clipped.
const segEl = $('.seg');
function fitTabStrip() {
  if (!segEl) return;
  const bar = segEl.closest('.topbar');
  if (bar) bar.classList.remove('tight', 'overflowing');
  if (bar && segEl.scrollWidth > segEl.clientWidth + 1) {
    bar.classList.add('tight');       // compact: no open-tab label, tighter padding
    // still too many tabs for the width: they scroll, so fade the ends rather than cut one in half
    if (segEl.scrollWidth > segEl.clientWidth + 1) bar.classList.add('overflowing');
  }
  placeSegThumb();
  const a = $('.tab.active');
  if (!a || segEl.scrollWidth <= segEl.clientWidth + 1) return;
  try { a.scrollIntoView({ block: 'nearest', inline: 'nearest' }); } catch { /* older webview */ }
}

// The frame loop only runs while something moves: the island morphing, a fresh backdrop
// fading in, or the open island (tab thumb, media progress). Idle, it stops completely.
let frameRunning = false;
let awakeUntil = 0;
let lastBd = '';
function wake(ms = 900) {
  awakeUntil = Math.max(awakeUntil, performance.now() + ms);
  if (!frameRunning) {
    frameRunning = true;
    requestAnimationFrame(frame);
  }
}

function frame() {
  // reading the layout every frame while the island sits open is wasted work; whole pixels, so
  // the captured glass doesn't tremble at its edges
  if (state.moving || performance.now() < awakeUntil) {
    const r = island.getBoundingClientRect();
    const key = `${Math.round(r.left)},${Math.round(r.top)}`;
    if (key !== lastBd) {
      lastBd = key;
      bd.style.transform = `translate(${-Math.round(r.left)}px, ${-Math.round(r.top)}px)`;
    }
  }
  if (fadeFrames > 0) {
    bdCtx.globalAlpha = fadeFrames === 1 ? 1 : 0.22;
    bdCtx.drawImage(off, 0, 0);
    fadeFrames--;
  }
  if (lastMode === 'expanded') {
    fitTabStrip();
    tickProgress();
  }
  if (fadeFrames > 0 || lastMode === 'expanded' || state.moving || performance.now() < awakeUntil) {
    requestAnimationFrame(frame);
  } else {
    frameRunning = false;
  }
}

// ---------------- tabs ----------------
$$('.tab').forEach((btn) => btn.addEventListener('click', () => selectTab(btn.dataset.tab)));
function selectTab(tab) {
  state.tab = tab;
  $$('.tab').forEach((b) => {
    const on = b.dataset.tab === tab;
    b.classList.toggle('active', on);
    b.setAttribute('aria-selected', on);
  });
  $$('.view').forEach((v) => v.classList.toggle('active', v.id === `v-${tab}`));
  // (3.3.52) with more tabs than fit, the one he picked is brought fully into the strip
  const picked = $(`.tab[data-tab="${tab}"]`);
  if (picked) {
    const seg = picked.parentElement;
    if (seg && seg.scrollWidth > seg.clientWidth + 2) {
      const left = picked.offsetLeft - seg.offsetLeft;
      const right = left + picked.offsetWidth;
      if (left < seg.scrollLeft || right > seg.scrollLeft + seg.clientWidth) {
        seg.scrollTo({ left: left - (seg.clientWidth - picked.offsetWidth) / 2, behavior: 'smooth' });
      }
    }
  }
  // (3.3.39) the player needs the room: the panel grows while its tab is open
  document.body.classList.toggle('tab-media', tab === 'media');
  // (3.3.49) the Pro area asks the service who is signed in, every time it opens
  if (tab === 'pro') refreshPro();
  // (3.3.50) the mixer is live while it is open, and quiet when it is not
  if (tab === 'mixer') startMixer(); else stopMixer();
  // (3.3.51) mirrored notifications are read only while their tab is open
  if (tab === 'notif') startNotif(); else stopNotif();
}

// ---------------- notifications ----------------
// (3.3.51) Windows notifications as cards. Off by default: nothing is read until he turns it on and
// Windows lets the app read them. Open and dismiss are real; there is no reply box because the
// notification API gives another app no way to fill the reply's text field.
let nfTimer = null;
let nfBusy = false;
let nfAccess = 'unset';

function nfApps() {
  return String(state.features?.notifApps || '').split(',').map((s) => s.trim().toLowerCase()).filter(Boolean);
}

function nfWanted(n) {
  if (!state.features?.notifMirror) return false;
  const want = nfApps();
  if (!want.length) return true;
  const hay = `${n.app || ''} ${n.appId || ''}`.toLowerCase();
  return want.some((w) => hay.includes(w));
}

function nfTime(sec) {
  if (!sec) return '';
  const d = new Date(sec * 1000);
  return d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
}

function nfCard(n) {
  const card = document.createElement('div');
  card.className = 'nf-card';
  card.dataset.id = n.id;
  card.innerHTML = `
    <div class="nf-top">
      <span class="nf-ico">${(n.app || '?').slice(0, 1).toUpperCase()}</span>
      <span class="nf-app">${n.app || ''}</span>
      <span class="nf-time">${nfTime(n.at)}</span>
    </div>
    <b class="nf-title">${n.title || ''}</b>
    ${n.body ? `<span class="nf-body">${n.body}</span>` : ''}
    <div class="nf-acts">
      <button class="nf-open">فتح</button>
      <button class="nf-dismiss">إخفاء</button>
    </div>`;
  card.querySelector('.nf-open').addEventListener('click', async () => {
    await (window.__notifOpen || bridge.notifOpen)(n.appId);
  });
  // Windows exposes no per-notification dismiss to another app: this hides the card here, and the
  // head's "مسح الكل" is what empties the Action Center
  card.querySelector('.nf-dismiss').addEventListener('click', () => {
    card.remove();
  });
  return card;
}

function nfSay(text) {
  const el = $('#nf-state');
  if (!el) return;
  el.hidden = !text;
  el.textContent = text || '';
}

async function refreshNotif() {
  if (nfBusy) return;
  // (3.3.51) the same rule as the island's own toasts: nothing is read while a game is up
  if (state.game?.on) {
    const g = $('#nf-list');
    if (g) g.innerHTML = '';
    nfSay('اللعبة شغالة، فالإشعارات مش بتظهر دلوقتي.');
    return;
  }
  if (!state.features?.notifMirror) {
    const box0 = $('#nf-list');
    if (box0) box0.innerHTML = '';
    nfSay('مرايا الإشعارات مقفولة. شغّلها من الإعدادات › المظاهر، وويندوز هيطلب إذن مرة واحدة.');
    return;
  }
  nfBusy = true;
  try {
    const a = await (window.__notifAccess || bridge.notifAccess)(false);
    nfAccess = (a && a.status) || 'error';
    if (nfAccess !== 'allowed') {
      const box1 = $('#nf-list');
      if (box1) box1.innerHTML = '';
      nfSay(nfAccess === 'denied'
        ? 'ويندوز رافض إذن قراءة الإشعارات لهذا التطبيق. تقدر تسمحه من إعدادات ويندوز › الخصوصية › الإشعارات.'
        : 'محتاج إذن من ويندوز مرة واحدة عشان أقرأ الإشعارات.');
      return;
    }
    nfSay('');
    const r = await (window.__notifList || bridge.notifList)();
    const items = ((r && r.items) || []).filter(nfWanted);
    const box = $('#nf-list');
    if (!box) return;
    const sub = $('#nf-sub');
    if (sub) sub.textContent = items.length ? `${items.length}` : '';
    const keep = new Set(items.map((n) => String(n.id)));
    [...box.children].forEach((el) => { if (!keep.has(el.dataset.id)) el.remove(); });
    items.forEach((n, i) => {
      const have = box.querySelector(`.nf-card[data-id="${n.id}"]`);
      if (have) {
        if (box.children[i] !== have) box.insertBefore(have, box.children[i] || null);
      } else {
        box.insertBefore(nfCard(n), box.children[i] || null);
      }
    });
    if (!items.length) nfSay('مفيش إشعارات من التطبيقات المختارة دلوقتي.');
  } finally {
    nfBusy = false;
  }
}

function startNotif() {
  refreshNotif();
  stopNotif();
  nfTimer = setInterval(refreshNotif, 3000);
}

function stopNotif() {
  if (nfTimer) clearInterval(nfTimer);
  nfTimer = null;
}

// ---------------- mixer ----------------
// (3.3.50) every app with an audio session, its own volume and mute, and the speaker on top. A
// slider acts at once; the list refreshes itself while the tab is open.
let mxTimer = null;
let mxBusy = false;

function mxRow(a) {
  const row = document.createElement('div');
  row.className = 'mx-app';
  row.dataset.pid = a.pid;
  const pct = Math.round((a.volume ?? 1) * 100);
  row.innerHTML = `
    <span class="mx-ico">${a.icon ? `<img alt="" src="${a.icon}">` : `<i>${(a.name || '?').slice(0, 1).toUpperCase()}</i>`}</span>
    <span class="mx-name">${a.name}</span>
    <button class="mx-mute${a.muted ? ' on' : ''}" aria-label="كتم">
      <svg class="s" viewBox="0 0 24 24"><path d="M11 5 6 9H3v6h3l5 4V5Z"/><path d="M16 9a4 4 0 0 1 0 6"/></svg>
    </button>
    <input class="mx-slider" type="range" min="0" max="100" value="${pct}" aria-label="صوت ${a.name}">
    <b class="mx-pct">${pct}%</b>`;
  const slider = row.querySelector('.mx-slider');
  const mute = row.querySelector('.mx-mute');
  slider.addEventListener('input', () => {
    row.querySelector('.mx-pct').textContent = `${slider.value}%`;
  });
  slider.addEventListener('change', async () => {
    await (window.__mixerSet || bridge.mixerSet)({ pid: a.pid, volume: Number(slider.value) / 100 });
  });
  mute.addEventListener('click', async () => {
    mute.classList.toggle('on');
    await (window.__mixerSet || bridge.mixerSet)({ pid: a.pid, mute: mute.classList.contains('on') });
  });
  return row;
}

async function refreshMixer() {
  if (mxBusy) return;
  mxBusy = true;
  try {
    const r = await (window.__mixerList || bridge.mixerList)();
    const box = $('#mx-apps');
    if (!box) return;
    const apps = (r && r.apps) || [];
    const dev = (r && r.device) || {};
    if (dev.ok) {
      const s = $('#mx-dev-slider');
      const p = $('#mx-dev-pct');
      const m = $('#mx-dev-mute');
      if (s && document.activeElement !== s) {
        const pct = Math.round((dev.volume ?? 1) * 100);
        s.value = pct;
        if (p) p.textContent = `${pct}%`;
      }
      if (m) m.classList.toggle('on', !!dev.muted);
    }
    const keep = new Set(apps.map((a) => String(a.pid)));
    [...box.children].forEach((el) => { if (!keep.has(el.dataset.pid)) el.remove(); });
    apps.forEach((a, i) => {
      const have = box.querySelector(`.mx-app[data-pid="${a.pid}"]`);
      if (have) {
        if (document.activeElement !== have.querySelector('.mx-slider')) {
          const pct = Math.round((a.volume ?? 1) * 100);
          have.querySelector('.mx-slider').value = pct;
          have.querySelector('.mx-pct').textContent = `${pct}%`;
        }
        have.querySelector('.mx-mute').classList.toggle('on', !!a.muted);
        if (box.children[i] !== have) box.insertBefore(have, box.children[i] || null);
      } else {
        box.insertBefore(mxRow(a), box.children[i] || null);
      }
    });
    const empty = $('#mx-empty');
    if (empty) empty.hidden = apps.length > 0;
  } finally {
    mxBusy = false;
  }
}

function startMixer() {
  refreshMixer();
  stopMixer();
  mxTimer = setInterval(refreshMixer, 1500);
}

function stopMixer() {
  if (mxTimer) clearInterval(mxTimer);
  mxTimer = null;
}

// ---------------- pro ----------------
// (3.3.84) one row in the island's own Pro view that opens the subscription page, next to the
// button that opens the Pro section in Settings. Built here rather than in the markup, because
// the settings build patches that markup by exact string.
function addSubPageRow() {
  const foot = document.querySelector('#v-pro .pro-view-foot');
  if (!foot || document.getElementById('pro-sub-page')) return;
  const b = document.createElement('button');
  b.id = 'pro-sub-page';
  b.className = 'pro-view-btn';
  b.textContent = 'صفحة الاشتراك';
  b.title = 'افتح صفحة الاشتراك: الخطط، فودافون كاش، والكود';
  b.addEventListener('click', () => {
    try {
      if (bridge.openUrl) bridge.openUrl('https://finish-island-accounts.finish-island.workers.dev/#sub');
    } catch {}
  });
  foot.append(b);
}
addSubPageRow();
document.addEventListener('DOMContentLoaded', addSubPageRow, { once: true });
// (3.3.49) its own area: the plan and the days left, or plainly that nobody is signed in. It reads
// the account the Settings page signed in; it never guesses a plan and never shows a fake number.
const PLAN_NAME = { '3m': '٣ شهور', year: 'سنة', trial: 'تجربة', lifetime: 'مدى الحياة', custom: 'مخصص' };

function proLeft(expires) {
  if (!expires) return 'مدى الحياة';
  const ms = new Date(expires).getTime() - Date.now();
  const days = Math.ceil(ms / 86400000);
  if (days <= 0) return 'منتهي';
  if (days === 1) return 'يوم واحد';
  if (days === 2) return 'يومين';
  if (days <= 10) return `${days} أيام`;
  return `${days} يوم`;
}

// (3.3.85) the last answer the service gave about the plan, kept per session token. A refresh
// paints from it while the request is in the air, and a failed refresh keeps it: the view never
// blanks on a slow network and never shows a plan it has not been told.
let proSnap = null;
let proBusy = false;
let proLastAt = 0;

// (3.3.85) a lifetime plan gets a chip in the same gold as the برو badge, and no countdown row:
// there is nothing left to count. Built here, not in the markup, because the settings build patches
// that markup by exact string.
function proLifeChip(on) {
  const head = document.querySelector('#v-pro .pro-view-head');
  if (!head) return;
  let chip = document.getElementById('pro-life');
  if (!on) { if (chip) chip.remove(); return; }
  if (!chip) {
    chip = document.createElement('span');
    chip.id = 'pro-life';
    chip.className = 'pro-life';
    chip.textContent = 'مدى الحياة';
    chip.title = 'اشتراك مدى الحياة: مفيش تاريخ انتهاء';
    head.append(chip);
  }
}

function paintPro(snap, fallbackNote) {
  const stateEl = $('#pro-state');
  if (!stateEl) return;
  const planEl = $('#pro-plan');
  const leftEl = $('#pro-left');
  const mailEl = $('#pro-mail');
  const hint = $('#pro-hint');
  if (!snap) {
    stateEl.textContent = fallbackNote || 'جاري التحقق…';
    stateEl.dataset.on = '0';
    if (planEl) planEl.textContent = '—';
    if (leftEl) {
      leftEl.textContent = '—';
      const r = leftEl.closest('.pro-view-row');
      if (r) r.style.display = '';
    }
    if (mailEl) mailEl.textContent = '—';
    proLifeChip(false);
    return;
  }
  const live = !!snap.active;
  stateEl.textContent = snap.devMsg ? 'الاشتراك على جهاز تاني' : (live ? 'الاشتراك شغال' : (snap.plan ? 'الاشتراك منتهي' : 'مفيش اشتراك'));
  stateEl.dataset.on = live ? '1' : '0';
  if (planEl) planEl.textContent = snap.plan ? (PLAN_NAME[snap.plan] || snap.plan) : 'مفيش';
  if (leftEl) leftEl.textContent = live ? proLeft(snap.expires_at) : '—';
  if (mailEl) mailEl.textContent = snap.mail || '—';
  if (hint) hint.textContent = snap.devMsg ? snap.devMsg : (live ? 'الثيمات المدفوعة والأشكال الجديدة كلها مفتوحة' : 'فعّل من الإعدادات › المظاهر بكود أو بحسابك');
  // (3.3.85) lifetime: the countdown row goes, the chip takes its place
  const life = live && snap.plan === 'lifetime';
  const leftRow = leftEl ? leftEl.closest('.pro-view-row') : null;
  if (leftRow) leftRow.style.display = life ? 'none' : '';
  proLifeChip(life);
}

async function refreshPro(force) {
  const stateEl = $('#pro-state');
  if (!stateEl) return;
  const token = state.features?.acctToken || '';
  const mail = state.features?.acctEmail || '';
  if (!token) {
    proSnap = null;
    paintPro(null);
    stateEl.textContent = 'مش مسجل دخول';
    const hint = $('#pro-hint');
    if (hint) hint.textContent = 'سجّل من الإعدادات › المظاهر عشان تشوف خطتك والباقي لها';
    return;
  }
  if (proBusy) return;
  // a burst of triggers (tab, focus, visibility at once) is one request
  if (!force && Date.now() - proLastAt < 4000) return;
  proBusy = true;
  proLastAt = Date.now();
  const keep = proSnap && proSnap.token === token ? proSnap : null;
  paintPro(keep, 'جاري التحقق…');
  let r = null;
  try {
    // a harness hook: the render scripts stand in for the account service, nothing else uses it
    r = await (window.__acctCall || bridge.acctCall)({ path: '/api/me', body: null, token });
  } catch { r = null; }
  proBusy = false;
  const e = r?.body?.entitlement;
  if (!r || r.status !== 200 || !e) {
    // the plan he last saw stays: a blip is not a cancellation
    if (keep) { paintPro(keep); return; }
    paintPro(null, r && r.status === 0 ? 'مفيش اتصال بالسيرفر' : 'مش قادر أقرأ الاشتراك');
    const mailEl = $('#pro-mail');
    if (mailEl) mailEl.textContent = mail || '—';
    const hint = $('#pro-hint');
    if (hint) hint.textContent = r?.detail || 'جرّب تاني من الإعدادات › المظاهر › اختبر الاتصال';
    return;
  }
  // (3.3.83) one device per subscription: the service says which machine it is on
  proSnap = {
    token,
    mail: mail || '',
    plan: e.plan || '',
    expires_at: e.expires_at || null,
    active: !!e.active,
    devMsg: r?.body?.device?.message || '',
  };
  paintPro(proSnap);
  // (3.3.85) features.rs gates every Pro switch on this flag, so a plan that changed outside
  // Settings (a code redeemed on the subscription page) opens the Pro features by itself, with no
  // restart and no trip through Settings. A device that belongs to another machine stays locked.
  try {
    const want = !!proSnap.active && !proSnap.devMsg;
    if (!!state.features?.entitled !== want) bridge.setFeatures({ entitled: want });
  } catch {}
}

// (3.3.85) the plan is re-read whenever it can have changed, not only when the tab opens: he pays
// on the subscription page in the browser, so the app hears about it when it takes focus again.
// A code typed in Settings changes the token, and applyFeatures forces a read right there.
window.addEventListener('focus', () => refreshPro());
document.addEventListener('visibilitychange', () => { if (!document.hidden) refreshPro(); });
setInterval(() => {
  if (!state.features?.acctToken || document.hidden) return;
  refreshPro();
}, 5 * 60 * 1000);

// ---------------- clock ----------------
function tickClock() {
  const d = new Date();
  // (3.3.111) the setting decides, not a copy of it: Settings › General › Time format writes
  // "clock24", and time-format.js keeps its own flag for every page. The flag could still be
  // showing the old choice when the pill drew (the closed pill read 21:57 with 12-hour set), so
  // the pill tells the formatter what the setting is before it writes the time.
  const h24 = state.features?.clock24 === true;
  if (window.novaClock24) window.novaClock24(h24);
  const time = d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit', hour12: !h24 });
  const date = d.toLocaleDateString([], { weekday: 'short', month: 'short', day: 'numeric' });
  $('#x-clock').textContent = $('#i-time').textContent = time;
  $('#x-date').textContent = $('#i-date').textContent = date;
  // the narrow island: 12 hours keeps its width by dropping ص / م, so it reads 9:57, never 21:57
  $('#v-time').textContent = h24
    ? d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false })
    : new Intl.DateTimeFormat([], { hour: 'numeric', minute: '2-digit', hour12: true })
        .formatToParts(d).filter((p) => p.type !== 'dayPeriod').map((p) => p.value).join('').trim();
  $('#v-day').textContent = d.toLocaleDateString([], { weekday: 'short', day: 'numeric' });
}
tickClock();
setInterval(() => {
  // (3.3.38) a game is up: the clock has no reason to be written twelve times a minute
  if (state.game && state.game.on && feat('gameSlow')) return;
  tickClock();
}, 5000);

// ---------------- idle pill: rotates clock/weather, CPU/RAM and the next prayer ----------------
let infoSlide = 0;
setInterval(() => {
  if (lastMode !== 'idle') return;
  if (state.game && state.game.on) return;
  showSlide(infoSlide + 1);
}, 6000);

// Shows the n-th slide among those turned on; with all of them off the clock stays.
function showSlide(n) {
  const all = [...$$('.info-slide')];
  let slides = all.filter((s) => !s.hidden && !s.classList.contains('off'));
  if (!slides.length) slides = [all[0]];
  infoSlide = n % slides.length;
  all.forEach((s) => s.classList.toggle('on', s === slides[infoSlide]));
}

bridge.onStats((s) => {
  const set = (id, v) => {
    $(`#i-${id}`).textContent = `${Math.round(v * 100)}%`;
    const bar = $(`#i-${id}-bar`);
    bar.style.width = `${Math.round(v * 100)}%`;
    bar.classList.toggle('warn', v >= 0.7 && v < 0.9);
    bar.classList.toggle('hot', v >= 0.9);
  };
  set('cpu', s.cpu);
  set('ram', s.ram);
  $('#v-cpu').textContent = `${Math.round(s.cpu * 100)}%`;
  $('#v-ram').textContent = `${Math.round(s.ram * 100)}%`;
});

// ---------------- sliders ----------------
function makeSlider(el, { onInput, onCommit } = {}) {
  const fill = el.querySelector('.fill');
  let value = 0;
  let dragging = false;
  const set = (v) => {
    value = Math.max(0, Math.min(1, v));
    fill.style.width = `${value * 100}%`;
    el.setAttribute('aria-valuenow', Math.round(value * 100));
  };
  const at = (e) => {
    const r = el.getBoundingClientRect();
    return (e.clientX - r.left) / r.width;
  };
  el.addEventListener('pointerdown', (e) => {
    dragging = true;
    el.classList.add('drag');
    el.setPointerCapture(e.pointerId);
    set(at(e));
    onInput?.(value);
  });
  el.addEventListener('pointermove', (e) => {
    if (!dragging) return;
    set(at(e));
    onInput?.(value);
  });
  const end = () => {
    if (!dragging) return;
    dragging = false;
    el.classList.remove('drag');
    onCommit?.(value);
  };
  el.addEventListener('pointerup', end);
  el.addEventListener('pointercancel', end);
  return { set, get dragging() { return dragging; } };
}

function throttle(fn, ms) {
  let last = 0;
  let timer = null;
  return (...args) => {
    const wait = ms - (Date.now() - last);
    clearTimeout(timer);
    if (wait <= 0) {
      last = Date.now();
      fn(...args);
    } else {
      timer = setTimeout(() => { last = Date.now(); fn(...args); }, wait);
    }
  };
}

// ---------------- media ----------------
const APP_NAMES = {
  spotify: 'Spotify', chrome: 'Chrome', msedge: 'Edge', firefox: 'Firefox', opera: 'Opera',
  vlc: 'VLC', zunemusic: 'Media Player', microsoftmediaplayer: 'Media Player', applemusic: 'Apple Music',
  brave: 'Brave', telegram: 'Telegram', whatsapp: 'WhatsApp', youtube: 'YouTube',
};
function appName(id) {
  if (!id) return '';
  const raw = id.split('!').pop().split('\\').pop().replace(/\.exe$/i, '');
  const key = raw.toLowerCase().replace(/[^a-z]/g, '');
  for (const k of Object.keys(APP_NAMES)) if (key.includes(k)) return APP_NAMES[k];
  return raw.split('.').pop();
}

function setAccent(r, g, b) {
  document.documentElement.style.setProperty('--accent-rgb', `${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)}`);
}

function setAccentFromImage(img) {
  try {
    const c = document.createElement('canvas');
    c.width = c.height = 24;
    const ctx = c.getContext('2d');
    ctx.drawImage(img, 0, 0, 24, 24);
    const px = ctx.getImageData(0, 0, 24, 24).data;
    let r = 0, g = 0, b = 0, n = 0;
    for (let i = 0; i < px.length; i += 4) {
      const max = Math.max(px[i], px[i + 1], px[i + 2]);
      const min = Math.min(px[i], px[i + 1], px[i + 2]);
      if (max < 50 || max - min < 30) continue; // skip dark / grey pixels
      const wgt = max - min; // favour saturated pixels
      r += px[i] * wgt; g += px[i + 1] * wgt; b += px[i + 2] * wgt; n += wgt;
    }
    if (!n) return setAccent(220, 220, 230);
    r /= n; g /= n; b /= n;
    const k = 235 / Math.max(r, g, b); // lift so the accent reads on dark glass
    setAccent(Math.min(255, r * k), Math.min(255, g * k), Math.min(255, b * k));
  } catch {}
}

// Gradient tile with a note, used until (or when) the player provides no artwork.
function placeholderArt(seed) {
  const c = document.createElement('canvas');
  c.width = c.height = 160;
  const ctx = c.getContext('2d');
  let h = 210;
  for (const ch of seed || '') h = (h * 31 + ch.charCodeAt(0)) % 360;
  const g = ctx.createLinearGradient(0, 0, 160, 160);
  g.addColorStop(0, `hsl(${h}, 70%, 58%)`);
  g.addColorStop(1, `hsl(${(h + 45) % 360}, 65%, 28%)`);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 160, 160);
  ctx.translate(32, 32);
  ctx.scale(4, 4);
  ctx.fillStyle = 'rgba(255,255,255,.88)';
  ctx.fill(new Path2D('M12 3v10.55A4 4 0 1 0 14 17V7h4V3h-6Z'));
  return c.toDataURL('image/png');
}

// (3.3.73) A frame from a video file, drawn in the page: the island shows it as the artwork when
// the player published none and the file carries no cover. Bounded and quiet: a file that will not
// decode, a network path or a slow disk answers null after a few seconds and the placeholder stays.
const frames = new Map();
function frameFor(file) {
  if (frames.has(file)) return Promise.resolve(frames.get(file));
  const p = new Promise((resolve) => {
    let done = false;
    const finish = (v) => {
      if (done) return;
      done = true;
      clearTimeout(to);
      try { v && frames.set(file, v); } catch {}
      if (frames.size > 24) frames.delete(frames.keys().next().value);
      resolve(v);
    };
    const to = setTimeout(() => finish(null), 6000);
    const v = document.createElement('video');
    v.muted = true;
    v.preload = 'auto';
    v.crossOrigin = 'anonymous';
    v.addEventListener('error', () => finish(null), { once: true });
    v.addEventListener('loadeddata', () => {
      const t = Number.isFinite(v.duration) && v.duration > 0 ? Math.min(Math.max(v.duration * 0.1, 1), 10) : 1;
      v.addEventListener('seeked', () => {
        try {
          const size = 256;
          const c = document.createElement('canvas');
          c.width = c.height = size;
          const side = Math.min(v.videoWidth, v.videoHeight) || 1;
          c.getContext('2d').drawImage(v, (v.videoWidth - side) / 2, (v.videoHeight - side) / 2, side, side, 0, 0, size, size);
          finish(c.toDataURL('image/jpeg', 0.86));
        } catch {
          finish(null);
        }
      }, { once: true });
      try { v.currentTime = t; } catch { finish(null); }
    }, { once: true });
    try { v.src = 'file:///' + String(file).replace(/\\/g, '/').replace(/^\/+/, ''); } catch { finish(null); }
  });
  frames.set(file, null);
  p.then((v) => { if (v) frames.set(file, v); });
  return p;
}

function setArt(url) {
  // (3.3.53) with nothing playing there is no artwork, and an <img> left with an empty src paints a
  // broken-image glyph and its alt text over the player. Take the src off entirely instead.
  ['#c-art', '#vc-art', '#p-art', '#m-art', '#m-art-glow'].forEach((sel) => {
    const el = $(sel);
    if (!el) return;
    if (url) { el.src = url; if (sel === '#m-art') el.alt = 'Artwork'; }
    else { el.removeAttribute('src'); if (sel === '#m-art') el.alt = ''; }
  });
  if (!url) return;
  const img = new Image();
  img.onload = () => setAccentFromImage(img);
  img.src = url;
}

function setPlayingUI(playing) {
  const view = $('#v-media');
  view.classList.toggle('playing', playing);
  view.classList.toggle('paused', state.media.has && !playing);
  $$('.eq').forEach((e) => e.classList.toggle('paused', !playing));
}

// True while the user is looking at the player itself (e.g. the YouTube tab in Chrome),
// so the island doesn't repeat what is already on screen.
const BROWSERS = ['chrome', 'msedge', 'firefox', 'brave', 'opera', 'vivaldi'];
const norm = (s) => String(s || '').toLowerCase().replace(/\s+/g, ' ').trim();
function isMediaInFront(m) {
  if (!m.has || !m.fgProc) return false;
  const proc = m.fgProc.toLowerCase();
  const appId = (m.app || '').toLowerCase();
  const sameApp = appId.includes(proc) || (proc === 'firefox' && appId === '308046b0af4a39cb');
  if (!sameApp) return false;
  if (!BROWSERS.includes(proc)) return true;
  // browsers: only when the active tab is the one playing
  const title = norm(m.fgTitle);
  return (!!m.title && title.includes(norm(m.title))) || title.includes('youtube');
}

let lastTrack = null;
let hasRealArt = false;
bridge.onMedia((m) => {
  if (m.error) return;
  const lock = state.playLock;
  if (lock && Date.now() < lock.until && m.has && m.playing !== lock.value) {
    m.playing = lock.value;
    m.pos = mediaPos();
  } else if (lock && m.playing === lock.value) {
    state.playLock = null;
  }
  // (3.3.40) someone else is playing: the island stops being the player and the transport
  // belongs to that app again, which is what the counter disappearing means
  if (m.has && m.playing && state.own.active) ownStop();
  state.media = m;
  state.mediaAt = performance.now();
  state.mediaFront = isMediaInFront(m);

  const key = m.has ? `${m.title}|${m.artist}|${m.app}` : null;
  if (key !== lastTrack) {
    if (key && lastTrack && m.title && !state.mediaFront && feat('trackPeek')) {
      state.peekUntil = Date.now() + 3200;
      setTimeout(render, 3300);
    }
    lastTrack = key;
    hasRealArt = false;
    if (key) setArt(placeholderArt(m.title + m.app));
  }
  if (m.thumb) {
    hasRealArt = true;
    setArt(`data:${m.thumbMime || 'image/png'};base64,${m.thumb}`);
  } else if (m.file) {
    // (3.3.73) no cover from the player: take one frame from the file itself, a little into it
    // rather than frame zero, and keep it for that file so switching back does not grab it again
    frameFor(m.file).then((url) => {
      if (!url || !state.media || state.media.file !== m.file) return;
      hasRealArt = true;
      setArt(url);
    });
  }

  if (m.has) {
    $('#m-title').textContent = $('#p-title').textContent = m.title || 'Unknown';
    const sub = m.artist || m.album || appName(m.app);
    $('#m-artist').textContent = $('#p-artist').textContent = sub;
    $('#p-eyebrow').textContent = appName(m.app) ? `Now Playing · ${appName(m.app)}` : 'Now Playing';
  }
  $('#x-app-name').textContent = m.has ? appName(m.app) || 'Media' : 'Idle';
  $('#v-media').classList.toggle('browser-src', m.has && BROWSERS.some((b) => (m.app || '').toLowerCase().includes(b)) && !(m.app || '').toLowerCase().includes('firefox'));
  $('#v-media').classList.toggle('none', !m.has);
  setPlayingUI(!!m.playing);
  $('#m-progress').classList.toggle('hidden', !(m.dur > 0));

  handleVolume(m);
  handleBrightness(m);
  render();
});

function mediaPos() {
  const m = state.media;
  let pos = m.pos || 0;
  if (m.playing) pos += (performance.now() - state.mediaAt) / 1000;
  return Math.min(pos, m.dur || 0);
}

const seek = makeSlider($('#m-bar'), {
  onCommit: (v) => {
    const m = state.media;
    if (!m.has || !(m.dur > 0)) return;
    const sec = v * m.dur;
    bridge.mediaCmd(`seek ${sec.toFixed(1)}`);
    state.media.pos = sec;
    state.mediaAt = performance.now();
  },
});

function tickProgress() {
  const m = state.media;
  if (!m.has || !(m.dur > 0)) return;
  const pos = seek.dragging ? parseFloat($('#m-bar').getAttribute('aria-valuenow')) / 100 * m.dur : mediaPos();
  $('#m-pos').textContent = fmt(pos);
  $('#m-dur').textContent = `-${fmt(m.dur - pos)}`;
  if (!seek.dragging) seek.set(pos / m.dur);
}

$$('[data-cmd]').forEach((btn) =>
  btn.addEventListener('click', () => {
    const cmd = btn.dataset.cmd;
    bridge.mediaCmd(cmd);
    if (cmd === 'toggle' && state.media.has) {
      // optimistic UI; hold it until the player reports the new state (it lags ~0.5 s),
      // otherwise the island morphs back and forth for a moment
      state.media.pos = mediaPos();
      state.mediaAt = performance.now();
      state.media.playing = !state.media.playing;
      state.playLock = { value: state.media.playing, until: Date.now() + 1800 };
      setPlayingUI(state.media.playing);
      render();
    }
  })
);

// ---------------- mini player ----------------
const pipBtn = $('#pip-btn');
function flashError(text) {
  const el = $('#m-artist');
  const prev = el.textContent;
  el.textContent = text;
  el.classList.add('err');
  setTimeout(() => {
    el.classList.remove('err');
    el.textContent = prev;
  }, 3500);
}
pipBtn.addEventListener('click', async () => {
  const m = state.media;
  if (!m.has || pipBtn.classList.contains('busy')) return;
  pipBtn.classList.add('busy');
  const res = await bridge.miniOpen({ app: m.app, title: m.title, pos: mediaPos(), playing: !!m.playing });
  pipBtn.classList.remove('busy');
  if (!res?.ok) {
    flashError(res?.error === 'no-url' ? "Couldn't find this video's YouTube link" : 'Works with YouTube in Chrome, Edge or Brave');
    return;
  }
  state.hover = false;
  state.pinned = false;
  render();
});

// ---------------- volume ----------------
function volIconClass(el, vol, muted) {
  el.classList.toggle('vol-mute', muted || vol === 0);
  el.classList.toggle('vol-low', !muted && vol > 0 && vol < 0.4);
}

const sendVol = throttle((v) => bridge.mediaCmd(`vol ${v.toFixed(3)}`), 60);
function setVolume(v) {
  state.vol = Math.round(Math.max(0, Math.min(1, v)) * 100) / 100;
  state.muted = false;
  state.volLockUntil = Date.now() + 900;
  volSlider.set(state.vol);
  showVolPct(state.vol, false);
  sendVol(state.vol);
}
function showVolPct(vol, muted) {
  volIconClass($('.vol'), vol, muted);
  $('#vol-pct').textContent = muted ? 'Muted' : `${Math.round(vol * 100)}%`;
}
const volSlider = makeSlider($('#vol-slider'), { onInput: setVolume });

$('#vol-btn').addEventListener('click', () => {
  state.muted = !state.muted;
  state.volLockUntil = Date.now() + 900;
  showVolPct(state.vol ?? 0, state.muted);
  bridge.mediaCmd('mute');
});

island.addEventListener('wheel', (e) => {
  if (e.target.closest('.picker-list, .clip-list, .shelf-items') || state.vol === null) return;
  e.preventDefault();
  // proportional to the scroll distance: one mouse notch ≈ 3%, touchpads move in fine steps
  const perPx = e.deltaMode === 1 ? 0.01 : 0.0003;
  const step = Math.max(-0.05, Math.min(0.05, -e.deltaY * perPx));
  setVolume(state.vol + step);
  if (state.tab !== 'media' || lastMode !== 'expanded') showHud('vol', state.vol, false);
}, { passive: false });

function handleVolume(m) {
  if (typeof m.vol !== 'number') return;
  const locked = Date.now() < state.volLockUntil;
  const changed = state.vol !== null && (Math.abs(m.vol - state.vol) > 0.004 || !!m.muted !== state.muted);
  if (locked) return;
  state.vol = m.vol;
  state.muted = !!m.muted;
  if (!volSlider.dragging) volSlider.set(m.vol);
  showVolPct(m.vol, state.muted);
  if (changed && !(lastMode === 'expanded' && state.tab === 'media')) showHud('vol', m.vol, state.muted);
}

// ---------------- brightness ----------------
const sendBright = throttle((v) => bridge.mediaCmd(`bright ${Math.round(v * 100)}`), 150);
const brightSlider = makeSlider($('#bright-slider'), {
  onInput: (v) => {
    state.bright = Math.round(v * 100);
    state.brightLockUntil = Date.now() + 2500;
    $('#bright-val').textContent = `${state.bright}%`;
    sendBright(v);
  },
});

function handleBrightness(m) {
  if (typeof m.bright !== 'number') return;
  $('#bright-row').hidden = m.bright < 0;
  if (m.bright < 0 || Date.now() < state.brightLockUntil) return;
  const changed = state.bright >= 0 && m.bright !== state.bright;
  state.bright = m.bright;
  if (!brightSlider.dragging) brightSlider.set(m.bright / 100);
  $('#bright-val').textContent = `${m.bright}%`;
  if (changed && lastMode !== 'expanded') showHud('bright', m.bright / 100);
}

// ---------------- toasts & HUD ----------------
let toastTimer = null;
// state.toastAction: what a click on the current toast does (set right after showToast)
function showToast(kind, label, value, pct, ms = 3200) {
  // (3.3.38) playing, and notifications are muted: the toast never appears
  if (state.game && state.game.on && feat('gameQuiet')) return;
  state.toastAction = null;
  const t = $('.l-toast');
  t.className = `layer l-toast ${kind}`;
  $('#t-label').textContent = label;
  $('#t-value').textContent = value;
  $('.l-toast .batt b').style.width = `${Math.round((pct ?? 0) * 100)}%`;
  $('.t-bar b').style.width = `${Math.round((pct ?? 0) * 100)}%`;
  // vertical variant
  $('.l-vtoast').className = `layer vlayer l-vtoast ${kind}`;
  $('#vt-value').textContent = kind === 'done' ? 'Done' : value;
  $('.v-bar b').style.height = `${Math.round((pct ?? 0) * 100)}%`;
  state.toast = kind;
  state.toastUntil = Date.now() + ms;
  render();
  clearTimeout(toastTimer);
  toastTimer = setTimeout(render, ms + 50);
}

function showHud(kind, value, muted) {
  if (!feat(kind === 'vol' ? 'hudVolume' : 'hudBrightness')) return;
  const pct = muted ? 0 : value;
  showToast(kind, '', muted ? 'Muted' : `${Math.round(value * 100)}%`, pct, 1600);
  if (kind === 'vol') {
    volIconClass($('.l-toast'), value, !!muted);
    volIconClass($('.l-vtoast'), value, !!muted);
  }
}

// ---------------- battery ----------------
if (navigator.getBattery) {
  navigator.getBattery().then((b) => {
    let lowShown = false;
    const pct = () => `${Math.round(b.level * 100)}%`;
    b.addEventListener('chargingchange', () => {
      if (!feat('battery')) return;
      if (b.charging) showToast('charging', 'Charging', pct(), b.level);
      else showToast(b.level <= 0.2 ? 'low' : 'battery', 'On Battery', pct(), b.level);
    });
    b.addEventListener('levelchange', () => {
      if (!b.charging && b.level <= 0.2 && !lowShown && feat('battery')) {
        lowShown = true;
        showToast('low', 'Low Battery', pct(), b.level, 4500);
      }
      if (b.level > 0.2) lowShown = false;
    });
  });
}

// ---------------- file drag & drop (routes to the shelf) ----------------
const hasFiles = (e) => Array.from(e.dataTransfer?.types || []).includes('Files');
function endDrop() {
  state.dragging = false;
  island.classList.remove('dropping');
  render();
}
window.addEventListener('dragenter', (e) => {
  // with the Shelf tab switched off the island doesn't take files at all
  if (internalDrag || !hasFiles(e) || !feat('tabShelf')) return;
  e.preventDefault();
  if (!state.dragging) {
    state.dragging = true;
    island.classList.add('dropping');
    selectTab('shelf');
    render();
  }
});
window.addEventListener('dragover', (e) => {
  if (internalDrag || !hasFiles(e) || !feat('tabShelf')) return;
  e.preventDefault();
  e.dataTransfer.dropEffect = 'copy';
});
window.addEventListener('dragleave', (e) => {
  if (!e.relatedTarget) endDrop();
});
window.addEventListener('drop', (e) => {
  e.preventDefault();
  const files = Array.from(e.dataTransfer.files || []);
  endDrop();
  if (internalDrag || !files.length) return;
  if (!bridge.shelf.addFiles(files)) showToast('dl-error', "Couldn't add these files to the shelf", '', 0, 3500);
});
document.addEventListener('pointermove', (e) => {
  if (internalDrag && e.buttons === 0) internalDrag = false;
});

// ---------------- timer ----------------
const RING = 276.46;

// (3.4.0) One countdown in the whole app. The state lives in features (timerTotal, timerLeft,
// timerEnd, timerPhase) so the dock shows the same number and can start or pause it too. The page
// pushes on every change of state - never on a tick, so features.json is not written every second -
// and adopts what it finds when the dock was the one that changed it.
let lastTimerPush = '';
function pushTimer() {
  const t = state.timer;
  const running = !!t.running && t.endAt > 0;
  const v = {
    timerTotal: Math.round(t.total || 0),
    timerLeft: Math.round(running ? Math.max(0, (t.endAt - Date.now()) / 1000) : t.remaining || 0),
    timerEnd: running ? Math.round(t.endAt) : 0,
    timerPhase: t.phase || '',
  };
  const key = JSON.stringify(v);
  if (key === lastTimerPush) return;
  lastTimerPush = key;
  try { bridge.setFeatures(v); } catch {}
}
function adoptTimer() {
  const f = state.features || {};
  const end = Number(f.timerEnd || 0);
  const total = Number(f.timerTotal || 0);
  const left = Number(f.timerLeft || 0);
  const phase = f.timerPhase || null;
  const t = state.timer;
  const same = Math.round(t.total || 0) === total
    && (end ? (t.running && Math.round(t.endAt) === end) : (!t.running && Math.round(t.remaining || 0) === left))
    && (t.phase || '') === (phase || '');
  if (same) return false;
  state.timer = { total, remaining: left, endAt: end, running: end > 0, phase };
  island.classList.toggle('focus-on', phase === 'focus');
  island.classList.toggle('break-on', phase === 'break');
  $$('[data-min]').forEach((b) => b.classList.toggle('sel', Number(b.dataset.min) * 60 === total));
  lastTimerPush = JSON.stringify({ timerTotal: total, timerLeft: left, timerEnd: end, timerPhase: phase || '' });
  return true;
}

function setTimer(min, phase = null) {
  state.timer = { total: min * 60, remaining: min * 60, endAt: 0, running: false, phase };
  island.classList.toggle('focus-on', phase === 'focus');
  island.classList.toggle('break-on', phase === 'break');
  $$('[data-min]').forEach((b) => b.classList.toggle('sel', Number(b.dataset.min) === min));
  drawTimer();
  pushTimer();
  render();
}

function drawTimer() {
  const t = state.timer;
  const rem = t.running ? Math.max(0, (t.endAt - Date.now()) / 1000) : t.remaining;
  const text = fmt(Math.ceil(rem));
  $('#tm-digits').textContent = text;
  $('#c-time').textContent = $('#vc-time').textContent = text;
  $('#tm-ring').style.strokeDashoffset = t.total ? RING * (1 - rem / t.total) : RING;
  const started = t.remaining > 0 && t.remaining < t.total;
  $('#tm-start').textContent = t.running ? 'Pause' : started ? 'Resume' : 'Start';
  const label = t.phase === 'focus' ? `Focus ${focus.round + 1}` : t.phase === 'break' ? 'Break' : 'Running';
  $('#tm-state').textContent = t.running ? label : started ? 'Paused' : t.total ? 'Ready' : 'Pick a time';
  $('#tm-focus').classList.toggle('sel', !!t.phase);
  $('#tm-reset').disabled = !t.total;
  return rem;
}

// One AudioContext for every sound: Chromium limits how many can be open, so creating one
// per alert made sounds silently stop after a while.
let audioCtx = null;
function playTones(notes, { peak = 0.25, attack = 0.02, decay = 0.35, type = 'sine' } = {}) {
  try {
    audioCtx ||= new AudioContext();
    if (audioCtx.state === 'suspended') audioCtx.resume();
    const t0 = audioCtx.currentTime;
    for (const [d, f] of notes) {
      const o = audioCtx.createOscillator();
      const g = audioCtx.createGain();
      o.type = type;
      o.frequency.value = f;
      g.gain.setValueAtTime(0.0001, t0 + d);
      g.gain.exponentialRampToValueAtTime(peak, t0 + d + attack);
      g.gain.exponentialRampToValueAtTime(0.0001, t0 + d + decay);
      o.connect(g).connect(audioCtx.destination);
      o.start(t0 + d);
      o.stop(t0 + d + decay + 0.05);
    }
  } catch {}
}

function beep() {
  playTones([[0, 880], [0.22, 1108], [0.44, 1318]], { peak: 0.25, decay: 0.35 });
}

$$('[data-min]').forEach((b) => b.addEventListener('click', () => setTimer(Number(b.dataset.min))));

$('#tm-start').addEventListener('click', () => {
  if (!state.timer.total) setTimer(5);
  const t = state.timer;
  if (t.running) {
    t.remaining = Math.max(0, (t.endAt - Date.now()) / 1000);
    t.running = false;
  } else if (t.remaining > 0) {
    t.endAt = Date.now() + t.remaining * 1000;
    t.running = true;
  }
  drawTimer();
  pushTimer();
  render();
});

// ---- focus sessions: focus, then a break that starts by itself (longer after every 4th) ----
const focus = { round: 0 };
function startPhase(phase) {
  const f = state.features;
  const min = phase === 'focus' ? f.focusMin || 25 : (focus.round % 4 === 0 ? f.longBreakMin || 15 : f.breakMin || 5);
  setTimer(min, phase);
  state.timer.endAt = Date.now() + state.timer.remaining * 1000;
  state.timer.running = true;
  drawTimer();
  pushTimer();
  render();
  // Nova puts her headband on and opens her laptop
  if (phase === 'focus' && feat('novaFocus')) {
    $('.sc-laptop-time').textContent = `${min}:00`;
    window.playScene?.({
      who: 'nova', props: ['band', 'laptop'], arms: 'type', tone: 'focus', badge: '🎯 Focus',
      title: 'Focus time',
      sub: `<b>${min} min</b> of deep work — reminders stay quiet until it ends`,
      ms: 6000,
    });
  }
}
// while focusing, reminders and other gentle interruptions wait
const focusing = () => state.timer.phase === 'focus' && timerActive();
$('#tm-focus').addEventListener('click', () => {
  if (state.timer.phase) return;
  focus.round = 0;
  startPhase('focus');
});

$('#tm-reset').addEventListener('click', () => {
  focus.round = 0;
  island.classList.remove('focus-on', 'break-on');
  state.timer = { total: 0, remaining: 0, endAt: 0, running: false };
  $$('[data-min]').forEach((b) => b.classList.remove('sel'));
  drawTimer();
  pushTimer();
  render();
});

setInterval(() => {
  if (!state.timer.running) return;
  const rem = drawTimer();
  if (rem <= 0 && state.timer.phase) {
    const wasFocus = state.timer.phase === 'focus';
    island.classList.add('alert');
    setTimeout(() => island.classList.remove('alert'), 1000);
    if (wasFocus) {
      focus.round++;
      startPhase('break');
      const brk = Math.round(state.timer.total / 60);
      const shown = feat('novaFocus') && window.playScene?.({
        who: 'nova', props: ['band'], arms: 'rest', tone: 'focus', badge: '🎯 Focus',
        title: 'Well done! 🎉',
        sub: `Focus session <b>${focus.round}</b> done · <b>${brk} min</b> break`,
        ms: 8000,
      });
      if (!shown) showToast('done', `Focus ${focus.round} done`, `Break ${brk} min`, 0, 4500);
      celebrate(['#ff6b6b', '#ffd479', '#ff9f0a']);
      playTones([[0, 784], [0.2, 988]], { peak: 0.2, decay: 0.6 });
    } else {
      setTimer(state.features.focusMin || 25, null);
      pushTimer();
      island.classList.remove('focus-on', 'break-on');
      showToast('done', 'Break over', 'Focus', 0, 9000);
      state.toastAction = () => startPhase('focus');
      beep();
    }
    return;
  }
  if (rem <= 0) {
    state.timer = { total: 0, remaining: 0, endAt: 0, running: false };
    $$('[data-min]').forEach((b) => b.classList.remove('sel'));
    drawTimer();
    pushTimer();
    showToast('done', 'Timer Done', '', 0, 4000);
    island.classList.add('alert');
    setTimeout(() => island.classList.remove('alert'), 1000);
    beep();
  }
}, 250);

// ---------------- settings ----------------
const TAB_FEATURE = { media: 'tabMedia', apps: 'tabApps', shelf: 'tabShelf', prayer: 'tabPrayer', timer: 'tabTimer', system: 'tabSystem' };

// Hide tabs that are switched off (Downloads shows itself only around download activity).
function refreshTabs() {
  let changed = false;
  $$('.tab').forEach((b) => {
    const t = b.dataset.tab;
    // Downloads shows itself around download activity, Radio only with its plugin
    const hide = t === 'downloads' ? !state.dl.tab : t === 'radio' ? !state.radioTab : !feat(TAB_FEATURE[t]);
    if (b.hidden !== hide) {
      b.hidden = hide;
      changed = true;
    }
  });
  if ($(`.tab[data-tab="${state.tab}"]`)?.hidden) {
    const first = [...$$('.tab')].find((b) => !b.hidden);
    if (first) selectTab(first.dataset.tab);
  } else if (changed) {
    fitTabStrip();
  }
}

function applyFeatures(f) {
  const hadToken = state.features?.acctToken || '';
  state.features = f || {};
  // (3.3.85) activating a code in Settings writes a new token: the Pro view reads the new plan at
  // once instead of waiting for the next tick, and switches without a restart.
  const nowToken = state.features?.acctToken || '';
  if (nowToken !== hadToken && document.getElementById('pro-state')) refreshPro(true);
  // performance options (or the battery saver): a solid island, and no movement
  document.body.classList.toggle('no-blur', state.features.noBlur === true);
  document.body.classList.toggle('no-anim', state.features.noAnimations === true);
  // the island's theme (themes.css); a theme without glass needs no backdrop
  document.body.dataset.theme = state.features.theme === 'custom' ? (state.features.userTheme || 'original') : (state.features.theme || 'original');
  document.body.classList.toggle('th-solid', !getComputedStyle(document.body).getPropertyValue('--th-glass').trim());
  $$('[data-feat]').forEach((el) => el.classList.toggle('off', !feat(el.dataset.feat)));
  if ($('.info-slide.on')?.classList.contains('off')) showSlide(0);
  // (3.4.0) the dock can start or pause the same countdown: take what it changed
  if (typeof adoptTimer === 'function' && adoptTimer()) {
    drawTimer();
    render();
  }
  refreshTabs();
  render();
  window.dispatchEvent(new CustomEvent('island:features', { detail: state.features }));
}
bridge.onFeatures(applyFeatures);
// a screen recorder is running (NVIDIA Instant Replay, OBS): a glass theme turns solid until it's gone
bridge.onRecording((on) => document.body.classList.toggle('th-rec', !!on));
bridge.onSaver((s) => showToast('saver', s.on ? 'Battery saver is on' : 'Battery saver is off', s.pct >= 0 ? `${s.pct}%` : '', 0, 3500));
// (3.3.101) on the way out the glass capture is already gone, and the clip fell back to white for the
// last frames of the collapse (his recording: dark navy, then a light surface with ghosted icons).
// The page paints its own solid surface the moment it hears it is hiding, so it fades in its colour.
bridge.onVisibility((v) => {
  state.visible = !!v;
  const el = document.getElementById('island');
  if (el) el.classList.toggle('hiding', !v);
  render();
});
bridge.features().then(applyFeatures);
$('#open-settings').addEventListener('click', () => bridge.openSettings());
// (3.3.49) the Pro area's button opens the page that manages the subscription
$('#pro-open')?.addEventListener('click', () => bridge.openSettings());
// (3.3.50) the speaker row: a slider that acts as it moves, and a mute that toggles
$('#mx-dev-slider')?.addEventListener('input', (e) => {
  const p = $('#mx-dev-pct');
  if (p) p.textContent = `${e.target.value}%`;
});
$('#mx-dev-slider')?.addEventListener('change', (e) => bridge.mixerSet({ pid: 0, volume: Number(e.target.value) / 100 }));
$('#nf-clear')?.addEventListener('click', async () => {
  await (window.__notifClear || bridge.notifClear)();
  const box = $('#nf-list');
  if (box) box.innerHTML = '';
  refreshNotif();
});
$('#mx-dev-mute')?.addEventListener('click', (e) => {
  const b = e.currentTarget;
  b.classList.toggle('on');
  bridge.mixerSet({ pid: 0, mute: b.classList.contains('on') });
});

selectTab('media');
drawTimer();
render();
wake(1500);
