"""Check the Windows candidate’s champion data, asset bindings, and localization."""

import json
import math
from pathlib import Path
import wave

from PIL import Image

root = Path(__file__).resolve().parents[1] / "original_tfm2_heroes"


def read(path):
    return json.loads(path.read_text())


def asset(key):
    return root / key.removeprefix("asset/original_tfm2_heroes/")


champions = [read(path) for path in (root / "champion").glob("*.data_champion")]
languages = read(root / "text/champion.i18n")
assert set(languages) == {"en", "ko", "ja", "zh-hans", "zh-hant", "vi", "ru", "fr"}
for locale, expected in (("en", "Sack Man"), ("ko", "망태 할아버지")):
    name = languages[locale]["description"]["original_mangtae_harabeoji"]["name"]
    assert name == expected, (locale, name)
for champion in champions:
    cid = champion["id"]
    for ref in champion["skill_icons"]:
        with Image.open(asset(ref).with_suffix(".png")) as icon:
            assert icon.mode == "RGBA" and icon.size == (24, 24), ref
            assert icon.getchannel("A").getextrema() == (0, 255), ref
    for track in champion["view_effects"] + champion["view_buffs"]:
        assert track["tag"] in read(Path(str(asset(track["anim"])) + "#anim.fanim"))["anims"]
    body = read(Path(str(asset(champion["sprite"])) + "#anim.fanim"))["anims"]
    for slot in ("attack", "skill", "skill2", "ult"):
        action = champion[slot]
        frames = body[action["action_name"]]["frames"]
        assert 0 < action["start_timing"] < action["duration"], (cid, slot)
        assert math.isclose(sum(f["duration"] for f in frames) * 60, action["duration"]), (cid, slot)
    for locale, lang in languages.items():
        tips = lang["description"][cid]
        assert set(tips) == {"name", "attack", "skill", "skill2", "ult"} | ({"passive"} if "passive" in champion else set())
        assert all(x and x.count("<#") == x.count("<>") for x in tips.values()), (locale, cid)
        assert set(lang["skill_name"][cid]) == {"attack", "skill1", "skill2", "ult"} | ({"passive"} if "passive" in champion else set())

for animation_path in root.rglob("*.fanim"):
    with Image.open(str(animation_path).replace("#anim.fanim", "#sheet.png")) as sheet:
        width, height = sheet.size
    for animation in read(animation_path)["anims"].values():
        for frame in animation["frames"]:
            rect = frame["data"]
            assert frame["duration"] > 0
            assert 0 <= rect["x"] <= width - rect["w"] and 0 <= rect["y"] <= height - rect["h"]

mapping = read(root / "mod.override_info")
for path in (root / "sound/sfx").glob("*.sound_info"):
    for play in read(path)["plays"]:
        name = play["clip"]
        for key in (path.stem, name):
            assert mapping["asset/base/sound/sfx/" + key]["remapping"].endswith("/" + key)
        with wave.open(str(path.parent / (name + ".wav"))) as audio:
            assert (audio.getnchannels(), audio.getsampwidth(), audio.getframerate()) == (1, 2, 22050)
            assert 0 < audio.getnframes() < (30870 if name.startswith(("bm_voice","xe_voice","bi_voice","gm_voice")) else 22050)
assert (root / "original_tfm2_heroes.dll").read_bytes()[:2] == b"MZ"
print(f"Passed for {len(champions)} champions: timings, animation bounds, icons, eight locale cards, and audio.")
