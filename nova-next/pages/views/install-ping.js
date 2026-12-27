// (3.6.36) Install ping at startup, once a day: the owner panel counts who installed
// the tool, with the device name the app already sends on every account call.
(() => {
  try {
    const today = new Date().toISOString().slice(0, 10);
    if (localStorage.getItem('install-ping') === today) return;
    const bridge = window.nova;
    const call = window.__acctCall || bridge?.acctCall;
    if (!call) return;
    call({ path: '/api/install', body: { version: '3.6.36' }, token: '' })
      .then(() => localStorage.setItem('install-ping', today))
      .catch(() => {});
  } catch {}
})();
