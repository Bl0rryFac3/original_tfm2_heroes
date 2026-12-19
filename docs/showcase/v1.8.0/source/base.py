"""Original Page and ability card templates for the showcase renderer."""

from PIL import Image, ImageOps, ImageDraw, ImageFont
import json
from functools import lru_cache
from pathlib import Path

R = Path(__file__).resolve().parent
M = R / "media"
O = R.parent
INK = "#241c2a"
RULE = "#c5b7a7"
PAPER = "#f4efe6"
MILK = "#fff9ec"
HUES = {
    "sm": ("#4c3029", "#e9d5ae", "#ffce78", "#85542b"),
    "mg": ("#32253e", "#e4d9ed", "#ddc2fa", "#6d4d8a"),
}
N = {
    "mg": "Maiden-Ghost-Showcase",
    "sm": "Sack-Man-Showcase",
    "all": "Original-TFM2-Heroes-Collection",
}
F = {
    "en": ["Barlow-Regular.ttf", "Barlow-SemiBold.ttf", "InstrumentSerif-Regular.ttf"],
}


@lru_cache(None)
def font(lang, kind, s):
    return ImageFont.truetype(str(R / "fonts" / F[lang][kind]), s)


@lru_cache(None)
def im(f):
    return Image.open(f).convert("RGBA")


def stamp(dst, p, box):
    x, y, w, h = box
    sc = min(w / p.width, h / p.height)
    if sc > 2:
        sc = int(sc)
    p = p.resize(
        (round(sc * p.width), round(sc * p.height)),
        Image.Resampling.NEAREST if sc > 1 else Image.Resampling.LANCZOS,
    )
    dst.paste(p, (x + (w - p.width) // 2, y + (h - p.height) // 2), p)


hero = icon = None  # Assigned by layout.py after loading the roster.


def pips(dst, num, x, y, s):
    p = im(M / f"mt_burden_{num}#sheet.png")
    stamp(dst, p.crop(p.getbbox()), (x, y, 23 * s, 7 * s))


def pattern(d, k, x, y, w, c):
    for j in range(w // 16):
        u = x + j * 16
        if k == "sm":
            d.line((u, y + 9, u + 7, y + 2, u + 14, y + 9), fill=c, width=3)
            d.line((u, y + 15, u + 7, y + 8, u + 14, y + 15), fill=c, width=2)
        else:
            d.polygon(
                [
                    (u, y + 8),
                    (u + 6, y + 5),
                    (u + 8, y),
                    (u + 10, y + 5),
                    (u + 16, y + 8),
                    (u + 10, y + 10),
                    (u + 8, y + 15),
                    (u + 6, y + 10),
                ],
                fill=c,
            )


copy = {"en": json.loads((R / "en.json").read_text(encoding="utf8"))}


class Page:
    def __init__(self, lang, k, size):
        self.l = lang
        self.ko = lang == "ko"
        self.k = k
        self.t = copy[lang]
        self.p = Image.new("RGB", size, PAPER)
        self.d = ImageDraw.Draw(self.p)

    def rect(self, x, y, w, h, c):
        self.d.rectangle((x, y, x + w - 1, y + h - 1), fill=c)

    def txt(self, x, y, s, pt=26, c=INK, kind=0, w=0, right=False, latin=False):
        lang = "en" if latin else self.l
        if lang == "ko":
            pt = round(pt * [0.91, 0.9, 0.83][kind])
        f = font(lang, kind, pt)
        b = f.getbbox(s)
        while w and b[2] - b[0] > w:
            pt -= 1
            f = font(lang, kind, pt)
            b = f.getbbox(s)
        assert pt >= 12, (s, w, pt)
        length = b[2] - b[0]
        if right:
            x -= length
        assert (
            0 <= x and x + length <= self.p.width and y + b[3] - b[1] <= self.p.height
        ), (s, x, length, y)
        self.d.text((x - b[0], y - b[1]), s, c, font=f)
        return y + b[3] - b[1]

    def para(self, x, y, s, w, h, pt=28, c=INK):
        start = round(pt * (0.91 if self.ko else 1))
        for size in range(start, 14, -1):
            f = font(self.l, 0, size)
            lines = []
            line = ""
            for word in s.split():
                both = (line + " " + word).strip()
                if f.getlength(both) > w - 2:
                    lines.append(line)
                    line = word
                else:
                    line = both
            lines.append(line)
            leading = round(size * (1.44 if self.ko else 1.29))
            if leading * (len(lines) - 1) + size <= h:
                break
        assert size >= 17, (s, size)
        top = font(self.l, 0, size).getbbox("한" if self.ko else "H")[1]
        for i, line in enumerate(lines):
            self.d.text((x, y + i * leading - top), line, font=f, fill=c)
        return len(lines) * leading

    def top(self, label):
        w = self.p.width
        s = 182 if w > 1000 else 133
        x = 50 if w > 1000 else 26
        stamp(self.p, im(M / "logo.png"), (x, 0, s, 100 if w > 1000 else 70))
        self.txt(
            w - x,
            40 if w > 1000 else 26,
            label,
            24 if w > 1000 else 20,
            "#624378",
            1,
            right=True,
        )

    def cooldown(self, k, n):
        a = self.t[k]["numbers"][n - 2]
        return ("재사용 대기시간 " + a + "초") if self.ko else a + "s cooldown"

    def footer(self):
        self.txt(50, self.p.height - 43, self.t["end"], 20, INK, 1)
        self.txt(
            self.p.width - 50,
            self.p.height - 43,
            "Bl0rryFac3",
            20,
            INK,
            1,
            right=True,
            latin=True,
        )

    def file(self, ext):
        return O / (N[self.k] + ("-ko" if self.ko else "") + "." + ext)



W, H = 944, 536
def card(l, which, k, shot, i, n):
    a = Page(l, which, (W, H))
    t = a.t[k]
    dark, tint, light, hue = HUES[k]
    name = t["name"]
    a.top((a.t["roster"] if which == "all" else a.t["card"]) + "    /    " + name)
    a.rect(26, 73, 275, 438, INK)
    a.rect(26, 73, 275, 6, light)
    special = shot["key"]
    label = t["role"] if i < 0 else a.t["tags"][i]
    title = name if i < 0 else t["kit"][i]
    if special == "chain":
        label = a.t["combo"]
        title = t["lines"][9]
    if special == "limit":
        title = t["lines"][16]
    a.txt(47, 105, label, 19, light, 1, 239)
    a.txt(46, 151, title, 43, MILK, 2, 235)
    if i >= 2:
        if special == "chain":
            icon(a.p, k, 3, 64, 221, 72)
            icon(a.p, k, 2, 193, 221, 72)
            a.d.line((147, 257, 181, 257), fill=light, width=3)
            a.d.line((171, 248, 181, 257, 171, 266), fill=light, width=3)
        else:
            icon(a.p, k, i, 45, 218, 72)
    elif i == 1 and k == "sm" and n >= 3:
        pips(a.p, min(n - 2, 3), 48, 230, 8)
    else:
        hero(a.p, k, (47, 209, 94, 97))
    a.rect(47, 320, 231, 1, "#665563")
    a.para(46, 346, t["lines"][n], 231, 110, 24, MILK)
    if special == "detail":
        a.txt(47, 469, a.t["half"], 17, light, 1, 232)
    elif special == "chain":
        a.txt(47, 468, t["kit"][3] + "   /   " + t["kit"][2], 17, light, 1, 233)
    elif i >= 2:
        a.txt(47, 469, a.cooldown(k, i), 18, light, 1, 232)
    else:
        pattern(a.d, k, 48, 468, 128, light)
    return a.p
