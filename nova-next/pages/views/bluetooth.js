// Bluetooth (3.3.18, reworked 3.3.22): what Windows says is connected, what is only paired, and -
// only when Windows actually allows this app - a switch for the radio itself.
//
// Two separate questions, two separate calls:
//   bridge.btRadio()  the radio and this app's permission for it, in our own process (btradio.rs)
//   bridge.btList()   the device list, read by a hidden PowerShell (no permission needed for that)
// Nothing here connects, disconnects or pairs a device, and the tab never claims a device is
// connected unless Windows says it is.
(() => {
  const listEl = $('#bt-list');
  if (!listEl) return;
  const countEl = $('#bt-count');
  const noteEl = $('#bt-note');
  const scanBtn = $('#bt-scan');
  const tab = document.querySelector('[data-tab="bt"]');
  const sw = $('#bt-sw');

  let reading = false;
  let shown = null;
  let radio = null;
  let timer = null;
  let scanning = false;
  let scanned = false;
  let near = []; // devices the last scan found: discoverable, not paired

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

  // the switch exists only when every one of these is true, because a switch that cannot move is a lie
  const canSwitch = () => !!(radio && radio.found && radio.access === 'Allowed' && radio.canSet && radio.state);
  const radioOff = () => !!(radio && radio.state === 'Off');

  function paintSwitch() {
    if (!sw) return;
    const ok = canSwitch();
    sw.hidden = !ok;
    sw.disabled = !ok || sw.dataset.busy === '1';
    sw.setAttribute('aria-checked', radio && radio.state === 'On' ? 'true' : 'false');
    sw.classList.toggle('busy', sw.dataset.busy === '1');
    sw.title = radio && radio.state === 'On' ? 'اقفل البلوتوث' : 'شغّل البلوتوث';
  }

  function paintNote() {
    if (!noteEl) return;
    // nothing to explain while the switch is there, or when the machine has no radio at all
    const show = !!(radio && radio.found && !canSwitch());
    noteEl.hidden = !show;
    if (!show) {
      noteEl.textContent = '';
      return;
    }
    let why;
    if (radio.access === 'DeniedByUser') {
      why = 'ويندوز مانع التطبيق من التحكم في البلوتوث — فعّل «السماح للتطبيقات بالتحكم في الراديو» من إعدادات الخصوصية';
    } else if (radio.access !== 'Allowed') {
      why = 'ويندوز رفض طلب التحكم في البلوتوث من التطبيق — استخدم إعدادات البلوتوث';
    } else {
      why = 'الراديو ده مش بيقبل التحكم من التطبيقات — استخدم إعدادات البلوتوث';
    }
    // the exact answer Windows gave, so the next test says which case this machine is in
    const diag = 'حالة الإذن: ' + (radio.access || '؟') + ' · قابل للتحكم: ' + (radio.canSet ? 'نعم' : 'لأ');
    noteEl.innerHTML = '<span class="bt-why"></span><span class="bt-diag"></span>';
    noteEl.querySelector('.bt-why').textContent = why;
    noteEl.querySelector('.bt-diag').textContent = diag;
  }

  function render(res) {
    listEl.innerHTML = '';
    const devices = Array.isArray(res && res.devices) ? res.devices : [];
    const connected = devices.filter((d) => d.connected);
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
      if (radioOff()) listEl.append(empty('البلوتوث مقفول — شغّله من إعدادات ويندوز'));
      else listEl.append(empty(res && res.radio === false ? 'مفيش بلوتوث في الجهاز' : 'مفيش أجهزة مقترنة'));
      if (scanned) listEl.append(nearGroup());
      return;
    }
    countEl.textContent = connected.length ? connected.length + ' متصل' : '';
    for (const d of devices) listEl.append(row(d));
    if (scanned) listEl.append(nearGroup());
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

  // devices that are discoverable right now: a separate group from paired and from connected
  function nearGroup() {
    const frag = document.createDocumentFragment();
    const head = document.createElement('div');
    head.className = 'bt-near-head';
    head.textContent = near.length ? 'متاح دلوقتي · غير مقترن' : 'مفيش أجهزة ظاهرة دلوقتي';
    frag.append(head);
    for (const name of near) {
      const el = document.createElement('div');
      el.className = 'bt-row near';
      el.innerHTML = '<span class="bt-ico">' + ICON + '</span><span class="bt-name"></span><span class="bt-state">متاح</span>';
      el.querySelector('.bt-name').textContent = name;
      frag.append(el);
    }
    const tail = document.createElement('div');
    tail.className = 'bt-near-head';
    tail.textContent = near.length ? 'الاقتران بيتم من إعدادات ويندوز' : 'اتأكد إن الجهاز في وضع الاقتران وقريب، وجرّب تاني';
    frag.append(tail);
    return frag;
  }

  function scan() {
    if (scanning || !scanBtn) return;
    if (radio && radio.state === 'Off') {
      showToast('bluetooth', 'شغّل البلوتوث الأول', '', 0, 2500);
      return;
    }
    if (!bridge.btScan) return;
    const secs = 15;
    scanning = true;
    scanBtn.disabled = true;
    let left = secs;
    scanBtn.textContent = 'بيدوّر… ' + left + ' ث';
    const tick = setInterval(() => {
      left -= 1;
      if (left > 0) scanBtn.textContent = 'بيدوّر… ' + left + ' ث';
    }, 1000);
    Promise.resolve()
      .then(() => bridge.btScan(secs))
      .then((r) => {
        near = (r && Array.isArray(r.devices) ? r.devices : []).slice(0, 6);
        scanned = true;
        if (shown) render(shown);
        if (r && r.error) showToast('bluetooth', 'البحث ما اشتغلش', '', 0, 2500);
      })
      .catch(() => {
        near = [];
        scanned = true;
        if (shown) render(shown);
      })
      .then(() => {
        clearInterval(tick);
        scanning = false;
        scanBtn.disabled = false;
        scanBtn.textContent = 'بحث';
      });
  }

  if (scanBtn) scanBtn.addEventListener('click', scan);

  function readRadio() {
    if (!bridge.btRadio) return;
    Promise.resolve()
      .then(() => bridge.btRadio())
      .then((r) => {
        radio = r || null;
        paintSwitch();
        paintNote();
        if (shown) render(shown);
      })
      .catch(() => {});
  }

  if (sw) {
    sw.addEventListener('click', () => {
      if (!bridge.btSet || !canSwitch()) return;
      const next = !(radio && radio.state === 'On');
      sw.dataset.busy = '1';
      paintSwitch();
      Promise.resolve()
        .then(() => bridge.btSet(next))
        .then((r) => {
          sw.dataset.busy = '0';
          if (!(r && r.ok)) {
            const why = r && r.reason === 'policy' ? 'ويندوز رفض التغيير' : 'مش قادر أغيّر البلوتوث';
            showToast('bluetooth', why, '', 0, 2500);
          }
          readRadio();
          shown = null;
          load(true);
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
    readRadio();
    load(true);
    timer = setInterval(() => { if (active()) { readRadio(); load(true); } }, 30000);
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
