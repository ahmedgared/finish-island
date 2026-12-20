// (3.3.27) The Settings window wore the island's theme: body[data-theme] here is the same attribute
// themes.css answers to, and prefs-4.css painted the window's chrome from it.
// (3.3.101) It no longer does. Every time he picked a theme the whole Settings window changed with
// it (a green page, a green header, a green tab pill), which is not what a settings window is for.
// The theme belongs to the island: this page keeps the design it has with no theme picked
// ("original"), and a theme's colours appear here only inside that theme's own preview card
// (#themes-page .th-stage[data-theme="…"], which never touches the body).
(() => {
  const pin = () => {
    if (document.body.dataset.theme !== 'original') document.body.dataset.theme = 'original';
    if (document.documentElement.dataset.thLight !== '0') document.documentElement.dataset.thLight = '0';
  };
  pin();
  window.prefs?.features?.().then(pin);
  window.prefs?.onFeatures?.(pin);
})();
