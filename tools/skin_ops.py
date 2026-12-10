import math
from PIL import Image, ImageDraw, ImageFilter

TYPES = ["knob", "button", "meter", "panel", "switch", "fader", "jewel", "reel"]
STYLES = ["realistic_vintage", "realistic_modern", "wa_wabi_sabi", "bauhaus_minimal", "zen_digital"]

def auto_cutout_white(im: Image.Image, tol: float = 38.0) -> Image.Image:
    im = im.convert("RGBA")
    w, h = im.size
    corners = [im.getpixel((2, 2))[:3], im.getpixel((w-3, 2))[:3], im.getpixel((2, h-3))[:3], im.getpixel((w-3, h-3))[:3]]
    bg_r = sum(c[0] for c in corners) / 4.0
    bg_g = sum(c[1] for c in corners) / 4.0
    bg_b = sum(c[2] for c in corners) / 4.0
    if (bg_r + bg_g + bg_b) / 3.0 < 205.0:
        return im
    # Flood-fill solo dall'esterno (non buca mai riflessi bianchi o quadranti VU interni!)
    work = im.convert("RGB")
    marker = (255, 0, 255)
    for seed in ((0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1), (w // 2, 0), (w // 2, h - 1)):
        r0, g0, b0 = work.getpixel(seed)
        if math.sqrt((r0 - bg_r)**2 + (g0 - bg_g)**2 + (b0 - bg_b)**2) <= tol:
            ImageDraw.floodfill(work, seed, marker, thresh=int(tol))
    mask = Image.new("L", (w, h), 255)
    px_w, px_m, px_o = work.load(), mask.load(), im.load()
    for y in range(h):
        for x in range(w):
            if px_w[x, y] == marker:
                px_m[x, y] = 0
            elif px_o[x, y][3] < 250:
                px_m[x, y] = px_o[x, y][3]
    # Anti-alias morbido 1px sul bordo scontornato
    mask = mask.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
    out = im.copy()
    out.putalpha(mask)
    return out

def trim_alpha(im: Image.Image, pad: int = 4) -> Image.Image:
    im = im.convert("RGBA")
    bbox = im.split()[3].point(lambda a: 255 if a > 24 else 0).getbbox()
    if not bbox:
        return im
    return im.crop((max(0, bbox[0]-pad), max(0, bbox[1]-pad), min(im.width, bbox[2]+pad), min(im.height, bbox[3]+pad)))

def make_knob_circle(im: Image.Image, size: int = 256) -> Image.Image:
    im = trim_alpha(im)
    s = max(im.size)
    sq = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    sq.paste(im, ((s - im.width) // 2, (s - im.height) // 2))
    sq = sq.resize((size, size), Image.LANCZOS)
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).ellipse((4, 4, size - 4, size - 4), fill=255)
    mask = mask.filter(ImageFilter.GaussianBlur(0.7))
    a_orig = sq.split()[3]
    a_comb = Image.eval(a_orig, lambda v: v)
    px_o, px_m, px_c = a_orig.load(), mask.load(), a_comb.load()
    for y in range(size):
        for x in range(size):
            px_c[x, y] = min(px_o[x, y], px_m[x, y])
    sq.putalpha(a_comb)
    return sq

def classify(im: Image.Image, path: str, needs_cutout: bool):
    w, h = im.size
    ratio = w / max(1, h)
    p = path.lower()
    if any(k in p for k in ("wa_", "washi", "sumi", "enso")): style = "wa_wabi_sabi"
    elif "bauhaus" in p: style = "bauhaus_minimal"
    elif "zen" in p or "digital" in p: style = "zen_digital"
    else: style = "realistic_vintage"

    if ratio >= 2.05 or any(k in p for k in ("panel", "rack", "mod500")): ftype = "panel"
    elif "fader" in p or ratio <= 0.45: ftype = "fader"
    elif "reel" in p or "bobina" in p: ftype = "reel"
    elif "jewel" in p or max(w, h) <= 96: ftype = "jewel"
    elif "vu" in p or "meter" in p or (1.35 <= ratio < 2.05 and not any(k in p for k in ("btn", "mute", "solo", "cue", "off"))): ftype = "meter"
    elif any(k in p for k in ("btn", "mute", "solo", "cue", "bank")) or (1.15 <= ratio <= 1.75): ftype = "button"
    elif any(k in p for k in ("toggle", "switch")): ftype = "switch"
    else: ftype = "knob"

    group = "cutout" if needs_cutout else ("panel" if ftype == "panel" else "ready")
    return ftype, style, group
