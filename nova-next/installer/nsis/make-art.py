"""The installer's pictures, from Nova's own logo (build/icon.png):
  art/sidebar.bmp  164 x 314, the Welcome and Finish pages
  art/header.bmp   150 x 57, the top of the other pages
    python nova-next/installer/nsis/make-art.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parent / 'art'
LOGO = Image.open(ROOT / 'build' / 'icon.png').convert('RGBA')
BOLD = 'C:/Windows/Fonts/segoeuib.ttf'
TEXT = 'C:/Windows/Fonts/segoeui.ttf'


def gradient(w, h, top, bottom):
    im = Image.new('RGB', (w, h))
    px = im.load()
    for y in range(h):
        t = y / max(1, h - 1)
        c = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
        for x in range(w):
            px[x, y] = c
    return im


def glow(im, cx, cy, r, color, strength):
    layer = Image.new('RGBA', im.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for i in range(r, 0, -2):
        a = round(strength * (1 - i / r) ** 2)
        d.ellipse((cx - i, cy - i, cx + i, cy + i), fill=(*color, a))
    return Image.alpha_composite(im.convert('RGBA'), layer)


POSTER = Path(__file__).resolve().parent / 'art' / 'poster.jpg'


def sidebar():
    w, h = 164, 314
    # (3.3.88) his own poster for the wizard's side panel. He drew it at exactly 164 x 314, the
    # size the Welcome and Finish pages ask for, so it goes in as it is: no crop, no restyle, and
    # the text of the page sits beside it, never on top of it.
    if POSTER.exists():
        poster = Image.open(POSTER).convert('RGB')
        if poster.size != (w, h):
            poster = poster.resize((w, h), Image.LANCZOS)
        poster.save(OUT / 'sidebar.bmp')
        return
    # (3.3.86) his own colours: the dark of the logo tile, and the cyan of its outline
    im = gradient(w, h, (17, 19, 25), (24, 30, 42))
    im = glow(im, w // 2, 108, 90, (169, 232, 255), 52)
    logo = LOGO.resize((84, 84), Image.LANCZOS)
    im.alpha_composite(logo, ((w - 84) // 2, 66))
    d = ImageDraw.Draw(im)
    f1, f2 = ImageFont.truetype(BOLD, 19), ImageFont.truetype(TEXT, 11)
    for text, font, y, fill in (('Finish Island', f1, 168, (255, 255, 255)), ('A living island for', f2, 200, (176, 184, 198)),
                                ('your Windows desktop', f2, 215, (176, 184, 198)), ('by AmerTech', f2, 284, (128, 136, 152))):
        tw = d.textlength(text, font=font)
        d.text(((w - tw) / 2, y), text, font=font, fill=fill)
    im.convert('RGB').save(OUT / 'sidebar.bmp')


def header():
    w, h = 150, 57
    im = Image.new('RGBA', (w, h), (255, 255, 255, 255))
    logo = LOGO.resize((40, 40), Image.LANCZOS)
    im.alpha_composite(logo, (w - 40 - 10, (h - 40) // 2))
    im.convert('RGB').save(OUT / 'header.bmp')


if __name__ == '__main__':
    OUT.mkdir(exist_ok=True)
    sidebar()
    header()
    print('made', [p.name for p in OUT.iterdir()])
