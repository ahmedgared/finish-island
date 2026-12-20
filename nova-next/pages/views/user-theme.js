// (3.3.26) A theme the user wrote. The island applies features.userThemeCss as a stylesheet, and
// renderer.js points data-theme at features.userTheme when the chosen theme is "custom", so the
// block inside that css is what colours the pill. Nothing here decides anything: the file was
// checked before it was stored (theme_import.rs), and this only paints it.
(() => {
  const ID = 'user-theme';
  function paint() {
    // (3.3.90) a theme from the service is linked, not copied in: the app saved the sheet and serves
    // it from its own origin, so a 6.5 MB pack never crosses the page bridge as a string.
    const url = (state.features && state.features.userThemeUrl) || '';
    const css = (state.features && state.features.userThemeCss) || '';
    let el = document.getElementById(ID);
    if (url) {
      if (!el || el.tagName !== 'LINK') {
        if (el) el.remove();
        el = document.createElement('link');
        el.id = ID;
        el.rel = 'stylesheet';
        document.head.append(el);
      }
      if (el.getAttribute('href') !== url) el.setAttribute('href', url);
      return;
    }
    if (!css) {
      if (el) el.remove();
      return;
    }
    if (!el || el.tagName !== 'STYLE') {
      if (el) el.remove();
      el = document.createElement('style');
      el.id = ID;
      document.head.append(el);
    }
    if (el.textContent !== css) el.textContent = css;
  }
  paint();
  window.addEventListener('island:features', paint);
})();
