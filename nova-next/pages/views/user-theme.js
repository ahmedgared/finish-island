// (3.3.26) A theme the user wrote. The island applies features.userThemeCss as a stylesheet, and
// renderer.js points data-theme at features.userTheme when the chosen theme is "custom", so the
// block inside that css is what colours the pill. Nothing here decides anything: the file was
// checked before it was stored (theme_import.rs), and this only paints it.
(() => {
  const ID = 'user-theme';
  function paint() {
    const css = (state.features && state.features.userThemeCss) || '';
    let el = document.getElementById(ID);
    if (!css) {
      if (el) el.remove();
      return;
    }
    if (!el) {
      el = document.createElement('style');
      el.id = ID;
      document.head.append(el);
    }
    if (el.textContent !== css) el.textContent = css;
  }
  paint();
  window.addEventListener('island:features', paint);
})();
