// Bluetooth (3.3.18, reworked 3.3.20): what is connected first, then what is only paired, and a
// switch that turns the Bluetooth radio itself on and off. Nothing here connects, disconnects or
// pairs a device: that stays with Windows, whose own page the button opens.
(() => {
  const listEl = $('#bt-list');
  if (!listEl) return;
  const countEl = $('#bt-count');
  const tab = document.querySelector('[data-tab="bt"]');
  const sw = $('#bt-sw');
  let radioOn = null; // null until Windows has told us; drives the switch and the empty state

  let reading = false;
  let shown = null;
  let timer = null;

  const ICON = '<svg class="s" viewBox="0 0 24 24"><path d="m7 7 10 10-5 4V3l5 4L7 17"/></svg>';

  const row = (d, connected) => {
    const el = document.createElement('div');
    el.className = 'bt-row' + (connected ? ' on' : '');
    el.innerHTML = '<span class="bt-ico">' + ICON + '</span><span class="bt-name"></span><span class="bt-state"></span>';
    el.querySelector('.bt-name').textContent = d.name || '';
    // the green frame already says "متصل"; repeating it on every paired row only ate the name
    el.querySelector('.bt-state').textContent = connected ? 'متصل' : '';
    return el;
  };

  const empty = (text) => {
    const el = document.createElement('div');
    el.className = 'bt-empty';
    el.textContent = text;
    return el;
  };

  function render(res) {
    listEl.innerHTML = '';
    const devices = Array.isArray(res && res.devices) ? res.devices : [];
    const connected = devices.filter((d) => d.present && d.ok);
    const paired = devices.filter((d) => !(d.present && d.ok));
    if (res && res.error === 'no-powershell') {
      countEl.textContent = '';
      listEl.append(empty('مش قادر أقرأ أجهزة البلوتوث من ويندوز'));
      return;
    }
    if (res && res.error === 'timeout') {
      countEl.textContent = '';
      listEl.append(empty('ويندوز اتأخر في الرد — دوس على التاب تاني'));
      return;
    }
    if (!devices.length) {
      countEl.textContent = '';
      if (radioOn === false) listEl.append(empty('البلوتوث مقفول — شغّله من الزرار فوق'));
      else listEl.append(empty(res && res.radio === false ? 'مفيش بلوتوث في الجهاز' : 'مفيش أجهزة مقترنة'));
      return;
    }
    countEl.textContent = connected.length ? connected.length + ' متصل' : '';
    for (const d of connected) listEl.append(row(d, true));
    for (const d of paired) listEl.append(row(d, false));
  }

  function load(force) {
    if (reading) return;
    if (shown) render(shown);
    else {
      listEl.innerHTML = '';
      listEl.append(empty('جاري قراءة أجهزة البلوتوث…'));
    }
    reading = true;
    // the read takes a second or more: say so instead of leaving the tab looking stuck
    if (countEl) countEl.textContent = 'بيقرأ…';
    const p = bridge.btList && bridge.btList();
    if (!p) {
      reading = false;
      render({ devices: [], error: 'no-powershell' });
      return;
    }
    p.then((res) => {
      reading = false;
      const next = res || { devices: [] };
      // a read that timed out keeps the list we already had instead of blanking the tab
      if (next.error === 'timeout' && shown && Array.isArray(shown.devices) && shown.devices.length) {
        render(shown);
        return;
      }
      shown = next;
      render(shown);
    }).catch(() => {
      reading = false;
      render({ devices: [], error: 'no-powershell' });
    });
  }

  function paintSwitch() {
    if (!sw) return;
    sw.setAttribute('aria-checked', radioOn ? 'true' : 'false');
    sw.classList.toggle('busy', sw.dataset.busy === '1');
    sw.disabled = radioOn === null || sw.dataset.busy === '1' || sw.dataset.locked === '1';
  }

  function readRadio() {
    if (!bridge.btRadio) return;
    Promise.resolve()
      .then(() => bridge.btRadio())
      .then((r) => {
        if (!sw) return;
        if (!r || !r.found) {
          sw.hidden = true;
          return;
        }
        radioOn = r.state === 'On';
        sw.hidden = false;
        if (r.canSet === false) {
          sw.dataset.locked = '1';
          sw.title = 'ويندوز مش بيسمح بالتحكم من هنا';
        }
        paintSwitch();
        render(shown || { devices: [] });
      })
      .catch(() => {});
  }

  if (sw) {
    sw.addEventListener('click', () => {
      if (!bridge.btSet || radioOn === null) return;
      const next = !radioOn;
      sw.dataset.busy = '1';
      paintSwitch();
      Promise.resolve()
        .then(() => bridge.btSet(next))
        .then((r) => {
          sw.dataset.busy = '0';
          if (r && r.ok) {
            radioOn = (r.state || (next ? 'On' : 'Off')) === 'On';
            shown = null;
            load(true);
          } else {
            showToast('bluetooth', next ? 'مش قادر أشغّل البلوتوث' : 'مش قادر أقفل البلوتوث', '', 0, 2500);
          }
          paintSwitch();
        })
        .catch(() => {
          sw.dataset.busy = '0';
          paintSwitch();
        });
    });
  }

  const active = () => {
    const v = document.querySelector('.view.active');
    return !!v && v.id === 'v-bt';
  };
  const start = () => {
    if (timer) return;
    if (radioOn === null) readRadio();
    load(true);
    timer = setInterval(() => { if (active()) load(true); }, 30000);
  };
  const stop = () => {
    if (!timer) return;
    clearInterval(timer);
    timer = null;
  };

  if (tab) tab.addEventListener('click', () => { readRadio(); load(false); start(); });
  document.addEventListener('visibilitychange', () => { if (document.hidden) stop(); });
  new MutationObserver(() => { if (active()) start(); else stop(); })
    .observe(document.body, { subtree: true, attributes: true, attributeFilter: ['class'] });

  const open = $('#bt-open');
  if (open) open.addEventListener('click', () => { if (bridge.btOpen) bridge.btOpen(); });
})();
