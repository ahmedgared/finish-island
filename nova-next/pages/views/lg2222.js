// 3.3.104: "Liquid Glass 2222", the refraction filter from the snippet Ahmed sent, as a theme.
// The filter is an SVG one: a displacement map (a red horizontal ramp, a green vertical ramp and a
// soft grey rounded rect, blurred) drives three feDisplacementMap passes - 165, 163 and 161, one per
// colour channel - and the three are recombined with screen blending, which is where the coloured
// fringe at the edge of the glass comes from.
// Two things the snippet leaves to the app:
//   * its map is drawn for 420x280 and its own comment says the four width/height attributes must
//     match the element, so the map is built for the island's size and rebuilt when it changes;
//   * the filter is applied to the captured desktop (#bd), not to the page behind the window: the
//     desktop is a canvas the app already owns, so the refraction costs one filter pass per capture
//     frame instead of one per display frame, and the pill and the open card both get it.
(() => {
  const W = 0.5; // rebuild no more often than this (s)
  const island = document.getElementById('island');
  const bd = document.getElementById('bd');
  if (!island || !bd) return;

  const NS = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('width', '0');
  svg.setAttribute('height', '0');
  svg.setAttribute('aria-hidden', 'true');
  svg.style.position = 'absolute';
  const filter = document.createElementNS(NS, 'filter');
  filter.setAttribute('id', 'lg2222');
  // (3.3.105) the region is wider than the element: at exactly the element's box the three passes
  // were cut off at its bounds, which drew a hard 90-degree rectangle with a colour fringe inside
  // the rounded card. The card's own radius clips the result now.
  filter.setAttribute('x', '-12%'); filter.setAttribute('y', '-12%');
  filter.setAttribute('width', '124%'); filter.setAttribute('height', '124%');
  filter.setAttribute('color-interpolation-filters', 'sRGB');
  const feImage = document.createElementNS(NS, 'feImage');
  feImage.setAttribute('x', '0'); feImage.setAttribute('y', '0');
  feImage.setAttribute('result', 'displacementMap');
  const el = (name, attrs) => {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    return n;
  };
  // one channel kept, the other two zeroed; alpha passes through (the fourth row)
  const keep = (channel) => {
    const row = { R: '1 0 0 0 0', G: '0 1 0 0 0', B: '0 0 1 0 0' }[channel];
    const zero = '0 0 0 0 0';
    const rows = { R: [row, zero, zero], G: [zero, row, zero], B: [zero, zero, row] }[channel];
    return el('feColorMatrix', { type: 'matrix', values: `${rows[0]} ${rows[1]} ${rows[2]} 0 0 0 1 0` });
  };
  // the three passes, in the snippet's order and with its scales
  const d1 = el('feDisplacementMap', { in: 'SourceGraphic', in2: 'displacementMap', scale: '165', xChannelSelector: 'R', yChannelSelector: 'G' });
  const m1 = keep('R'); m1.setAttribute('result', 'displacedR');
  const d2 = el('feDisplacementMap', { in: 'SourceGraphic', in2: 'displacementMap', scale: '163', xChannelSelector: 'R', yChannelSelector: 'G' });
  const m2 = keep('G'); m2.setAttribute('result', 'displacedG');
  const d3 = el('feDisplacementMap', { in: 'SourceGraphic', in2: 'displacementMap', scale: '161', xChannelSelector: 'R', yChannelSelector: 'G' });
  const m3 = keep('B'); m3.setAttribute('result', 'displacedB');
  const b1 = el('feBlend', { in: 'displacedR', in2: 'displacedG', mode: 'screen', result: 'rg' });
  const b2 = el('feBlend', { in: 'rg', in2: 'displacedB', mode: 'screen' });
  filter.append(feImage, d1, m1, d2, m2, d3, m3, b1, b2);
  svg.appendChild(filter);
  document.body.appendChild(svg);

  // the map, drawn for one size: only its four numbers change with the element
  function map(w, h) {
    const inset = 14, r = 26;
    const s = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">`
      + `<defs>`
      + `<linearGradient id="Y" x1="0" y1="3%" x2="0" y2="97%"><stop offset="0%" stop-color="#0F0"/><stop offset="100%" stop-color="#000"/></linearGradient>`
      + `<linearGradient id="X" x1="2%" y1="0" x2="98%" y2="0"><stop offset="0%" stop-color="#F00"/><stop offset="100%" stop-color="#000"/></linearGradient>`
      + `<filter id="g2"><feGaussianBlur stdDeviation="2"/></filter>`
      + `<filter id="g14"><feGaussianBlur stdDeviation="14"/></filter>`
      + `</defs>`
      + `<rect width="${w}" height="${h}" fill="#808080"/>`
      + `<g filter="url(#g2)">`
      + `<rect width="${w}" height="${h}" fill="#000080"/>`
      + `<rect width="${w}" height="${h}" fill="url(#Y)" style="mix-blend-mode:screen"/>`
      + `<rect width="${w}" height="${h}" fill="url(#X)" style="mix-blend-mode:screen"/>`
      + `<rect x="${inset}" y="${inset}" width="${Math.max(1, w - inset * 2)}" height="${Math.max(1, h - inset * 2)}" rx="${r}" ry="${r}" fill="#808080" filter="url(#g14)"/>`
      + `</g></svg>`;
    return 'data:image/svg+xml;utf8,' + encodeURIComponent(s);
  }

  let builtFor = '';
  let timer = 0;
  function build() {
    // (3.3.105) the capture element is 136% of the card and hangs off it (themes-4.css), so the map
    // is drawn for that box: a map smaller than the element left the margin undisplaced, and the
    // seam between the two was the hard edge and the colour fringe.
    const w = Math.round((island.clientWidth || 236) * 1.36);
    const h = Math.round((island.clientHeight || 32) * 1.36);
    const key = w + 'x' + h;
    if (!w || !h || key === builtFor) return;
    builtFor = key;
    feImage.setAttribute('width', String(w));
    feImage.setAttribute('height', String(h));
    feImage.setAttribute('preserveAspectRatio', 'none');
    feImage.setAttribute('href', map(w, h));
    feImage.setAttributeNS('http://www.w3.org/1999/xlink', 'xlink:href', map(w, h));
  }
  // the island's size is a CSS transition: rebuild once it settles, not on every frame of it
  const later = () => {
    clearTimeout(timer);
    timer = setTimeout(build, W * 1000);
  };
  try {
    new ResizeObserver(later).observe(island);
  } catch (_) {
    setInterval(build, 2000);
  }
  window.addEventListener('island:mode', later);
  build();
  // a theme switch is the moment the map matters: make sure it is the right size by then
  document.addEventListener('click', (e) => { if (e.target.closest?.('.th-card')) later(); }, true);
  window.__lg2222 = { build, size: () => builtFor };
})();
