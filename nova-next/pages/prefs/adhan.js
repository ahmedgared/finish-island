// (1.8.7) Settings › Prayer & Dhikr › the adhan's files (the Fajr one and the one for the other
// prayers): play it, choose another, back to Finish Island's own.
// (3.3.13) and the muezzin list beside each row: licensed recordings from Wikimedia Commons
// (adhan.rs, assets/muezzins.json). Picking one fetches it once, checks it, and keeps it on the
// device; nothing is downloaded until a recording is picked or the adhan sound is turned on.
(() => {
  const api = window.prefs;
  if (!api.adhan) return;
  const audio = new Audio();
  // turned on with nothing chosen yet: the first recording in the list, fetched then
  const FIRST = 'mecca-haram-2013';
  let playing = null; // the row whose adhan plays
  let info = null;
  const busy = new Set(); // the rows being fetched

  function stop() {
    audio.pause();
    if (playing) playing.querySelector('.adhan-play').textContent = 'Play';
    playing = null;
  }
  audio.addEventListener('ended', stop);
  audio.addEventListener('error', stop);

  const rows = () => document.querySelectorAll('.adhan-row');
  const rec = (id) => ((info && info.muezzins) || []).find((r) => r.id === id) || null;
  const label = (r) => `${r.nameAr} — ${r.placeAr}${r.flagAr ? ` (${r.flagAr})` : ''}`;
  const mainHas = () => !!(info.main.custom || info.main.muezzin || info.main.hasDefault);

  // what a row says when it is not one of the recordings
  function ownName(which) {
    const i = info[which];
    if (i.custom) return 'Your own file';
    if (i.hasDefault) return "Finish Island's own";
    if (which === 'fajr' && mainHas()) return 'Same as the adhan';
    return 'No file yet';
  }

  // the picker only carries the recordings: its empty option is "not one of them"
  const NO_MUEZZIN = 'No muezzin';

  function show(next) {
    if (!next) return;
    info = next;
    for (const row of rows()) {
      const which = row.dataset.adhan;
      const i = info[which];
      if (!i) continue;
      const r = i.muezzin ? rec(i.muezzin) : null;
      row.querySelector('.adhan-name').textContent = r ? label(r) : ownName(which);
      row.querySelector('.adhan-meta').textContent = r ? [r.author, r.license, r.note].filter(Boolean).join(' · ') : '';
      const sel = row.querySelector('.adhan-mz');
      if (sel) {
        const cur = i.muezzin || '';
        const list = [`<option value="">${NO_MUEZZIN}</option>`];
        for (const m of info.muezzins || []) list.push(`<option value="${m.id}">${label(m)}</option>`);
        sel.innerHTML = list.join('');
        sel.value = cur;
        sel.disabled = busy.has(which);
      }
      row.querySelector('.adhan-reset').hidden = !i.custom;
      row.querySelector('.adhan-play').disabled = !(i.custom || i.hasDefault || i.muezzin || (which === 'fajr' && mainHas()));
    }
  }
  const refresh = async () => show(await api.adhan());

  // picks a recording: fetch it once, then make it this adhan's file
  async function pick(which, id) {
    const row = document.querySelector(`.adhan-row[data-adhan="${which}"]`);
    if (!row || busy.has(which)) return;
    stop();
    if (!id) {
      const r = await api.adhanMuezzinUse(which, '');
      if (r && r.info) show(r.info);
      return;
    }
    const r0 = rec(id);
    busy.add(which);
    row.querySelector('.adhan-name').textContent = 'Fetching…';
    row.querySelector('.adhan-meta').textContent = r0 ? [r0.author, r0.license].filter(Boolean).join(' · ') : '';
    const sel = row.querySelector('.adhan-mz');
    if (sel) sel.disabled = true;
    const f = await api.adhanMuezzinFetch(id);
    busy.delete(which);
    if (!f || f.error) {
      row.querySelector('.adhan-name').textContent = f && f.error === 'checksum'
        ? "The download didn't match. Try again"
        : "Couldn't fetch it. Check your internet connection and try again";
      row.querySelector('.adhan-meta').textContent = '';
      await refresh();
      return;
    }
    const r = await api.adhanMuezzinUse(which, id);
    if (r && r.info) show(r.info);
    else await refresh();
  }

  for (const row of rows()) {
    const which = row.dataset.adhan;
    const play = row.querySelector('.adhan-play');
    play.addEventListener('click', () => {
      const was = playing;
      stop();
      if (was === row) return;
      audio.src = `/adhan${which === 'fajr' ? '-fajr' : ''}-audio?v=${Date.now()}`;
      audio.play().then(() => { playing = row; play.textContent = 'Stop'; }).catch(stop);
    });
    const sel = row.querySelector('.adhan-mz');
    if (sel) sel.addEventListener('change', () => pick(which, sel.value));
    row.querySelector('.adhan-pick').addEventListener('click', async () => {
      stop();
      const r = await api.adhanPick(which);
      if (r && r.error) {
        row.querySelector('.adhan-name').textContent = r.error === 'size' ? 'The file is too large (30 MB at most)'
          : r.error === 'type' ? 'Choose an audio file (mp3, m4a, ogg, wav)' : "Couldn't use the file";
      } else refresh();
    });
    row.querySelector('.adhan-reset').addEventListener('click', async () => {
      stop();
      await api.adhanReset(which);
      refresh();
    });
  }

  // the adhan sound turned on with nothing chosen yet: get the first recording so it plays
  const sound = document.querySelector('[data-feature="adhanSound"]');
  if (sound) {
    sound.addEventListener('change', () => {
      if (!sound.checked || !info || busy.has('main')) return;
      if (info.main.custom || info.main.muezzin) return;
      pick('main', FIRST);
    });
  }

  // Credits › where each recording came from
  for (const b of document.querySelectorAll('[data-mzsrc]')) {
    b.addEventListener('click', () => api.adhanSource(b.dataset.mzsrc));
  }

  refresh();
})();
