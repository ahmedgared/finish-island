// 3.1: two small things the island can do now.
//   1. the compact pill carries the next prayer beside what is playing (the prayer view publishes
//      it as window.nextPrayer every second; this only reads it)
//   2. a row of quick actions under the tabs: mute, focus, prayer times, settings. Each one presses
//      the island's own control, so there is no second code path to keep in step.
(() => {
  const pill = $('#island');
  const chip = $('#c-prayer');

  // ---- what is playing, and the next prayer beside it ----
  function paintChip() {
    const n = window.nextPrayer;
    // (3.6.8) during the adhan the chip shows in the idle pill too: that is the whole point of the
    // adhan state, the prayer and its amber line in the capsule he likes
    const show = !!n && !!chip && feat('slidePrayer') && (lastMode === 'compact' || !!window.adhan);
    if (chip) {
      chip.hidden = !show;
      if (show) chip.textContent = `${n.name} · ${n.time}`;
    }
    pill.classList.toggle('c-prayer-on', show);
  }
  window.addEventListener('island:mode', paintChip);
  setInterval(paintChip, 1000);

  // ---- quick actions ----
  const row = $('#quick-row');
  if (!row) return;
  const muteBtn = row.querySelector('[data-qa="mute"]');

  function paintMute() {
    if (muteBtn) muteBtn.classList.toggle('on', !!state.muted || state.vol === 0);
  }

  row.addEventListener('click', (e) => {
    const b = e.target.closest('[data-qa]');
    if (!b) return;
    switch (b.dataset.qa) {
      case 'mute':
        $('#vol-btn')?.click(); // the island's own mute: it sends the media command itself
        paintMute();
        break;
      case 'focus':
        // the timer's Focus button starts a focus phase and is a no-op while one is running
        $('#tm-focus')?.click();
        selectTab('timer');
        break;
      case 'prayer':
        selectTab('prayer');
        break;
      case 'settings':
        window.nova?.openSettings?.();
        break;
    }
  });

  // the media card reports the real volume and mute state; follow it
  window.nova?.onMedia?.((m) => {
    if (typeof m?.muted === 'boolean' || typeof m?.vol === 'number') paintMute();
  });
  paintMute();
})();
