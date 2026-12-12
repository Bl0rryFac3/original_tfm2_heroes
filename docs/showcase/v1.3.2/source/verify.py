"""Validate the two editions, icons, glyph coverage and loop seams."""

from fontTools.ttLib import TTFont
from PIL import Image, ImageChops, ImageStat
import json
from pathlib import Path
from render import O, R, N

for language in ["en", "ko"]:
    text = (R / (language + ".json")).read_text()
    t = json.loads(text)
    assert t["sm"]["name"] == {"en": "Sack Man", "ko": "망태 할아버지"}[language]
    if language == "ko":
        for f in R.glob("fonts/KR-*.otf"):
            chars = TTFont(f).getBestCmap()
            missing = {c for c in text if ord(c) > 127 and ord(c) not in chars}
            assert not missing, (f, missing)
for k, base in N.items():
    editions = []
    for suffix in ["", "-ko"]:
        path = O / (base + suffix)
        a = Image.open(str(path) + ".png")
        a.load()
        assert a.width == 1440
        gif = Path(str(path) + ".gif")
        assert gif.stat().st_size < 10 * 1024 * 1024
        v = Image.open(gif)
        a0 = v.convert("RGB")
        assert v.info["loop"] == 0
        total = 0
        for i in range(v.n_frames):
            v.seek(i)
            v.load()
            total += v.info["duration"]
        diff = ImageStat.Stat(ImageChops.difference(a0, v.convert("RGB"))).mean
        assert max(diff) < 1.0, (base, diff)
        print(path.name, v.size, total, "ms", gif.stat().st_size, "bytes", max(diff))
        editions.append(total)
    assert editions[0] == editions[1]
for icon in R.glob("icons/*.png"):
    assert Image.open(icon).size == (24, 24)
    target = R.parents[3] / "original_tfm2_heroes/icons" / icon.name
    if (
        target.exists()
        and (target.parent.parent / "mod.mod_info").read_text().find('"1.3.2"') >= 0
    ):
        assert target.read_bytes() == icon.read_bytes()
print("PASS")
