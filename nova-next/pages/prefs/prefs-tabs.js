// (3.3.31) Settings reads as two tabs - General and Island - with the language switch in the bar at
// the top, instead of a column of ten pages down the side.
//
// prefs.js still owns which page is open: it shows one section, remembers the last one, and its
// search decides for itself what is visible. This file only decides which pages a tab shows, and
// keeps the bar in step with whatever prefs.js put on screen.
(() => {
  // which tab a page belongs to. Kept here, not on the sections themselves: the page's own markup
  // is what nova-assets' patches match on, so it stays as it was.
  const TAB_OF = {
    general: 'general', connections: 'general', plugins: 'general', support: 'general', credits: 'general',
    island: 'island', widgets: 'island', 'themes-page': 'island', companion: 'island', faith: 'island', alerts: 'island',
  };
  const tabOf = (p) => TAB_OF[p.id] || 'general';
  const pages = [...document.querySelectorAll('.page')];
  const tabs = [...document.querySelectorAll('.tabs [data-tab]')];
  const content = document.getElementById('content');
  const find = document.getElementById('find');
  if (!pages.length || !tabs.length || !content) return;

  const PAGE_KEY = 'prefs-page';
  const openPage = () => document.querySelector('.page.on') || pages[0];
  const openTab = () => tabOf(openPage());

  let painting = false;
  function paint() {
    if (painting) return;
    painting = true;
    const tab = openTab();
    for (const p of pages) p.classList.toggle('tab-on', tabOf(p) === tab);
    for (const b of tabs) b.setAttribute('aria-selected', String(b.dataset.tab === tab));
    painting = false;
  }

  // A tab opens on its first page, exactly as the first link of a sidebar group used to.
  for (const b of tabs) {
    b.addEventListener('click', () => {
      const tab = b.dataset.tab;
      if (tab === openTab()) { content.scrollTop = 0; return; }
      const first = pages.find((p) => tabOf(p) === tab);
      if (!first) return;
      if (find && find.value) { find.value = ''; find.dispatchEvent(new Event('input')); }
      document.body.classList.remove('searching');
      for (const p of pages) p.classList.toggle('on', p === first);
      try { localStorage.setItem(PAGE_KEY, first.id); } catch {}
      content.scrollTop = 0;
      paint();
    });
  }

  // The line at the end that says nothing needs saving by hand. Written here rather than in
  // prefs/index.html, where the last section's closing tags belong to a patch.
  if (!document.getElementById('autosave')) {
    const foot = document.createElement('p');
    foot.className = 'autosave';
    foot.id = 'autosave';
    foot.textContent = 'Changes are saved as you make them';
    content.appendChild(foot);
  }

  // prefs.js swaps pages (and search hides or shows them) by touching classes: follow that.
  new MutationObserver(paint).observe(content, {
    subtree: true, childList: true, attributes: true, attributeFilter: ['class'],
  });
  paint();
})();
