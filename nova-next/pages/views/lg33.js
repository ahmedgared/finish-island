// Liquid Glass 33 (3.3.108): the theme he pasted, with its refraction moved where the engine
// honours it.
//
// His stylesheet put the SVG filter inside backdrop-filter:
//   backdrop-filter: blur(1px) url(#lg-filter) blur(2px) saturate(1.5) brightness(1.1);
// Chromium - and so WebView2 - parses that and then paints none of it: the declaration is
// accepted, the backdrop comes out untouched, and even the blur beside it is lost. Measured on
// this engine with his own filter and a deliberately large scale: a striped backdrop behind such
// a panel stayed pixel-sharp. So the filter is built here and applied to the desktop capture
// (#bd), which is the element the engine does filter, with his numbers unchanged:
// fractalNoise baseFrequency 0.012 0.018, two octaves, seed 7, blurred 1.6, displaced by 14 on
// R and G. His WebKit fallback line stays as the sheet's own backdrop blur.
(() => {
  const NS = 'http://www.w3.org/2000/svg';
  const ID = 'lg33';
  let svg = null;

  function el(name, attrs) {
    const n = document.createElementNS(NS, name);
    for (const k in attrs) n.setAttribute(k, attrs[k]);
    return n;
  }

  function build() {
    if (document.getElementById(ID)) return;
    svg = el('svg', { width: '0', height: '0', 'aria-hidden': 'true' });
    svg.style.cssText = 'position:absolute;width:0;height:0;overflow:hidden;pointer-events:none';
    const defs = el('defs', {});
    // his filter, verbatim: -10%/120% region, sRGB, the same three primitives and numbers
    const f = el('filter', { id: ID, x: '-10%', y: '-10%', width: '120%', height: '120%', 'color-interpolation-filters': 'sRGB' });
    f.append(
      el('feTurbulence', { type: 'fractalNoise', baseFrequency: '0.012 0.018', numOctaves: '2', seed: '7', result: 'noise' }),
      el('feGaussianBlur', { in: 'noise', stdDeviation: '1.6', result: 'softNoise' }),
      // fractalNoise's own alpha is noise too, and the displacement passes it on: the card came out
      // transparent over the island's black, not glass. This forces the map's alpha to 1, so only
      // R and G move anything and the sheet keeps its colour.
      el('feColorMatrix', { in: 'softNoise', type: 'matrix', values: '1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 0 1', result: 'map' }),
      el('feDisplacementMap', { in: 'SourceGraphic', in2: 'map', scale: '14', xChannelSelector: 'R', yChannelSelector: 'G' }),
    );
    defs.append(f);
    svg.append(defs);
    document.body.appendChild(svg);
  }

  build();
  window.__lg33 = { build };
})();
