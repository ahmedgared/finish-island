// (3.3.27) The Settings window wears the island's theme: body[data-theme] here is the same attribute
// themes.css answers to, so the window's colours follow whatever the island is wearing (an imported
// theme included). prefs-4.css does the mapping; this only keeps the attribute true.
(() => {
  function apply(f) {
    if (!f) return;
    const id = f.theme === 'custom' ? (f.userTheme || 'original') : (f.theme || 'original');
    if (document.body.dataset.theme !== id) document.body.dataset.theme = id;
    // a light theme needs the window to say so: the paper surfaces and the ink are picked in css
    document.documentElement.dataset.thLight = ['graphite', 'porcelain', 'papyrus', 'sand', 'matcha', 'lotus'].includes(id) ? '1' : '0';
  }
  window.prefs?.features?.().then(apply);
  window.prefs?.onFeatures?.(apply);
})();
