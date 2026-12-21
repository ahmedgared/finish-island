// Embeds the app's page files from the repo root, exactly as they are, and writes a SHA-256 manifest
// of them. The repo is only read. A changed page file changes MANIFEST, which the parity tests use to
// know the golden screenshots must be taken again.
// What 1.8 changes or adds (1.7 files are never edited):
//   nova-next/pages/<path>   a page file of 1.8's own; it replaces the repo's file of the same path
//   PATCHES                  a small edit to a repo file, made here; the build stops if the text it
//                            replaces isn't there exactly once (the 1.7 file changed: look again)
use std::{env, fmt::Write as _, fs, path::{Path, PathBuf}};

use sha2::{Digest, Sha256};

// (folder, extensions) served under https://nova.island/<path>
const SERVED: &[(&str, &[&str])] = &[
    ("", &["html", "css", "js"]),
    ("views", &["js"]),
    ("fonts", &["ttf"]),
    ("prefs", &["html", "css", "js"]),
    ("prefs/apps", &["png"]),
    ("mini", &["html", "css", "js"]),
    ("dock", &["html", "css", "js"]),
];
// single files outside those folders
const EXTRA: &[&str] = &["build/icon.png", "build/icon.ico", "plugins-catalog.json"];
// never served: the preload files run as the bridge (PRELOAD_*), not as pages
const SKIP: &[&str] = &["preload.js", "prefs/preload.js", "mini/preload.js", "dock/preload.js", "nova.js", "apps.js", "browser-downloads.js",
    "calendar.js", "downloads.js", "features.js", "log.js", "mini.js", "network.js", "news.js", "plugins.js", "prayer.js",
    "prefs-window.js", "privacy.js", "settings.js", "shelf.js", "signing.js", "smartclip.js", "system.js", "updater.js"];

const OVERLAY: &str = "nova-next/pages";
// preload files in the overlay: bridges, not pages
const OVERLAY_PRELOADS: &[&str] = &["radio/preload.js", "tasks/preload.js", "dock/preload.js"];
const PATCHES: &[(&str, &str, &str)] = &[
    // (3.3.5) the seven card shapes: the island's own button, the Settings picker, and the box the
    // narrow panel needs (the shape sizes the card, so the island is placed against that size)
    (
        "index.html",
        "  <script src=\"views/look.js\"></script>\n",
        "  <script src=\"views/look.js\"></script>\n  <script src=\"views/modes.js\"></script>\n",
    ),
    (
        "prefs/index.html",
        "  <script src=\"prefs-extras.js\"></script>\n",
        "  <script src=\"prefs-extras.js\"></script>\n  <script src=\"prefs-modes.js\"></script>\n",
    ),
    (
        "renderer.js",
        "const COMPACT_WIDE = 380; // compact with a title (media / download)\n",
        "const COMPACT_WIDE = 380; // compact with a title (media / download)\n// (3.3.5) the card shapes that need a box of their own (style-3.css sets the same --w/--h)\nconst MODE_DIMS = { m3: [340, 300] };\n",
    ),
    (
        "renderer.js",
        "  let [w, h] = (anchor.vertical ? VDIMS : DIMS)[lastMode] || DIMS.idle;\n",
        "  let [w, h] = (anchor.vertical ? VDIMS : DIMS)[lastMode] || DIMS.idle;\n  const md = MODE_DIMS[document.documentElement.dataset.mode];\n  if (md && lastMode === 'expanded' && !anchor.vertical) [w, h] = md;\n  // (3.3.6) and never larger than the window the island lives in: at 125% scaling the page is\n  // 512x256 CSS px, so a 548px card was placed off-centre and clipped\n  if (lastMode === 'expanded' && !anchor.vertical) [w, h] = [Math.min(w, window.innerWidth - 8), Math.min(h, window.innerHeight - 8)];\n",
    ),
    // Quran Radio plays surahs from mp3quran's server (1.8)
    ("index.html", "https://qurango.net https://*.qurango.net", "https://qurango.net https://*.qurango.net https://cdn.mp3quran.net"),
    // the island's own styles in 1.8 (style-2.css), after 1.7's
    ("index.html", "  <link rel=\"stylesheet\" href=\"style.css\">\n", "  <link rel=\"stylesheet\" href=\"style.css\">\n  <link rel=\"stylesheet\" href=\"style-2.css\">\n"),
    // the radio window and the radio's state for it, and opening the app of a notification (1.8)
    (
        "preload.js",
        "  pluginSet: (id, key, value) => ipcRenderer.send('plugin-setting', id, key, value),\n",
        "  pluginSet: (id, key, value) => ipcRenderer.send('plugin-setting', id, key, value),\n  radioOpen: () => ipcRenderer.send('radio-open'),\n  appNotifyOpen: (id) => ipcRenderer.send('app-notify-open', id),\n  radioNow: (s) => ipcRenderer.send('radio-now', s),\n  radioSuwar: () => ipcRenderer.invoke('radio-suwar'),\n  onRadioPlay: on('radio-play'),\n",
    ),
    // other apps' notifications on the island, off by default (1.8)
    (
        "prefs/index.html",
        "<label class=\"row\"><b>Mic &amp; camera dots</b><input type=\"checkbox\" class=\"sw\" data-feature=\"privacyDots\"></label>\n",
        "<label class=\"row\"><b>Mic &amp; camera dots</b><input type=\"checkbox\" class=\"sw\" data-feature=\"privacyDots\"></label>\n            <label class=\"row\"><div class=\"txt\"><b>App notifications on the island</b><small>WhatsApp, Telegram and other apps. Turn off Windows' own banners to see each one once</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"appNotify\"></label>\n",
    ),
    // Apps tab: the open apps first (1.8)
    (
        "prefs/index.html",
        "            <label class=\"row\"><b>New track card</b><input type=\"checkbox\" class=\"sw\" data-feature=\"trackPeek\"></label>\n          </div>\n        </div>\n",
        "            <label class=\"row\"><b>New track card</b><input type=\"checkbox\" class=\"sw\" data-feature=\"trackPeek\"></label>\n          </div>\n        </div>\n        <div class=\"group\">\n          <h2>Apps</h2>\n          <div class=\"card\">\n            <label class=\"row\"><div class=\"txt\"><b>Open apps first</b><small>Apps with a window open come first in the Apps tab</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"appsRunningFirst\"></label>\n          </div>\n        </div>\n",
    ),
    // (3.3.68) Pro: open on a click only, never on hover. Off by default, so nothing changes for
    // anyone who does not ask for it. It goes after the Apps patch above: that patch rewrites the
    // text this row used to be anchored on, and a patch must match exactly once.
    (
        "prefs/index.html",
        "<b>Open apps first</b><small>Apps with a window open come first in the Apps tab</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"appsRunningFirst\"></label>\n",
        "<b>Open apps first</b><small>Apps with a window open come first in the Apps tab</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"appsRunningFirst\"></label>\n            <label class=\"row\"><div class=\"txt\"><b>Open on click only <i class=\"pro-badge\">Pro</i></b><small>The island no longer opens when the mouse passes over it; a click still opens it</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"clickOnly\"></label>\n",
    ),
    // (3.3.69) stay over a fullscreen app, off by default. Anchored on the click-only row above,
    // which is inserted by the patch just before this one.
    (
        "prefs/index.html",
        "<b>Open on click only <i class=\"pro-badge\">Pro</i></b><small>The island no longer opens when the mouse passes over it; a click still opens it</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"clickOnly\"></label>\n",
        "<b>Open on click only <i class=\"pro-badge\">Pro</i></b><small>The island no longer opens when the mouse passes over it; a click still opens it</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"clickOnly\"></label>\n            <label class=\"row\"><div class=\"txt\"><b>Stay over fullscreen apps</b><small>Games and videos: the island stays on top in its small form. Notifications still show; the panel does not open there</small></div><input type=\"checkbox\" class=\"sw\" data-feature=\"fullscreenKeep\"></label>\n",
    ),
    // Settings: its own 1.8 styles, and Telegram beside Facebook (1.8)
    ("prefs/index.html", "  <link rel=\"stylesheet\" href=\"prefs.css\">
", "  <link rel=\"stylesheet\" href=\"prefs.css\">
  <link rel=\"stylesheet\" href=\"prefs-2.css\">
"),
    // Reminders and scenes (water, the adhan) that never left (1.8.1): hovering pauses their
    // countdown, and a card that opened under a mouse resting there (the browser's tabs) counted
    // as hovered, so it stayed until the mouse moved. Now only a mouse that moved since the card
    // came pauses it. scene.js keeps the record for both.
    (
        "views/scene.js",
        "  let lastTick = Date.now();\n",
        r#"  let lastTick = Date.now();
  let shownAt = 0;
  // the mouse's last real move over the island: synthetic moves (the window starting to take
  // the mouse under a cursor that stands still) repeat the last point and don't count
  let lastPt = null;
  let movedAt = 0;
  document.addEventListener('mousemove', (e) => {
    const p = [e.screenX, e.screenY];
    if (lastPt && Math.hypot(p[0] - lastPt[0], p[1] - lastPt[1]) > 3) movedAt = Date.now();
    lastPt = p;
  }, { passive: true });
  // a new card starts from where the mouse is now
  window.addEventListener('island:mode', () => { lastPt = null; });
  window.mouseMovedSince = (t) => movedAt >= t;
"#,
    ),
    ("views/scene.js", "    state.sceneUntil = Date.now() + total;\n", "    state.sceneUntil = Date.now() + total;\n    shownAt = Date.now();\n"),
    // Settings › Plugins: Tasks gets its own icon (1.7 had one icon, the radio's, for every plugin)
    (
        "prefs/prefs.js",
        "<span class=\"plug-ico\">${PLUG_ICON}</span>",
        "<span class=\"plug-ico${p.kind === 'tasks' || p.id === 'tasks' ? ' tasks' : ''}\">${p.kind === 'tasks' || p.id === 'tasks' ? '<svg viewBox=\"0 0 24 24\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"5\"/><path d=\"m8 12.5 3 3 5-6\"/></svg>' : PLUG_ICON}</span>",
    ),
    // Tasks on the island (1.8.3): a tab after Timer while the plugin is on, its view, its script
    (
        "index.html",
        "            <button role=\"tab\" data-tab=\"system\" class=\"tab\" aria-label=\"System\">",
        "            <button role=\"tab\" data-tab=\"tasks\" class=\"tab\" aria-label=\"Tasks\" hidden>\n              <svg class=\"s\" viewBox=\"0 0 24 24\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"5\"/><path d=\"m8 12.5 3 3 5-6\"/></svg><span>Tasks</span><i class=\"badge\" id=\"tasks-badge\"></i>\n            </button>\n            <button role=\"tab\" data-tab=\"system\" class=\"tab\" aria-label=\"System\">",
    ),
    (
        "index.html",
        "        <section id=\"v-system\" class=\"view\" role=\"tabpanel\">",
        "        <section id=\"v-tasks\" class=\"view\" role=\"tabpanel\">\n          <div class=\"tk\">\n            <div class=\"tk-head\">\n              <b>Tasks</b><span class=\"sub\" id=\"tk-count\"></span>\n              <button class=\"pill small\" id=\"tk-open\">Open</button>\n            </div>\n            <div class=\"tk-list\" id=\"tk-list\"></div>\n          </div>\n        </section>\n        <section id=\"v-system\" class=\"view\" role=\"tabpanel\">",
    ),
    ("index.html", "  <script src=\"views/radio.js\"></script>\n", "  <script src=\"views/radio.js\"></script>\n  <script src=\"views/tasks.js\"></script>\n"),
    ("renderer.js", "t === 'radio' ? !state.radioTab : ", "t === 'radio' ? !state.radioTab : t === 'tasks' ? !state.tasksTab : "),
    // Tasks (1.8.3): the island's list, finishing one, snoozing a reminder, opening the window
    (
        "preload.js",
        "  onShelf: on('shelf'),\n",
        "  onShelf: on('shelf'),\n  onTasks: on('tasks'),\n  onTaskDue: on('task-due'),\n  tasksList: () => ipcRenderer.invoke('tasks-list'),\n  taskDone: (id, done) => ipcRenderer.send('tasks-done', id, done),\n  taskSnooze: (id, minutes) => ipcRenderer.send('tasks-snooze', id, minutes),\n  tasksOpen: () => ipcRenderer.send('tasks-open'),\n",
    ),
    // Clipboard (1.8.3): a clip's whole text, and pinning one (views/system.js in the overlay)
    (
        "preload.js",
        "    clearClips: () => ipcRenderer.send('clip-clear'),\n",
        "    clearClips: () => ipcRenderer.send('clip-clear'),\n    clipFull: (i) => ipcRenderer.invoke('clip-full', i),\n    pinClip: (i, on) => ipcRenderer.send('clip-pin', i, on),\n",
    ),
    // (1.8.4) the early part of the Arabic layer, in <head>: right to left and hidden until the
    // Arabic is in place, so English doesn't flash first (pages/prefs/i18n-early.js)
    ("prefs/index.html", "  <link rel=\"stylesheet\" href=\"prefs-2.css\">
", "  <link rel=\"stylesheet\" href=\"prefs-2.css\">
  <script src=\"i18n-early.js\"></script>
"),
    ("prefs/index.html", "<small>Kept in memory only</small>", "<small>Kept in memory only; clips you pin are saved on this PC</small>"),
    // Desktop widgets (1.8): Settings › Widgets, after Island, the panel for the desktop's widgets
    // (pages/prefs/widgets.js fills it; the widgets themselves are native, nova-render)
    (
        "prefs/index.html",
        "      <a href=\"#themes-page\" data-page=\"themes-page\">",
        "      <a href=\"#widgets\" data-page=\"widgets\"><svg viewBox=\"0 0 24 24\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"8\" rx=\"2.5\"/><rect x=\"3\" y=\"13\" width=\"8\" height=\"8\" rx=\"2.5\"/><rect x=\"13\" y=\"13\" width=\"8\" height=\"8\" rx=\"2.5\"/></svg>Widgets</a>\n      <a href=\"#themes-page\" data-page=\"themes-page\">",
    ),
    (
        "prefs/index.html",
        "      <section id=\"themes-page\" class=\"page\">\n",
        "      <section id=\"widgets\" class=\"page\">\n        <h1>Widgets</h1>\n        <div class=\"group\">\n          <div class=\"card\">\n            <label class=\"row\"><div class=\"txt\"><b>Show widgets on the desktop</b><small>Click a widget below to put it on your desktop. Drag it there to place it; right-click it for more</small></div><input type=\"checkbox\" class=\"sw\" id=\"wg-on\"></label>\n          </div>\n        </div>\n        <div class=\"group\">\n          <h2>On your desktop</h2>\n          <div class=\"card\" id=\"wg-now\"></div>\n        </div>\n        <div class=\"group\">\n          <h2>Add a widget</h2>\n          <div class=\"wg-gallery\" id=\"wg-gallery\"></div>\n        </div>\n        <div class=\"group\">\n          <h2>Add a ready group</h2>\n          <div class=\"wg-gallery\" id=\"wg-groups\"></div>\n        </div>\n        <div class=\"group\">\n          <div class=\"card\">\n            <div class=\"row\"><div class=\"txt\"><b>Put them back in place</b><small>Every widget to the first clear place from the top-right corner of the screen</small></div><button class=\"btn\" id=\"wg-reset\">Reset places</button></div>\n          </div>\n        </div>\n      </section>\n      <section id=\"themes-page\" class=\"page\">\n",
    ),
    ("prefs/index.html", "  <script src=\"prefs.js\"></script>\n", "  <script src=\"prefs.js\"></script>\n  <script src=\"widgets.js\"></script>\n"),
    (
        "prefs/preload.js",
        "  onGeneral: on('general'),\n",
        "  onGeneral: on('general'),\n  widgets: () => ipcRenderer.invoke('widgets-get'),\n  doWidgets: (action) => ipcRenderer.invoke('widgets-do', action),\n  onWidgets: on('widgets'),\n",
    ),
    // The island's timer (1.8): any length (− and + beside Start) and a 30-second alarm at the
    // end, until the island is touched (pages/views/timer-plus.js); each end calls it
    ("index.html", "  <script src=\"views/ready.js\"></script>\n", "  <script src=\"views/timer-plus.js\"></script>\n  <script src=\"views/ready.js\"></script>\n"),
    (
        "renderer.js",
        "    showToast('done', 'Timer Done', '', 0, 4000);\n    island.classList.add('alert');\n    setTimeout(() => island.classList.remove('alert'), 1000);\n    beep();\n",
        "    showToast('done', 'Timer Done', '', 0, window.timerAlarmMs || 4000);\n    if (window.timerAlarm) window.timerAlarm(beep); else beep();\n",
    ),
    (
        "renderer.js",
        "      showToast('done', 'Break over', 'Focus', 0, 9000);\n      state.toastAction = () => startPhase('focus');\n      beep();\n",
        "      showToast('done', 'Break over', 'Focus', 0, window.timerAlarmMs || 9000);\n      state.toastAction = () => startPhase('focus');\n      if (window.timerAlarm) window.timerAlarm(beep); else beep();\n",
    ),
    (
        "renderer.js",
        "      playTones([[0, 784], [0.2, 988]], { peak: 0.2, decay: 0.6 });\n",
        "      const done = () => playTones([[0, 784], [0.2, 988]], { peak: 0.2, decay: 0.6 });\n      if (window.timerAlarm) window.timerAlarm(done); else done();\n",
    ),
    // Updates that can't be missed (1.8.6): Settings' bar at the top of every page with "Update
    // now" (pages/prefs/update-bar.js), and the island's way to hear it (pages/views/update.js)
    ("prefs/index.html", "  <script src=\"widgets.js\"></script>\n", "  <script src=\"widgets.js\"></script>\n  <script src=\"update-bar.js\"></script>\n  <script src=\"update-check.js\"></script>\n"),
    // Settings › General › Check for updates (1.8.6), under Auto-update (pages/prefs/update-check.js)
    (
        "prefs/index.html",
        "            <label class=\"row\" id=\"update-row\"><b>Auto-update</b><input type=\"checkbox\" class=\"sw\" data-feature=\"autoUpdate\"></label>\n",
        "            <label class=\"row\" id=\"update-row\"><b>Auto-update</b><input type=\"checkbox\" class=\"sw\" data-feature=\"autoUpdate\"></label>\n            <div class=\"row\" id=\"update-check-row\"><div class=\"txt\"><b>Check for updates</b><small id=\"upd-status\"><span class=\"upd-msg\">Version</span> <span class=\"upd-ver\" data-no-i18n></span></small></div><button class=\"btn\" id=\"upd-check\">Check now</button></div>\n",
    ),
    (
        "prefs/preload.js",
        "  onWidgets: on('widgets'),\n",
        "  onWidgets: on('widgets'),\n  updateState: () => ipcRenderer.invoke('update-state'),\n  updateNow: () => ipcRenderer.send('update-now'),\n  onUpdate: on('update'),\n  checkUpdates: () => ipcRenderer.send('update-check'),\n  onUpdateCheck: on('update-check'),\n  glassState: () => ipcRenderer.invoke('glass-state'),\n  openUrl: (u) => ipcRenderer.send('open-url', u),\n  musicList: () => ipcRenderer.invoke('music-list', []),\n  musicPick: (what) => ipcRenderer.invoke('music-pick', [what || 'list']),\n",
    ),
    ("preload.js", "  onUpdate: on('update'),\n", "  onUpdate: on('update'),\n  onUpdateNow: on('update-now'),\n  onGame: on('game'),\n  musicList: () => invoke('music-list', []),\n  musicPick: (what) => invoke('music-pick', [what || 'list']),\n  onMusicList: on('music-list'),\n"),
    // Copy the reminder (1.8.6): a button beside the card's close one (pages/views/reminders-copy.js)
    (
        "index.html",
        "          <button class=\"rm-x\" id=\"rm-close\" aria-label=\"Close\" title=\"Close\"><svg class=\"s\" viewBox=\"0 0 24 24\"><path d=\"M18 6 6 18M6 6l12 12\"/></svg></button>\n",
        "          <span class=\"rm-tools\">\n            <button class=\"rm-x rm-copy\" id=\"rm-copy\" aria-label=\"Copy\" title=\"Copy\"><svg class=\"s\" viewBox=\"0 0 24 24\"><rect x=\"8\" y=\"8\" width=\"12\" height=\"12\" rx=\"2.5\"/><path d=\"M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2\"/></svg></button>\n            <button class=\"rm-x\" id=\"rm-close\" aria-label=\"Close\" title=\"Close\"><svg class=\"s\" viewBox=\"0 0 24 24\"><path d=\"M18 6 6 18M6 6l12 12\"/></svg></button>\n          </span>\n",
    ),
    ("index.html", "  <script src=\"views/timer-plus.js\"></script>\n", "  <script src=\"views/timer-plus.js\"></script>\n  <script src=\"views/reminders-copy.js\"></script>\n"),
    ("preload.js", "  onUpdateNow: on('update-now'),\n", "  onUpdateNow: on('update-now'),\n  copyText: (t) => ipcRenderer.send('copy-text', t),\n"),
    // Settings in Arabic (1.8.3): the layer that puts the Arabic over the page
    // (pages/prefs/prefs-i18n.js), after prefs.js has filled it. 3.3.31 moved the switch itself out
    // of General and into the bar at the top of the window, so the row that used to go in here is
    // written in prefs/index.html instead.
    ("prefs/index.html", "  <script src=\"prefs.js\"></script>\n", "  <script src=\"prefs.js\"></script>\n  <script src=\"prefs-i18n.js\"></script>\n"),
    // Water, spaced as set (1.8.1): a reminder closed or left to time out came back 15 minutes
    // later, so an ignored one showed four times an hour. Now the next one always waits the full
    // interval from Settings, and none come once the day's goal is reached.
    (
        "views/water.js",
        "      onClose: () => { activeMs = Math.max(0, everyMs() - SNOOZE_MS); },\n",
        "      onClose: () => { activeMs = 0; },\n",
    ),
    (
        "views/water.js",
        "    if (activeMs < everyMs()) return;\n",
        "    if (activeMs < everyMs()) return;\n    if (load() >= goal()) { activeMs = 0; return; } // the day's goal is reached: no more today\n",
    ),
    // A scene's card with no scene (1.8.1): the card shows one frame after the scene starts, and
    // when the page wasn't drawing (the island hidden or paused) the scene could end first; the
    // late frame then showed the card for good, its bar full, over whatever came next (a dua).
    // Now the frame shows it only for its own scene, and the timer takes away any card left over.
    (
        "views/scene.js",
        "    requestAnimationFrame(() => card.classList.add('on'));\n",
        "    requestAnimationFrame(() => { if (current === s) card.classList.add('on'); });\n",
    ),
    (
        "views/scene.js",
        "    lastTick = now;\n    if (!current) return;\n",
        "    lastTick = now;\n    if (!current) {\n      if (card.classList.contains('on')) card.classList.remove('on');\n      return;\n    }\n",
    ),
    ("views/scene.js", "    if (state.hover) state.sceneUntil += dt;\n", "    if (state.hover && window.mouseMovedSince(shownAt)) state.sceneUntil += dt;\n"),
    ("views/reminders.js", "    state.reminderUntil = Date.now() + total;\n", "    state.reminderUntil = Date.now() + total;\n    shownAt = Date.now();\n"),
    ("views/reminders.js", "  let lastTick = Date.now();\n", "  let lastTick = Date.now();\n  let shownAt = 0;\n"),
    (
        "views/reminders.js",
        "      const reading = state.hover && lastMode === 'reminder';\n",
        "      const reading = state.hover && lastMode === 'reminder' && (window.mouseMovedSince?.(shownAt) ?? true);\n",
    ),
    // Time format (1.8): 12 or 24 hours, in General under the orientation. pages/time-format.js
    // makes every time the island and Settings write follow it; the widgets read it too.
    ("index.html", "  <script src=\"renderer.js\"></script>\n", "  <script src=\"time-format.js\"></script>\n  <script src=\"renderer.js\"></script>\n"),
    (
        "prefs/index.html",
        "            <div class=\"row\"><div class=\"txt\"><b>In the browser</b>",
        "            <div class=\"row\"><b>Time format</b>\n              <div class=\"seg\" role=\"radiogroup\" aria-label=\"Time format\">\n                <button role=\"radio\" data-clock=\"12\">12-hour</button>\n                <button role=\"radio\" data-clock=\"24\">24-hour</button>\n              </div>\n            </div>\n            <div class=\"row\"><div class=\"txt\"><b>In the browser</b>",
    ),
    ("prefs/index.html", "  <script src=\"prefs.js\"></script>\n  <script src=\"prefs-i18n.js\"></script>\n", "  <script src=\"../time-format.js\"></script>\n  <script src=\"prefs.js\"></script>\n  <script src=\"prefs-i18n.js\"></script>\n"),
    // Nova's eyes: after the cursor has stayed right by the island 2 s (1.7: 3 s). 1.8.6 waited
    // 10 s, but its reach was a wide band over the browser's tabs, so they still came up with
    // nobody near; 1.8.7 measures from the island's edge (core.rs NEAR_EDGE_PX). The light
    // island's own rule said the same.
    ("views/nova.js", "  const DWELL_MS = 3000;\n", "  const DWELL_MS = 2000;\n"),
    // ...and when each of the page's own timers is next due, so the sleeping page wakes for it
    ("views/reminders.js", "  setInterval(tick, 250);\n", "  setInterval(tick, 250);\n  window.reminderNextAt = () => (feat('reminders') ? nextAt : 0);\n"),
    ("views/water.js", "  const everyMs = () => (state.features.waterEvery || 60) * 60e3;\n", "  const everyMs = () => (state.features.waterEvery || 60) * 60e3;\n  window.waterDueIn = () => (feat('water') ? everyMs() - activeMs : Infinity);\n"),
    ("views/companion.js", "  setInterval(flush, 1000);\n", "  setInterval(flush, 1000);\n  window.careDueAt = () => (feat('wellbeing') ? activeSince + WORK_MS : Infinity);\n"),
    (
        "views/calendar.js",
        "  bridge.onCalendar(update);\n",
        "  window.meetingNextNotice = () => {\n    if (!feat('meetings')) return Infinity;\n    const now = Date.now();\n    let at = Infinity;\n    for (const ev of events) for (const t of [...NOTICE_MIN.map((m) => ev.start - m * 60000), ev.start, ev.start - 3 * 3600e3, ev.end]) if (t > now - 1000) at = Math.min(at, t);\n    return at;\n  };\n  window.meetingSlide = () => {\n    const now = Date.now();\n    const next = feat('meetings') ? events.find((e) => e.end > now) : null;\n    return next ? { title: next.title, start: next.start, end: next.end } : null;\n  };\n  bridge.onCalendar(update);\n",
    ),
    // (1.8.7) The prayer tab picks "today" by the place's date, not the PC's: with the city in
    // another time zone (Tokyo, the PC in Cairo at 22:00) the times for the 13th and 14th came,
    // the tab looked for the 12th and stayed on "loading". "Today / tomorrow" and the next row
    // go by the place's date too.
    (
        "views/prayer.js",
        "  const ymd = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;\n",
        r#"  const ymd = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  // the date where the place is (the PC may be in another time zone)
  const placeYmd = (d, tz) => {
    if (!tz) return ymd(d);
    try {
      const p = Object.fromEntries(new Intl.DateTimeFormat('en-US', { timeZone: tz, year: 'numeric', month: 'numeric', day: 'numeric' }).formatToParts(d).map((x) => [x.type, Number(x.value)]));
      return `${p.year}-${pad(p.month)}-${pad(p.day)}`;
    } catch {
      return ymd(d);
    }
  };
"#,
    ),
    ("views/prayer.js", "    const today = ymd(new Date());\n", "    const today = placeYmd(new Date(), data.today?.tz || data.tomorrow?.tz || '');\n"),
    ("views/prayer.js", "next.time.toDateString() === t.toDateString()", "placeYmd(next.time, zone) === placeYmd(t, zone)"),
    ("views/prayer.js", "next.time.toDateString() === now.toDateString()", "placeYmd(next.time, zone) === placeYmd(now, zone)"),
    // (1.8.7) Madar: graphite and mint, a solid theme (its island details are in style-2.css)
    (
        "themes.css",
        "  --th-prev: #0b0f0c;\n}\n",
        "  --th-prev: #0b0f0c;\n}\n[data-theme=\"madar\"] {\n  --th-bg: linear-gradient(180deg, #1d2026, #16181d);\n  --th-deco: radial-gradient(70% 120% at 85% -40%, rgba(147, 228, 200, .07), transparent 70%);\n  --th-line: rgba(255, 255, 255, .13); --th-line-w: 1px;\n  --th-text: #f2f4f6; --th-soft: rgba(214, 220, 226, .66); --th-hi: #93e4c8;\n  --th-prev: #15171b;\n}\n",
    ),
    ("prefs/prefs.js", "  ['retro', 'Retro', 'Pixel green'],\n", "  ['retro', 'Retro', 'Pixel green'],\n  ['madar', 'Madar', 'Graphite and mint'],\n"),
    // (3.3.8) the five themes the user picked from the renders
    (
        "prefs/prefs.js",
        "  ['madar', 'Madar', 'Graphite and mint'],\n",
        "  ['madar', 'Madar', 'Graphite and mint'],\n  ['nile', 'Nile', 'Deep teal and gold'],\n  ['papyrus', 'Papyrus', 'Warm paper and sepia'],\n  ['qamar', 'Qamar', 'Moonlit indigo glass'],\n  ['turquoise', 'Turquoise', 'Dark teal and bright aqua'],\n  ['onyx', 'Onyx', 'Black and copper'],\n",
    ),
    // (3.3.24) six more themes, after Onyx in the gallery
    (
        "prefs/prefs.js",
        "  ['turquoise', 'Turquoise', 'Dark teal and bright aqua'],\n  ['onyx', 'Onyx', 'Black and copper'],\n",
        "  ['turquoise', 'Turquoise', 'Dark teal and bright aqua'],\n  ['onyx', 'Onyx', 'Black and copper'],\n  ['sand', 'Sand', 'Desert dusk, terracotta'],\n  ['hibiscus', 'Hibiscus', 'Deep red, rose accent'],\n  ['royal', 'Royal', 'Purple and gold'],\n  ['matcha', 'Matcha', 'Pale sage, deep green'],\n  ['neon', 'Neon', 'Black and lime, sharp corners'],\n  ['steel', 'Steel', 'Blue grey, silver line'],\n",
    ),
    // (1.8.7) Settings › In the browser: a third choice, a thin line over the tabs
    ("prefs/index.html", "                <button role=\"radio\" data-browser=\"stay\">Stay in place</button>\n", "                <button role=\"radio\" data-browser=\"stay\">Stay in place</button>\n                <button role=\"radio\" data-browser=\"line\">Thin line</button>\n"),
    ("prefs/prefs.js", "String((b.dataset.browser === 'addr') === !!f.addrIsland)", "String(b.dataset.browser === (f.addrIsland ? 'addr' : f.browserLine ? 'line' : 'stay'))"),
    ("prefs/prefs.js", "  $('#browser-hint').textContent = f.addrIsland\n    ? 'Moves into the address bar, from its default place at the top'\n    : 'Stays where it is; clicks go to the tabs below';\n", "  $('#browser-hint').textContent = f.addrIsland\n    ? 'Moves into the address bar, from its default place at the top'\n    : f.browserLine\n      ? 'A thin line over the tabs; point at it to open the island'\n      : 'Stays where it is; clicks go to the tabs below';\n"),
    ("prefs/prefs.js", "  api.setFeatures({ addrIsland: b.dataset.browser === 'addr' });\n", "  api.setFeatures({ addrIsland: b.dataset.browser === 'addr', browserLine: b.dataset.browser === 'line' });\n"),
    // ...and the line a little longer and thicker than the address bar's was, so it is seen
    ("renderer.js", "[w, h] = anchor.addr === 'line' ? [90, 3] : [anchor.sw, anchor.sh];", "[w, h] = anchor.addr === 'line' ? [120, 4] : [anchor.sw, anchor.sh];"),
    // (1.8.7) Settings › General: the strip on the taskbar (nova-app/src/taskbar.rs), a real switch
    // from 3.3.10 on, and where it sits from 3.3.12 on
    ("prefs/index.html", "            <label class=\"row\"><b>Hide in full screen</b>", "            <label class=\"row\"><b>Show on the taskbar</b><input type=\"checkbox\" class=\"sw\" data-feature=\"taskbarStrip\"></label>\n            <div class=\"row\" data-needs=\"taskbarStrip\"><b>Taskbar strip</b>\n              <div class=\"seg\" role=\"radiogroup\" aria-label=\"Taskbar strip\">\n                <button role=\"radio\" data-strip=\"clock\">Beside the clock</button>\n                <button role=\"radio\" data-strip=\"start\">Beside Start</button>\n              </div>\n            </div>\n            <label class=\"row\"><b>Hide in full screen</b>"),
    // (3.3.12) the strip's place: painted with the other features, and written when a side is picked
    // (this line is patched above, so the anchor is the patched text)
    ("prefs/prefs.js", "  $$('[data-browser]').forEach((b) => b.setAttribute('aria-checked', String(b.dataset.browser === (f.addrIsland ? 'addr' : f.browserLine ? 'line' : 'stay'))));", "  $$('[data-browser]').forEach((b) => b.setAttribute('aria-checked', String(b.dataset.browser === (f.addrIsland ? 'addr' : f.browserLine ? 'line' : 'stay'))));\n  $$('[data-strip]').forEach((b) => b.setAttribute('aria-checked', String((b.dataset.strip === 'start') === (f.taskbarPlace === 'start'))));"),
    ("prefs/prefs.js", "$$('[data-browser]').forEach((b) => b.addEventListener('click', () => {", "$$('[data-strip]').forEach((b) => b.addEventListener('click', () => {\n  api.setFeatures({ taskbarPlace: b.dataset.strip });\n  saved();\n}));\n$$('[data-browser]').forEach((b) => b.addEventListener('click', () => {"),
    // (1.8.7) the taskbar strip on: a verse / dhikr / du'a card shows over the strip instead of
    // the island (companion cards, with their own HTML, stay the island's)
    ("preload.js", "  copyText: (t) => ipcRenderer.send('copy-text', t),\n", "  copyText: (t) => ipcRenderer.send('copy-text', t),\n  stripCard: (c) => ipcRenderer.send('strip-card', c),\n"),
    ("views/reminders.js", "  function show(item) {\n    layer.className", "  function show(item) {\n    if (item.html == null && feat('taskbarStrip') && bridge.stripCard) {\n      bridge.stripCard({ name: item.badge || KIND_NAME[item.kind] || '', text: item.text, ref: item.ref || '', quran: isQuran(item), ms: item.ms || showMs() });\n      schedule();\n      return;\n    }\n    layer.className"),
    // (1.8.7) simpler Settings: the companion page goes (its features stay on, see nova-core
    // features.rs FIXED_ON); the water reminder moves to Alerts & Privacy, before Privacy
    ("prefs/index.html", r##"      <a href="#companion" data-page="companion"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="M8 14s1.5 2 4 2 4-2 4-2M9 9h.01M15 9h.01"/></svg>Companion</a>
"##, ""),
    ("prefs/index.html", r##"      <!-- COMPANION -->
      <section id="companion" class="page">
        <h1>Companion</h1>
        <div class="group">
          <h2>Your companion</h2>
          <div class="card">
            <label class="row"><b>Eyes</b><input type="checkbox" class="sw" data-feature="novaEyes"></label>
            <label class="row"><b>At the adhan</b><input type="checkbox" class="sw" data-feature="novaPrayer"></label>
            <label class="row"><b>Focus sessions</b><input type="checkbox" class="sw" data-feature="novaFocus"></label>
            <label class="row"><b>Celebrations</b><input type="checkbox" class="sw" data-feature="celebrate"></label>
          </div>
        </div>
        <div class="group">
          <h2>Moments</h2>
          <div class="card">
            <label class="row"><b>Morning brief</b><input type="checkbox" class="sw" data-feature="morningBrief"></label>
            <label class="row"><b>Welcome back</b><input type="checkbox" class="sw" data-feature="welcomeBack"></label>
            <label class="row"><b>Break reminders</b><input type="checkbox" class="sw" data-feature="wellbeing"></label>
            <label class="row"><b>Network</b><input type="checkbox" class="sw" data-feature="netToasts"></label>
            <label class="row"><div class="txt"><b>Smart clipboard</b><small>Links, colors, math</small></div><input type="checkbox" class="sw" data-feature="smartClipboard"></label>
          </div>
        </div>
        <div class="group">
          <h2>Water</h2>
          <div class="card">
            <label class="row"><b>Water reminder</b><input type="checkbox" class="sw" data-feature="water"></label>
            <div class="row sub" data-needs="water"><b>Every</b>
              <div class="stepper" data-num="waterEvery" data-steps="15,30,45,60,90,120,180,240" data-unit="min"><button data-dir="-1" aria-label="Less">−</button><output></output><button data-dir="1" aria-label="More">+</button></div>
            </div>
            <div class="row sub" data-needs="water"><b>Daily goal</b>
              <div class="stepper" data-num="waterGoal" data-steps="4,5,6,7,8,9,10,11,12,14,16" data-unit="glass"><button data-dir="-1" aria-label="Less">−</button><output></output><button data-dir="1" aria-label="More">+</button></div>
            </div>
          </div>
        </div>
      </section>

"##, ""),
    ("prefs/index.html", r##"        <div class="group">
          <h2>Privacy</h2>"##, r##"        <div class="group">
          <h2>Water</h2>
          <div class="card">
            <label class="row"><b>Water reminder</b><input type="checkbox" class="sw" data-feature="water"></label>
            <div class="row sub" data-needs="water"><b>Every</b>
              <div class="stepper" data-num="waterEvery" data-steps="15,30,45,60,90,120,180,240" data-unit="min"><button data-dir="-1" aria-label="Less">−</button><output></output><button data-dir="1" aria-label="More">+</button></div>
            </div>
            <div class="row sub" data-needs="water"><b>Daily goal</b>
              <div class="stepper" data-num="waterGoal" data-steps="4,5,6,7,8,9,10,11,12,14,16" data-unit="glass"><button data-dir="-1" aria-label="Less">−</button><output></output><button data-dir="1" aria-label="More">+</button></div>
            </div>
          </div>
        </div>
        <div class="group">
          <h2>Privacy</h2>"##),
    // (1.8.7) In the browser: Address bar is off the list (its code stays for now); thin line or stay
    ("prefs/index.html", r##"                <button role="radio" data-browser="addr">Address bar</button>
"##, ""),
    // (1.8.7) internet use: live down / up and the ping (nova-services netspeed.rs, pages/views/netspeed.js)
    ("index.html", r##"<b id="net-val">…</b></div>
"##, r##"<b id="net-val">…</b></div>
                <div class="net-live"><span id="net-live"></span><span id="net-ping"></span></div>
"##),
    ("index.html", r##"        <div class="info-slide mt-slide" data-feat="meetings" hidden>
"##, r##"        <div class="info-slide net-slide" data-feat="slideNet">
          <div class="side"><svg class="s i-ico" viewBox="0 0 24 24"><path d="M12 4v15M6 13l6 6 6-6"/></svg><b id="i-rx" class="i-strong">0 KB/s</b></div>
          <div class="side"><svg class="s i-ico" viewBox="0 0 24 24"><path d="M12 20V5M6 11l6-6 6 6"/></svg><b id="i-tx" class="i-strong">0 KB/s</b><span id="i-ping" class="i-soft"></span></div>
        </div>
        <div class="info-slide mt-slide" data-feat="meetings" hidden>
"##),
    ("index.html", r##"  <script src="views/network.js"></script>
"##, r##"  <script src="views/network.js"></script>
  <script src="views/netspeed.js"></script>
"##),
    ("prefs/index.html", r##"            <label class="row"><b>Next prayer</b><input type="checkbox" class="sw" data-feature="slidePrayer"></label>
"##, r##"            <label class="row"><b>Next prayer</b><input type="checkbox" class="sw" data-feature="slidePrayer"></label>
            <label class="row"><b>Internet speed</b><input type="checkbox" class="sw" data-feature="slideNet"></label>
"##),
    ("prefs/index.html", r##"            <label class="row"><b>Caps Lock</b><input type="checkbox" class="sw" data-feature="capsToast"></label>
"##, r##"            <label class="row"><b>Caps Lock</b><input type="checkbox" class="sw" data-feature="capsToast"></label>
            <label class="row"><div class="txt"><b>Slow internet</b><small>When the ping stays over 200 ms for a minute</small></div><input type="checkbox" class="sw" data-feature="slowNetToast"></label>
"##),
    // (1.8.7) the adhan's sound (nova-app adhan.rs, pages/views/adhan.js, pages/prefs/adhan.js)
    ("prefs/index.html", r##"            <label class="row"><b>Hanafi Asr</b><input type="checkbox" class="sw" data-feature="asrHanafi"></label>
"##, r##"            <label class="row"><b>Hanafi Asr</b><input type="checkbox" class="sw" data-feature="asrHanafi"></label>
            <label class="row"><div class="txt"><b>Adhan sound</b><small>Plays with the prayer alert, which lasts as long as the adhan</small></div><input type="checkbox" class="sw" data-feature="adhanSound"></label>
            <div class="row sub adhan-row" data-adhan="main"><div class="txt"><b>Adhan</b><small class="adhan-name">Nova's adhan</small></div>
              <div class="adhan-btns"><button class="btn adhan-play">Play</button><button class="btn adhan-pick">Choose file</button><button class="btn adhan-reset" hidden>Default</button></div>
            </div>
            <div class="row sub adhan-row" data-adhan="fajr"><div class="txt"><b>Fajr adhan</b><small class="adhan-name">Nova's Fajr adhan</small></div>
              <div class="adhan-btns"><button class="btn adhan-play">Play</button><button class="btn adhan-pick">Choose file</button><button class="btn adhan-reset" hidden>Default</button></div>
            </div>
"##),
    ("prefs/index.html", r##"  <script src="widgets.js"></script>
"##, r##"  <script src="widgets.js"></script>
  <script src="adhan.js"></script>
"##),
    ("prefs/preload.js", r##"  onGeneral: on('general'),
  widgets:"##, r##"  onGeneral: on('general'),
  adhan: () => ipcRenderer.invoke('adhan-get'),
  adhanPick: (which) => ipcRenderer.invoke('adhan-pick', which),
  adhanReset: (which) => ipcRenderer.invoke('adhan-reset', which),
  widgets:"##),
    ("views/prayer.js", r##"          ms: 45000,
        });
"##, r##"          ms: 45000,
          ...(window.adhanScene?.() || {}),
        });
"##),
    ("views/prayer.js", r##"          showToast('prayer', `حان الآن موعد صلاة ${NAMES[k]}`, clock(t), 0, 9000);
          setTimeout(() => island.classList.remove('prayer-alert'), 9200);
"##, r##"          const tms = window.adhanToast?.() || 9000;
          showToast('prayer', `حان الآن موعد صلاة ${NAMES[k]}`, clock(t), 0, tms);
          setTimeout(() => island.classList.remove('prayer-alert'), tms + 200);
"##),
    ("preload.js", r##"  network: () => ipcRenderer.invoke('net-get'),
"##, r##"  network: () => ipcRenderer.invoke('net-get'),
  onAdhanFile: on('adhan-file'),
"##),
    ("index.html", r##"  <script src="views/netspeed.js"></script>
"##, r##"  <script src="views/netspeed.js"></script>
  <script src="views/adhan.js"></script>
"##),
    // (3.3.13) Settings › Prayer & Dhikr › the muezzin picker: a licensed recording beside each
    // adhan row (these rows come from the (1.8.7) patch above, so the anchor is the patched text)
    ("prefs/index.html", r##"<div class="row sub adhan-row" data-adhan="main"><div class="txt"><b>Adhan</b><small class="adhan-name">Nova's adhan</small></div>
              <div class="adhan-btns"><button class="btn adhan-play">Play</button><button class="btn adhan-pick">Choose file</button><button class="btn adhan-reset" hidden>Default</button></div>"##, r##"<div class="row sub adhan-row" data-adhan="main"><div class="txt"><b>Adhan</b><small class="adhan-name">Finish Island's own</small><small class="adhan-meta"></small></div>
              <div class="adhan-btns"><select class="adhan-mz" aria-label="Muezzin"></select><button class="btn adhan-play">Play</button><button class="btn adhan-pick">Choose file</button><button class="btn adhan-reset" hidden>Default</button></div>"##),
    ("prefs/index.html", r##"<div class="row sub adhan-row" data-adhan="fajr"><div class="txt"><b>Fajr adhan</b><small class="adhan-name">Nova's Fajr adhan</small></div>
              <div class="adhan-btns"><button class="btn adhan-play">Play</button><button class="btn adhan-pick">Choose file</button><button class="btn adhan-reset" hidden>Default</button></div>"##, r##"<div class="row sub adhan-row" data-adhan="fajr"><div class="txt"><b>Fajr adhan</b><small class="adhan-name">Finish Island's own</small><small class="adhan-meta"></small></div>
              <div class="adhan-btns"><select class="adhan-mz" aria-label="Fajr adhan"></select><button class="btn adhan-play">Play</button><button class="btn adhan-pick">Choose file</button><button class="btn adhan-reset" hidden>Default</button></div>"##),
    // (3.3.13) Credits: where each adhan recording came from and under which licence
    ("prefs/index.html", r##"        <div class="group">
          <h2>Support the original project</h2>"##, r##"        <div class="group">
          <h2>Adhan recordings</h2>
          <p class="hint">The adhan voices in Prayer &amp; Dhikr are licensed recordings from Wikimedia Commons, each under the licence named beside it. They are not bundled: the one you pick is fetched once and kept on your device.</p>
          <div class="card">
            <div class="row"><div class="txt"><b>أذان الحرم المكي</b><small>مكة المكرمة، السعودية · Seyfula Islam · CC BY 3.0</small></div><button class="btn" data-mzsrc="mecca-haram-2013">Source</button></div>
            <div class="row"><div class="txt"><b>أذان المغرب في المسجد الحرام</b><small>مكة المكرمة، السعودية · 3omar Faruq · CC BY 3.0</small></div><button class="btn" data-mzsrc="mecca-haram-maghrib-2012">Source</button></div>
            <div class="row"><div class="txt"><b>أذان فجر العيد في مسجد مالمو</b><small>مالمو، السويد · Islamic Center Malmö · CC BY 3.0</small></div><button class="btn" data-mzsrc="malmo-fajr">Source</button></div>
            <div class="row"><div class="txt"><b>أذان مسجد ماتي قوقانولي</b><small>شالقار، كازاخستان · Esetok · CC BY-SA 4.0</small></div><button class="btn" data-mzsrc="shalqar">Source</button></div>
            <div class="row"><div class="txt"><b>أذان مسجد الحسن الثاني</b><small>الدار البيضاء، المغرب · Fraguando · CC BY-SA 4.0</small></div><button class="btn" data-mzsrc="casablanca">Source</button></div>
            <div class="row"><div class="txt"><b>أذان كامل</b><small>تسجيل مستقل · Andrewler · CC BY-SA 4.0</small></div><button class="btn" data-mzsrc="azan-andrewler">Source</button></div>
            <div class="row"><div class="txt"><b>أذان مختصر</b><small>تسجيل مستقل · Atcovi · CC0 1.0</small></div><button class="btn" data-mzsrc="aaqib-azeez">Source</button></div>
          </div>
        </div>
        <div class="group">
          <h2>Support the original project</h2>"##),
    // (3.3.13) the muezzin picker's channels (adhan.rs)
    ("prefs/preload.js", r##"  adhanReset: (which) => ipcRenderer.invoke('adhan-reset', which),
"##, r##"  adhanReset: (which) => ipcRenderer.invoke('adhan-reset', which),
  adhanMuezzinFetch: (id) => ipcRenderer.invoke('adhan-muezzin-fetch', id),
  adhanMuezzinUse: (which, id) => ipcRenderer.invoke('adhan-muezzin-use', which, id),
  adhanSource: (id) => ipcRenderer.invoke('adhan-muezzin-source', id),
"##),
    // (3.3.14) the shortcut reads left to right in Arabic too: in an RTL line the three runs
    // came out as "I + Alt + Ctrl"
    ("prefs/index.html", r##"<p class="side-foot"><kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>I</kbd> opens the island<br><span id="version"></span></p>"##, r##"<p class="side-foot"><span class="kbd-run" dir="ltr"><kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>I</kbd></span> opens the island<br><span id="version"></span></p>"##),
    // (3.3.14) a stepper whose value is missing shows the first step, not "NaN"
    ("prefs/prefs.js", r##"  $$('.stepper[data-num]').forEach((st) => {
    const v = features[st.dataset.num];"##, r##"  $$('.stepper[data-num]').forEach((st) => {
    // (3.3.14) a value the page has not been given yet must never print as NaN
    const v = Number(features[st.dataset.num]) || 0;"##),
    ("prefs/prefs.js", r##"  const steps = stepsOf(st);
  const v = features[st.dataset.num];"##, r##"  const steps = stepsOf(st);
  const v = Number(features[st.dataset.num]) || 0;"##),
    // (3.3.15) no news cards: the items came from the upstream app's repository
    ("prefs/index.html", r##"            <label class="row"><div class="txt"><b>News</b><small>Plugins, updates and news from the island's team. Nothing is sent from your PC.</small></div><input type="checkbox" class="sw" data-feature="news"></label>
"##, r##""##),
    // (3.3.15) no plugins page: its catalog was the upstream app's
    ("prefs/index.html", r##"      <a href="#plugins" data-page="plugins"><svg viewBox="0 0 24 24"><path d="M19.4 13.6a2.4 2.4 0 1 0 0-3.2H18V7a1 1 0 0 0-1-1h-3.4V4.6a2.4 2.4 0 1 0-3.2 0V6H7a1 1 0 0 0-1 1v3.4H4.6a2.4 2.4 0 1 0 0 3.2H6V17a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1v-3.4Z"/></svg>Plugins</a>
"##, r##""##),
    ("prefs/index.html", r##"            <div class="row"><div class="txt"><b>Credits</b><small>This build is based on Nova Island. The original author's support links are on the Credits page.</small></div></div>
"##, r##"            <div class="row"><div class="txt"><b>Licences</b><small>The copyright notices and licence texts ship in LICENSES</small></div></div>
"##),
    // (3.3.15) Credits: one line about the original, and the sources of this build's own assets
    ("prefs/index.html", r##"        <p class="lead">Finish Island is a modified build of Nova Island, an open source Windows app by NOVA-TECH-KIT, used and redistributed under the GNU General Public License v3. The original copyright notices stay in the source.</p>
        <div class="group">
          <h2>Based on Nova Island</h2>
          <div class="card">
            <div class="row"><div class="txt"><b>Original project</b><small>github.com/NOVA-TECH-KIT/nova-island · GPL v3</small></div><button class="btn" data-support="upstream">Open</button></div>
            <div class="row"><div class="txt"><b>Source of this build</b><small>github.com/ahmedgared/finish-island</small></div><button class="btn" data-support="github">Open</button></div>
            <div class="row"><div class="txt"><b>The original author</b><small>facebook.com/nova4kit</small></div><button class="btn" data-support="facebook">Open</button></div>
          </div>
        </div>
"##, r##"        <p class="lead">This build is a modified version of Nova Island, used and redistributed under the GNU General Public License v3. The full copyright notices and licence texts are in LICENSES.</p>
        <div class="group">
          <h2>This build</h2>
          <div class="card">
            <div class="row"><div class="txt"><b>Source of this build</b><small>github.com/ahmedgared/finish-island</small></div><button class="btn" data-support="github">Open</button></div>
          </div>
        </div>
"##),
    ("prefs/index.html", r##"        <div class="group">
          <h2>Support the original project</h2>
          <p class="hint">These go to the author of Nova Island, not to this build.</p>
          <div class="card">
            <div class="row"><div class="txt"><b>Ko-fi</b><small>Cards and PayPal</small></div><button class="btn" data-support="kofi">Open</button></div>
            <div class="row"><div class="txt"><b>InstaPay</b><small>From Egypt</small></div><button class="btn" data-support="instapay">Open</button></div>
          </div>
        </div>
        <div class="group">
          <h2>Other apps by the original author</h2>
          <div class="card">
            <div class="row app">
              <img class="app-ico" src="apps/qr-nova.png" alt="">
              <div class="txt">
                <b>QR Nova</b>
                <small>Beautiful QR codes, in seconds. Links, PDFs, Wi-Fi, contacts and more.</small>
                <div class="app-foot">
                  <span class="app-tags"><i>Free</i><i>Open source</i><i>Windows</i></span>
                  <span class="btns">
                    <button class="btn" data-support="qrnova-src">GitHub</button>
                    <button class="btn accent" data-support="qrnova">Download</button>
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>
"##, r##"      </section>
    </main>"##),
    // (3.3.15) the download manager is not named after the upstream app any more
    ("prefs/index.html", r##"            <label class="row"><b>IDM Nova downloads</b><input type="checkbox" class="sw" data-feature="downloads"></label>
"##, r##"            <label class="row"><b>Download manager</b><input type="checkbox" class="sw" data-feature="downloads"></label>
"##),
    ("index.html", r##"              <div class="title" id="dl-empty-title">IDM Nova is not running</div>
"##, r##"              <div class="title" id="dl-empty-title">Download manager is not running</div>
"##),
    ("index.html", r##"<button id="dl-launch" class="pill small primary" hidden>Open IDM Nova</button>"##, r##"<button id="dl-launch" class="pill small primary" hidden>Open Download manager</button>"##),
    ("index.html", r##"<button id="dl-show" class="pill small">Open IDM Nova</button>"##, r##"<button id="dl-show" class="pill small">Open Download manager</button>"##),
    ("views/downloads.js", r##"      ? 'IDM Nova needs an update'"##, r##"      ? 'Download manager needs an update'"##),
    ("views/downloads.js", r##"      : p?.online ? 'No active downloads' : 'IDM Nova is not running';"##, r##"      : p?.online ? 'No active downloads' : 'Download manager is not running';"##),
    ("views/downloads.js", r##"      ? 'This IDM Nova build can\'t share live progress yet. Install the latest build.'"##, r##"      ? 'This download manager build can\'t share live progress yet. Install the latest build.'"##),
    ("views/downloads.js", r##"        ? 'Downloads from IDM Nova show up here live, with progress and speed.'"##, r##"        ? 'Downloads from the download manager show up here live, with progress and speed.'"##),
    ("prefs/index.html", r##"      <!-- MORE BY NOVA -->"##, r##"      <!-- CREDITS -->"##),
    ("index.html", r##"      <!-- IDM Nova: thin liquid progress line along the bottom edge -->"##, r##"      <!-- the download manager: thin liquid progress line along the bottom edge -->"##),
    ("index.html", r##"      <!-- Nova: eyes in the idle pill that follow the cursor, blink and show a mood -->"##, r##"      <!-- the companion: eyes in the idle pill that follow the cursor, blink and show a mood -->"##),
    ("index.html", r##"        <!-- DOWNLOADS (IDM Nova) -->"##, r##"        <!-- DOWNLOADS (the download manager) -->"##),
    ("views/downloads.js", r##"// IDM Nova downloads, plus browser downloads seen in the download folders (no size known, no"##, r##"// The download manager's downloads, plus browser downloads seen in the download folders (no size known, no"##),
    ("views/downloads.js", r##"  let primed = false; // the first list (and IDM Nova's first after it comes online) is history, not news"##, r##"  let primed = false; // the first list (and the manager's first after it comes online) is history, not news"##),
    ("views/downloads.js", r##"    // IDM Nova went away: its downloads are forgotten, the folder ones stay"##, r##"    // the manager went away: its downloads are forgotten, the folder ones stay"##),
    // (3.3.16) Tasks follows its plugin; Downloads can also be kept on from Settings
    ("renderer.js", r##"const hide = t === 'downloads' ? !state.dl.tab :"##, r##"const hide = t === 'downloads' ? !(state.dl.tab || feat('tabDownloads')) :"##),
    // (3.3.16) keep the Downloads tab in the strip, not only while something is downloading
    ("prefs/index.html", r##"            <label class="chip"><input type="checkbox" data-feature="tabSystem" data-tab><svg viewBox="0 0 24 24"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg><b>System</b></label>
"##, r##"            <label class="chip"><input type="checkbox" data-feature="tabSystem" data-tab><svg viewBox="0 0 24 24"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg><b>System</b></label>
            <label class="chip"><input type="checkbox" data-feature="tabDownloads" data-tab><svg viewBox="0 0 24 24"><path d="M12 3v12M7 10l5 5 5-5"/><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/></svg><b>Downloads</b></label>
"##),
];

/// The file's bytes with this file's PATCHES made (each must match exactly once).
fn patched(rel: &str, bytes: Vec<u8>) -> Vec<u8> {
    let mine: Vec<_> = PATCHES.iter().filter(|(f, _, _)| *f == rel).collect();
    if mine.is_empty() {
        return bytes;
    }
    let mut text = String::from_utf8(bytes).unwrap().replace("\r\n", "\n");
    for (_, from, to) in mine {
        let n = text.matches(from).count();
        assert!(n == 1, "patch for {rel}: expected one match of {from:?}, found {n} (the 1.7 file changed)");
        text = text.replace(from, to);
    }
    text.into_bytes()
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "ttf" => "font/ttf",
        "png" => "image/png",
        "mp3" => "audio/mpeg",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest_dir.join("../../..").canonicalize().unwrap();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut files: Vec<String> = Vec::new();
    for (dir, exts) in SERVED {
        let folder = root.join(dir);
        let mut names: Vec<String> = fs::read_dir(&folder).unwrap().filter_map(|e| e.ok()).filter(|e| e.path().is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        for name in names {
            let rel = if dir.is_empty() { name.clone() } else { format!("{dir}/{name}") };
            let ext = name.rsplit('.').next().unwrap_or("");
            if exts.contains(&ext) && !SKIP.contains(&rel.as_str()) {
                files.push(rel);
            }
        }
    }
    files.extend(EXTRA.iter().map(|s| s.to_string()));
    // the top-level html/css/js are the island page only; drop anything else that is not a page file
    files.retain(|f| f.contains('/') || matches!(f.as_str(), "index.html" | "style.css" | "themes.css" | "renderer.js") || EXTRA.contains(&f.as_str()));

    // 1.8's own page files: added, or in place of the repo's
    let overlay = root.join(OVERLAY);
    let mut own: Vec<String> = Vec::new();
    if overlay.exists() {
        walk(&overlay, &overlay, &mut own);
        own.sort();
        println!("cargo:rerun-if-changed={}", overlay.to_string_lossy());
    }
    for rel in &own {
        if !OVERLAY_PRELOADS.contains(&rel.as_str()) && !files.contains(rel) {
            files.push(rel.clone());
        }
    }

    // where a file's bytes come from: the overlay, a patched copy, or the repo
    let abs = |rel: &str| -> String {
        let src = if own.iter().any(|o| o == rel) { overlay.join(rel) } else { root.join(rel) };
        println!("cargo:rerun-if-changed={}", src.to_string_lossy());
        if PATCHES.iter().any(|(f, _, _)| *f == rel) {
            let copy = out_dir.join("patched").join(rel);
            fs::create_dir_all(copy.parent().unwrap()).unwrap();
            fs::write(&copy, patched(rel, fs::read(&src).unwrap())).unwrap();
            return copy.to_string_lossy().replace('\\', "/");
        }
        src.to_string_lossy().replace('\\', "/")
    };

    let mut code = String::from("pub static FILES: &[(&str, &[u8], &str)] = &[\n");
    let mut manifest = String::new();
    for rel in &files {
        let path = abs(rel);
        let bytes = fs::read(Path::new(&path)).unwrap();
        writeln!(manifest, "{:x}  {rel}", Sha256::digest(&bytes)).unwrap();
        writeln!(code, "    ({rel:?}, include_bytes!({path:?}), {:?}),", mime(rel)).unwrap();
    }
    code.push_str("];\n");
    for (name, rel) in [("PRELOAD_NOVA", "preload.js"), ("PRELOAD_PREFS", "prefs/preload.js"), ("PRELOAD_MINI", "mini/preload.js"), ("PRELOAD_DOCK", "dock/preload.js"), ("PRELOAD_RADIO", "radio/preload.js"), ("PRELOAD_TASKS", "tasks/preload.js")] {
        let path = abs(rel);
        let bytes = fs::read(Path::new(&path)).unwrap();
        writeln!(manifest, "{:x}  {rel}", Sha256::digest(&bytes)).unwrap();
        writeln!(code, "pub static {name}: &str = include_str!({path:?});").unwrap();
    }
    writeln!(code, "pub static MANIFEST: &str = {manifest:?};").unwrap();
    fs::write(out_dir.join("assets.rs"), code).unwrap();
}
