// Bluetooth (3.3.18): what is connected first, then what is only paired. Read-only on purpose:
// nothing here connects, disconnects or pairs. The button opens Windows' own Bluetooth page.
(() => {
  const listEl = $('#bt-list');
  if (!listEl) return;
  const countEl = $('#bt-count');
  const tab = document.querySelector('[data-tab="bt"]');

  let reading = false;
  let shown = null;
  let timer = null;

  const ICON = '<svg class="s" viewBox="0 0 24 24"><path d="m7 7 10 10-5 4V3l5 4L7 17"/></svg>';

  const row = (d, connected) => {
    const el = document.createElement('div');
    el.className = 'bt-row' + (connected ? ' on' : '');
    el.innerHTML = '<span class="bt-ico">' + ICON + '</span><span class="bt-name"></span><span class="bt-state"></span>';
    el.querySelector('.bt-name').textContent = d.name || '';
    el.querySelector('.bt-state').textContent = connected ? 'متصل' : 'مقترن · غير متصل';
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
    if (!devices.length) {
      countEl.textContent = '';
      listEl.append(empty(res && res.radio === false ? 'مفيش بلوتوث في الجهاز' : 'مفيش أجهزة مقترنة'));
      return;
    }
    countEl.textContent = connected.length ? connected.length + ' متصل' : '';
    for (const d of connected) listEl.append(row(d, true));
    for (const d of paired) listEl.append(row(d, false));
  }

  function load(force) {
    if (reading) return;
    if (!force && shown) render(shown);
    else if (!shown) {
      listEl.innerHTML = '';
      listEl.append(empty('جاري قراءة أجهزة البلوتوث…'));
    }
    reading = true;
    const p = bridge.btList && bridge.btList();
    if (!p) {
      reading = false;
      render({ devices: [], error: 'no-powershell' });
      return;
    }
    p.then((res) => {
      shown = res || { devices: [] };
      reading = false;
      render(shown);
    }).catch(() => {
      reading = false;
      render({ devices: [], error: 'no-powershell' });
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
