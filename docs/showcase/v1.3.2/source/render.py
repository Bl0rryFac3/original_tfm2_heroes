"""Print and motion layouts. All match pixels come from the screen recordings."""

from PIL import Image, ImageOps, ImageDraw, ImageFont
import subprocess, json, sys
from functools import lru_cache
from pathlib import Path

R = Path(__file__).resolve().parent
M = R / "media"
O = R.parent
FPS = 12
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
    "ko": ["KR-Sans-Regular.otf", "KR-Sans-Bold.otf", "KR-Serif-Regular.otf"],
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


def hero(dst, k, box):
    p = im(M / ("mangtae-idle.png" if k == "sm" else "maiden-idle.png")).crop(
        (0, 0, 72, 72)
    )
    stamp(dst, p.crop(p.getbbox()), box)


def icon(dst, k, i, x, y, s):
    name = ("mt_" if k == "sm" else "") + ["skill", "skill2", "ult"][i - 2] + ".png"
    stamp(dst, im(R / "icons" / name), (x, y, s, s))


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


class Page:
    def __init__(self, lang, k, size):
        self.l = lang
        self.ko = lang == "ko"
        self.k = k
        self.t = json.loads((R / (lang + ".json")).read_text())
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


def detail(lang, k):
    a = Page(lang, k, (1440, 1280))
    t = a.t[k]
    d = a.d
    dark, tint, light, hue = HUES[k]
    a.top(a.t["card"] + "   /   " + ("02" if k == "sm" else "01"))
    a.rect(50, 102, 606, 389, tint)
    a.txt(82, 144, t["role"], 23, hue, 1)
    a.txt(80, 202, t["name"], 88, INK, 2, 335)
    pattern(d, k, 83, 322, 144, hue)
    a.para(82, 379, t["tagline"], 306, 88, 27, dark)
    hero(a.p, k, (412, 128, 226, 335))
    place_shot(a, k, (674, 102, 716, 326))
    a.rect(674, 428, 716, 63, dark)
    a.txt(699, 449, t["still"], 25, MILK, 1, 665)
    # Four abilities on a shared type grid
    for i, (y, y2) in enumerate(
        (
            [(525, 655), (655, 887), (887, 1048), (1048, 1214)]
            if k == "sm"
            else [(525, 647), (647, 842), (842, 1011), (1011, 1214)]
        )
    ):
        a.rect(50, y, 703, 2, RULE)
        a.txt(52, y + 21, a.t["tags"][i], 19, hue, 1)
        a.txt(233, y + 14, t["kit"][i], 42, INK, 2, 304)
        if i > 1:
            icon(a.p, k, i, 51, y + 54, 72)
            a.txt(746, y + 23, a.cooldown(k, i), 20, hue, 1, 200, True)
        if i == 1 and k == "sm":
            pips(a.p, 3, 626, y + 20, 5)
        a.para(
            175 if i > 1 else 51,
            y + 66,
            t["copy"][i],
            575 if i > 1 else 700,
            y2 - y - 76,
            26,
        )
    a.rect(781, 525, 609, 689, INK)
    a.txt(820, 565, a.t["tags"][4], 22, light, 1)
    a.txt(1349, 565, a.cooldown(k, 4), 22, light, 1, 290, True)
    a.txt(818, 612, t["kit"][4], 69, MILK, 2, 407)
    icon(a.p, k, 4, 1269, 603, 72)
    yy = [711, 864, 1016, 1191] if k == "sm" else [709, 879, 1088, 1196]
    for n, (title, s) in enumerate(t["phases"]):
        y = yy[n]
        a.rect(820, y, 530, 1, "#78616c")
        a.txt(819, y + 13, title, 25, light, 1)
        a.para(820, y + 48, s, 530, yy[n + 1] - y - 58, 25, MILK)
    a.footer()
    a.p.save(a.file("png"), optimize=True)


def place_shot(a, k, box):
    x, y, w, h = box
    pic = im(M / ("carry.png" if k == "sm" else "hold.png"))
    a.p.paste(ImageOps.fit(pic, (w, h), Image.Resampling.NEAREST), (x, y))


def collection(lang):
    a = Page(lang, "all", (1440, 1230))
    a.top(a.t["roster"] + "   /   02")
    a.rect(50, 100, 1340, 2, RULE)
    a.txt(50, 129, a.t["title"], 86, INK, 2)
    for i, k in enumerate(["mg", "sm"]):
        y = 242 + i * 472
        dark, tint, light, hue = HUES[k]
        t = a.t[k]
        a.rect(50, y, 617, 446, tint)
        a.txt(82, y + 36, "0" + str(i + 1) + "    /    " + t["role"], 23, hue, 1)
        a.txt(80, y + 94, t["name"], 76, INK, 2, 328)
        pattern(a.d, k, 82, y + 200, 144, hue)
        for j in range(3):
            icon(a.p, k, j + 2, 79 + j * 84, y + 245, 48)
        hero(a.p, k, (410, y + 18, 240, 290))
        a.rect(82, y + 314, 552, 1, hue)
        a.para(81, y + 335, t["summary"], 553, 95, 26, dark)
        place_shot(a, k, (685, y, 705, 365))
        a.rect(685, y + 365, 705, 81, dark)
        icon(a.p, k, 4, 714, y + 380, 48)
        a.txt(782, y + 388, t["kit"][4], 40, MILK, 2, 337)
        a.txt(1361, y + 397, a.cooldown(k, 4), 22, light, 1, 212, True)
    a.footer()
    a.p.save(a.file("png"), optimize=True)


def camera(shot, sec):
    if "camera" not in shot:
        return shot["crop"]
    track = shot["camera"]
    cx, cy = track[-1][1:]
    for a, b in zip(track, track[1:]):
        if sec <= b[0]:
            r = max(0, (sec - a[0]) / (b[0] - a[0]))
            cx, cy = (a[i] + (b[i] - a[i]) * r for i in (1, 2))
            break
    w, h = shot["view"]
    x = min(1280 - w, max(0, round(cx - w / 2)))
    y = min(680 - h, max(32, round(cy - h / 2)))
    return x, y, x + w, y + h


def movies(shot):
    fn = shot["file"]
    maiden = shot.get("key") in (
        "float",
        "attack",
        "passive",
        "six",
        "blink",
        "touch",
        "ride",
    )
    w, h = (1280, 720) if maiden else shot["size"]
    n = round(shot["duration"] * FPS)
    cmd = [
        "ffmpeg",
        "-loglevel",
        "error",
        "-ss",
        str(shot.get("start", 0)),
        "-i",
        str(M / fn),
        "-filter_threads",
        "1",
        "-vf",
        f"fps={FPS},scale={w}:{h}:flags=lanczos",
        "-frames:v",
        str(n),
        "-threads",
        "1",
        "-pix_fmt",
        "rgb24",
        "-f",
        "rawvideo",
        "-",
    ]
    with subprocess.Popen(cmd, stdout=subprocess.PIPE) as p:
        for i in range(n):
            a = p.stdout.read(w * h * 3)
            if len(a) != w * h * 3:
                if i + 2 < n:
                    raise ValueError((fn, i, n))
                break
            frame = Image.frombytes("RGB", (w, h), a)
            if maiden:
                frame = frame.crop(camera(shot, i / FPS))
            yield i / FPS, frame
        assert p.wait() == 0


MAIDEN = [
    [(0, -1, 0)],
    [(0, 0, 1)],
    [(0, 1, 2)],
    [(0, 1, 3)],
    [(0, 2, 4)],
    [(0, 3, 5)],
    [(0, 4, 6), (0.8, 4, 7), (1.95, 4, 9), (3.76, 4, 8), (7, 4, 10), (10.7, 4, 11)],
]


def timeline(k):
    if k == "sm":
        return json.loads((R / "edit.json").read_text())
    rows = json.loads((M / "cuts.json").read_text())["showcase"]
    for row, cues in zip(rows, MAIDEN):
        row["cues"] = cues
    return rows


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


def cover(lang, which):
    a = Page(lang, which, (W, H))
    allheroes = which == "all"
    k = which
    t = a.t[k] if k != "all" else a.t
    a.top(a.t["roster"] if allheroes else a.t["card"])
    a.rect(26, 73, 892, 438, INK)
    a.txt(68, 131, a.t["end"], 22, "#dcc2f0", 1)
    a.txt(64, 222, t["title" if allheroes else "name"], 94, MILK, 2, 465)
    pattern(
        a.d,
        "mg" if allheroes else k,
        69,
        350,
        192,
        "#d7bbe8" if k != "sm" else "#ffce78",
    )
    a.txt(
        69,
        421,
        (a.t["mg"]["name"] + "    /    " + a.t["sm"]["name"])
        if allheroes
        else t["role"],
        25,
        MILK,
        1,
        416,
    )
    if allheroes:
        hero(a.p, "mg", (510, 115, 165, 348))
        hero(a.p, "sm", (673, 115, 220, 348))
    else:
        hero(a.p, k, (538, 110, 345, 363))
    return a.p


def film(lang, which):
    front = cover(lang, which)
    for _ in range(11):
        yield front
    for k in ["mg", "sm"] if which == "all" else [which]:
        for shot in timeline(k):
            key = shot["key"]
            if which == "all" and key not in ["float", "ride", "carry", "walk"]:
                continue
            if which == "all" and key == "walk":
                shot["duration"] = 2.84
            cache = {}
            for sec, pic in movies(shot):
                _, i, n = max(x for x in shot["cues"] if x[0] <= sec)
                if (i, n) not in cache:
                    cache[i, n] = card(lang, which, k, shot, i, n)
                p = cache[i, n].copy()
                # Keep the image area clear of added graphics. Reframe only for the three pips.
                if key == "walk":
                    if i == 1:
                        pic = pic.crop((84, 51, 380, 265))
                    elif i == 2:
                        pic = pic.crop((56, 10, 416, 271))
                    elif i == 0:
                        pic = pic.crop((75, 39, 389, 267))
                if key == "detail":
                    pic = pic.crop((24, 36, 333, 260))
                if key == "detail":
                    # Isolated attack and wave artwork on the label panel, never added to match pixels.
                    for sheet, cell, ox in [
                        ("mangtae-skill2", min(8, max(0, int((sec - 0.83) * 15))), 114),
                        (
                            "basketrattle-vfx",
                            min(7, max(0, int((sec - 1.035) * 22))),
                            154,
                        ),
                    ]:
                        if sheet.startswith("basket") and not 1.035 <= sec <= 1.4:
                            continue
                        cx = 72 * (cell % 3)
                        cy = 72 * (cell // 3)
                        art = (
                            im(M / (sheet + ".png"))
                            .crop((cx, cy, cx + 72, cy + 72))
                            .resize((144, 144), Image.Resampling.NEAREST)
                        )
                        p.paste(art, (ox, 184), art)
                p.paste(
                    ImageOps.fit(pic, (605, 438), Image.Resampling.NEAREST), (313, 73)
                )
                for _ in range(shot.get("slow", 1)):
                    yield p
    for _ in range(7):
        yield front


def savegif(l, k):
    outfile = Page(l, k, (W, H)).file("gif")
    graph = "split[u][v];[u]palettegen=stats_mode=full[m];[v][m]paletteuse=dither=none:diff_mode=rectangle"
    if k != "sm":
        graph = "fps=10,scale=784:-2:flags=area," + graph.replace(
            "stats_mode=full", "stats_mode=full:max_colors=128"
        )
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        f"{W}x{H}",
        "-r",
        str(FPS),
        "-i",
        "-",
        "-filter_complex_threads",
        "2",
        "-filter_complex",
        graph,
        "-loop",
        "0",
        str(outfile),
    ]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as pipe:
        for p in film(l, k):
            pipe.stdin.write(p.tobytes())
        pipe.stdin.close()
        assert pipe.wait() == 0
    if k != "sm":
        subprocess.run(
            ["gifsicle", "--batch", "-O2", "--lossy=25", str(outfile)], check=True
        )
    print(outfile.name, outfile.stat().st_size, flush=True)


if __name__ == "__main__":
    for l in ["en", "ko"]:
        for k in ["sm", "mg", "all"]:
            if "gif" not in sys.argv:
                if k == "all":
                    collection(l)
                else:
                    detail(l, k)
            if "png" not in sys.argv:
                savegif(l, k)
