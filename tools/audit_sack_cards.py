"""Check all five Sack Man cards in all shipped languages against v1.3 values."""

import json, re
from pathlib import Path
from collections import Counter

root = Path(__file__).resolve().parents[1] / "original_tfm2_heroes"
data = json.loads((root / "text/champion.i18n").read_text(encoding="utf-8"))
assert set(data) == set("en ko ja zh-hans zh-hant fr ru vi".split())
expected = {
    "attack": [100],
    "passive": [50, 1.5, 5, 5, 3, 20, 0.6],
    "skill": [45, 70, 12, 20],
    "skill2": [55, 80, 30, 1.25],
    "ult": [5, 24, 80, 80, 2, 0.75, 19],
}
champ = "original_mangtae_harabeoji"
for locale, table in data.items():
    desc = table["description"][champ]
    names = table["skill_name"][champ]
    assert desc["name"] and desc["name"] == {
        "en": "Sack Man",
        "ko": "망태 할아버지",
    }.get(locale, desc["name"])
    assert set(desc) == set(expected) | {"name"} and len(set(names.values())) == 5
    sizes = []
    for k, vals in expected.items():
        text = desc[k]
        name = names["skill1" if k == "skill" else k]
        assert name and text.startswith("<#5ad0e6ff>" + name + "<>"), (locale, k, name)
        stripped = re.sub(r"<#(?:5ad0e6ff|a994f7ff)>([^<>]+)<>", r"\1", text)
        assert not set("<>�").intersection(stripped) and "<#a994f7ff>" in text, (
            locale,
            k,
        )
        quantities = Counter(
            map(float, re.findall(r"\d+(?:\.\d+)?", stripped.replace(",", ".")))
        )
        if k == "passive":
            quantities.pop(1, None)  # one stack / once, written as digits in KO and JA
        assert quantities == Counter(vals), (locale, k, quantities)
        sizes.append(len(stripped))
    print(locale, desc["name"], sizes)
