// Bluetooth (3.3.18, reworked 3.3.21): what Windows says is connected, what is only paired, and -
// when Windows allows it - a switch for the radio itself. Nothing here connects, disconnects or
// pairs a device, and the tab never claims a device is connected unless Windows says it is.
(() => {
  const listEl = $('#bt-list');
  if (!listEl) return;
  const countEl = $('#bt-count');
  const noteEl = $('#bt-note');
  const tab = document.querySelector('[data-tab="bt"]');
  const sw = $('#bt-sw');

  let reading = false;
  let shown = null;
  let timer = null;

  const ICON = '<svg class="s" viewBox="0 0 24 24"><path d="m7 7 10 10-5 4V3l5 4L7 17"/></svg>';

  const row = (d) => {
    const el = document.createElement('div');
    el.className = 'bt-row' + (d.connected ? ' on' : '');
    el.innerHTML = '<span class="bt-ico">' + ICON + '</span><span class="bt-name"></span><span class="bt-state"></span>';
    el.querySelector('.bt-name').textContent = d.name || '';
    // the green frame already says "متصل"; a paired row says nothing rather than repeating itself
    el.querySelector('.bt-state').textContent = d.connected ? 'متصل' : '';
    return el;
  };

  const empty = (text) => {
    const el = document.createElement('div');
    el.className = 'bt-empty';
    el.textContent = text;
    return el;
  };

  const radioOff = (res) => res && res.state === 'Off';
  const canSwitch = (res) => !!(res && res.canSet && res.state);

  function paintSwitch(res) {
    if (!sw) return;
    const ok = canSwitch(res);
    sw.hidden = !ok;
    sw.disabled = !ok || sw.dataset.busy === '1';
    sw.setAttribute('aria-checked', res && res.state === 'On' ? 'true' : 'false');
    sw.classList.toggle('busy', sw.dataset.busy === '1');
    sw.title = res && res.state === 'On' ? 'اقفل البلوتوث' : 'شغّل البلوتوث';
  }

  function paintNote(res) {
    if (!noteEl) return;
    // Windows said this adapter cannot be switched by an app: say so and point at the supported way
    const denied = res && res.state && res.canSet === false;
    noteEl.hidden = !denied;
    if (denied) noteEl.textContent = 'التحكم في البلوتوث من هنا مش متاح على الجهاز ده — استخدم إعدادات البلوتوث';
  }

  function render(res) {
    listEl.innerHTML = '';
    const devices = Array.isArray(res && res.devices) ? res.devices : [];
    const connected = devices.filter((d) => d.connected);
    paintSwitch(res);
    paintNote(res);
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
      if (radioOff(res)) listEl.append(empty('البلوتوث مقفول — شغّله من إعدادات ويندوز'));
      else listEl.append(empty(res && res.radio === false ? 'مفيش بلوتوث في الجهاز' : 'مفيش أجهزة مقترنة'));
      return;
    }
    countEl.textContent = connected.length ? connected.length + ' متصل' : '';
    for (const d of devices) listEl.append(row(d));
  }

  function load(force) {
    if (reading) return;
    if (shown) render(shown);
    else {
      listEl.innerHTML = '';
      listEl.append(empty('جاري قراءة أجهزة البلوتوث…'));
    }
    reading = true;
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

  if (sw) {
    sw.addEventListener('click', () => {
      const res = shown || {};
      if (!bridge.btSet || !canSwitch(res)) return;
      const next = res.state !== 'On';
      sw.dataset.busy = '1';
      paintSwitch(res);
      Promise.resolve()
        .then(() => bridge.btSet(next))
        .then((r) => {
          sw.dataset.busy = '0';
          if (r && r.ok) {
            shown = null;
            load(true);
          } else {
            // Windows refused or the adapter cannot switch: report it, and never show a state we
            // did not reach
            const why = r && r.access === 'DeniedBySystem' ? 'ويندوز رفض التحكم' : 'مش قادر أغيّر البلوتوث';
            showToast('bluetooth', why, '', 0, 2500);
            load(true);
          }
          paintSwitch(shown || res);
        })
        .catch(() => {
          sw.dataset.busy = '0';
          paintSwitch(shown || res);
        });
    });
  }

  const active = () => {
    const v = document.querySelector('.view.active');
    return !!v && v.id === 'v-bt';
  };
  const start = () => {
    if (timer) return;
    load(true);
    timer = setInterval(() => { if (active()) load(true); }, 30000);
  };
  const stop = () => {
    if (!timer) return;
    clearInterval(timer);
    timer = null;
  };

  if (tab) tab.addEventListener('click', () => { load(false); start(); });
  document.addEventListener('visibilitychange', () => { if (document.hidden) stop(); });
  new MutationObserver(() => { if (active()) start(); else stop(); })
    .observe(document.body, { subtree: true, attributes: true, attributeFilter: ['class'] });

  const open = $('#bt-open');
  if (open) open.addEventListener('click', () => { if (bridge.btOpen) bridge.btOpen(); });
})();
