#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL). Deterministic, offline."""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = "#f87171"; ACC2 = "#38bdf8"; TITLE = "ARA 1919 — Seafood Freshness Guide"; MOTIF = "icebed"
SUB = "Bright eyes, sea smell, cold ice — judge the fish before the pan."
KPIS = [('Freshness', '77/100'), ('Verdict', 'excellent'), ('Safe hours', '48 h'), ('Cook to', '63 °C')]
ROWS = ['Eyes — 9/10 bright', 'Smell — 9/10 sea', 'Safe window — 48 h left']

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    return ImageFont.truetype("/usr/share/fonts/truetype/dejavu/" + name, size)

def hx(c):
    return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))

def motif(d, x, y, s, frac):
    acc, acc2 = hx(ACC), hx(ACC2)
    if MOTIF == "swirl":
        for r, col in [(s, acc), (int(s*0.66), acc2), (int(s*0.36), acc)]:
            d.arc([x-r, y-r, x+r, y+r], start=20, end=20+int(320*frac), fill=col, width=max(6, s//9))
        d.ellipse([x-10, y-10, x+10, y+10], fill=acc)
    elif MOTIF == "layers":
        for i in range(4):
            w = int(s*2*(0.45+0.5*frac*(1-i*0.14)))
            d.rounded_rectangle([x-s, y-s+i*(s//2), x-s+w, y-s+i*(s//2)+s//3], 12,
                                fill=acc if i % 2 == 0 else acc2)
    elif MOTIF == "grate":
        lit = int(48*frac)
        for i in range(48):
            cx, cy = x-s+(i % 8)*(s//4), y-s+(i//8)*(s//4)
            d.rounded_rectangle([cx, cy, cx+s//5, cy+s//5], 6,
                                fill=acc if i < lit else (40, 48, 64))
    elif MOTIF == "curve":
        pts = []
        for i in range(25):
            f = i/24
            if 0.42 <= f <= 0.62:
                yy = y+s-0.42*1.35*2*s*frac
            elif f < 0.42:
                yy = y+s-f*1.35*2*s*frac
            else:
                yy = y+s-0.42*1.35*2*s*frac-(f-0.62)*2*s*frac
            pts.append((x-s+f*2*s, max(y-s, yy)))
        d.line(pts, fill=acc, width=8, joint="curve")
        d.ellipse([pts[-1][0]-9, pts[-1][1]-9, pts[-1][0]+9, pts[-1][1]+9], fill=acc2)
    else:
        lit = int(24*frac)
        for i in range(24):
            cx, cy = x-s+(i % 6)*(s//3), y-s+(i//6)*(s//3)
            r = s//7
            col = acc2 if i < lit else (45, 60, 80)
            d.polygon([(cx, cy-r), (cx+r, cy), (cx, cy+r), (cx-r, cy)], fill=col)

def frame(w, h, frac):
    img = Image.new("RGB", (w, h), (7, 11, 20))
    d = ImageDraw.Draw(img, "RGBA")
    acc = hx(ACC)
    d.ellipse([-w//4, -h//2, w//2, h//3], fill=acc+(36,))
    d.ellipse([int(w*0.62), int(h*0.55), int(w*1.25), int(h*1.3)], fill=hx(ACC2)+(30,))
    d.rounded_rectangle([36, 30, 210, 74], 22, fill=(255, 255, 255, 22), outline=(255, 255, 255, 60))
    d.text((58, 40), "ARA 1919", font=font(24, True), fill=(238, 244, 251))
    d.rounded_rectangle([w-250, 30, w-36, 74], 22, fill=(255, 255, 255, 22), outline=(255, 255, 255, 60))
    d.text((w-222, 42), "EN  PT  ES", font=font(22, True), fill=acc)
    d.text((40, 100), TITLE.split("— ", 1)[1], font=font(42, True), fill=(238, 244, 251))
    d.text((40, 158), SUB[:88], font=font(21), fill=(169, 188, 205))
    d.rounded_rectangle([40, 205, w-40, 205+int(h*0.42)], 28, fill=(255, 255, 255, 16),
                        outline=(255, 255, 255, 46))
    motif(d, 230, 205+int(h*0.21), int(h*0.15), frac)
    d.text((430, 250), "%d%%" % round(frac*100), font=font(72, True), fill=acc)
    for i, row in enumerate(ROWS[:3]):
        d.text((432, 350+i*38), row[:52], font=font(21), fill=(219, 231, 243))
    kw = (w-80-3*14)//4
    for i, (label, value) in enumerate(KPIS):
        x = 40+i*(kw+14); y = h-150
        d.rounded_rectangle([x, y, x+kw, y+104], 20, fill=(255, 255, 255, 14),
                            outline=(255, 255, 255, 40))
        d.text((x+16, y+14), label.upper()[:18], font=font(16, True), fill=(169, 188, 205))
        d.text((x+16, y+42), value[:14], font=font(32, True), fill=(238, 244, 251))
    return img

def main():
    assets = os.path.join(ROOT, "assets")
    os.makedirs(assets, exist_ok=True)
    frame(1200, 750, 0.86).save(os.path.join(assets, "print.png"))
    frames = [frame(800, 500, 0.12+0.74*i/11) for i in range(12)]
    frames[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("print.png and demo.gif written")

if __name__ == "__main__":
    main()
