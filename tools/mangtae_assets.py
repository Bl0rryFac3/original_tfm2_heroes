"""Compile the owner’s 72px Mangtae sheets and render the original skill icons."""

import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageOps
from assets import pack

ROOT = Path(__file__).resolve().parents[1]
ART = ROOT / "art/mangtae"
MOD = ROOT / "original_tfm2_heroes"
ID = "original_mangtae_harabeoji"
BASE = "asset/original_tfm2_heroes"
CONTACT = {
    "attack": ("basicattack", [4, 4, 4, 5, 5, 4, 3, 3, 4], 17),
    "skill": ("skill1", [5, 5, 5, 5, 4, 3, 3, 3, 3], 10),
    "skill2": ("skill2", [4] * 9, 16),
    "ult": ("ultcapture", [6, 6, 6, 4, 4, 4, 3, 3, 4], 18),
}
EFFECTS = {
    "swing_hit": ("sackswing", 12, 0.49, False, 4),
    "snatch_hit": ("basketsnatch", 16, 57 / 72, True, 5),
    "rattle_hit": ("basketrattle", 17, 56 / 72, True, 4),
    "burden_gain": ("cryingburden", 21, 62 / 72, True, 5),
    "capture_hit": ("ultcapture", 22, 49 / 72, False, 4),
    "release_hit": ("ultrelease", 24, 51 / 72, False, 4),
    "fear_hit": ("cryingburden", 28, 58 / 72, True, 5),
}


def write(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")


def frames(name):
    with Image.open(ART / f"{name}.png") as source:
        assert source.mode == "RGBA" and not any(n % 72 for n in source.size), name
        cells = [source.crop((x, y, x + 72, y + 72))
                 for y in range(0, source.height, 72) for x in range(0, source.width, 72)]
    while cells and cells[-1].getbbox() is None:
        cells.pop()
    assert cells and all(cell.getbbox() for cell in cells), name
    return cells


def body():
    tracks = {key: (frames(f"mangtae-{src}"), ticks) for key, (src, ticks, _) in CONTACT.items()}
    for key, src, ticks in (
        ("idle", "idle", 66), ("run", "walk", 52), ("hit", "hit", 18),
        ("dead", "death", 54), ("carry", "ultcarry", 54), ("release", "ultrelease", 24),
    ):
        samples = frames(f"mangtae-{src}")
        tracks[key] = (samples, [ticks / len(samples)] * len(samples))
    name = MOD / "sprite/mangtae"
    pack(name, {key: (cells, sum(ticks)) for key, (cells, ticks) in tracks.items()}, 57 / 72)
    manifest = Path(f"{name}#anim.fanim")
    data = json.loads(manifest.read_text())
    for tag, (_, ticks) in tracks.items():
        for cell, tick in zip(data["anims"][tag]["frames"], ticks, strict=True):
            cell["duration"] = tick / 60
    write(manifest, data)


def icon(kind):
    """Each character is one pixel. Preserve transparent gaps at native size."""
    from PIL import ImageColor
    ui = ART / "ui"
    palette = {key: ImageColor.getcolor(value, "RGBA")
               for key, value in json.loads((ui / "palette.json").read_text()).items()}
    design = {"skill": "snatch", "skill2": "rattle", "ult": "sack"}[kind]
    rows = (ui / (design + ".pix")).read_text().splitlines()
    assert len(rows) == 24 and all(len(row) == 24 for row in rows), design
    im = Image.new("RGBA", (24, 24))
    im.putdata([palette[c] for row in rows for c in row])
    return im


def bind_champion():
    view_effects = [
        dict(type="Animation", name=f"mt_{key}", anim=f"{BASE}/effects/mt_{key}",
             tag="play", z=layer, is_follow=follow)
        for key, (_, _, _, follow, layer) in EFFECTS.items()
    ]
    for key in ("snatch_hit", "rattle_hit"):
        view_effects.append(dict(type="Animation", name=f"mt_{key}_left",
                                 anim=f"{BASE}/effects/mt_{key}_left", tag="play", z=4, is_follow=True))
    view_effects.append(dict(type="Animation", name="mt_parked", anim=f"{BASE}/effects/mt_parked",
                             tag="play", z=5, is_follow=False))
    view_buffs = [
        dict(type="Animated", name=f"mt_{key}", anim=f"{BASE}/effects/mt_{key}", tag="play", z=5)
        for key in ("burden_1", "burden_2", "burden_3", "carrying")
    ]
    stats = dict(hp=1080, attack=78, magic_power=0, defence=36, magic_resistance=27,
                 move_speed=965, hp_regen=0, stack=0, crit_chance=0)
    growth = dict(hp=110, attack=6, magic_power=0, defence=8, magic_resistance=5,
                  move_speed=8, hp_regen=0, stack=0, crit_chance=0)
    champ = dict(id=ID, category="Tank", tags=["AD", "Melee"], stat=stats, growth=growth,
                 sprite=f"{BASE}/sprite/mangtae", anim_prefix="",
                 passive={"passive_ref": "original_tfm2_heroes:mt_burden"},
                 view_effects=view_effects, view_buffs=view_buffs)
    for tag, native, interval, reach, selection in (
        ("attack", "swing", 72, 22000, "Enemy"),
        ("skill", "snatch", 480, 38000, "EnemyChampion"),
        ("skill2", "rattle", 420, 38000, "EnemyWithoutTower"),
        ("ult", "capture", 1140, 40000, "EnemyChampion"),
    ):
        _, duration, contact = CONTACT[tag]
        champ[tag] = dict(action_name=tag, duration=sum(duration), start_timing=contact,
                          cooltime=interval, range=reach, casting_type="Targeting", casting_target=selection,
                          cancelable=False, can_use_with_move=False,
                          attack_type="BaseAttack" if tag == "attack" else "Skill",
                          effect=dict(type="Native", effect_ref=f"original_tfm2_heroes:mt_{native}"),
                          description=f"#asset/base/text/champion?description.{ID}.{tag}")
    champ["skill_icons"] = [f"{BASE}/icons/mt_{key}" for key in ("skill", "skill2", "ult")]
    write(MOD / f"champion/{ID}.data_champion", champ)
    path = MOD / "style/champion_view.champion_view"
    style = json.loads(path.read_text())
    style["entries"][ID] = dict(face=dict(x=11, y=-37), center=dict(x=0, y=-17), banpick_center=dict(x=0, y=-12))
    write(path, style)


if __name__ == "__main__":
    body()
    for key, (source, ticks, anchor, _, _) in EFFECTS.items():
        cells = frames(f"{source}-vfx")
        pack(MOD / f"effects/mt_{key}", {"play": (cells, ticks)}, anchor)
        if key in ("snatch_hit", "rattle_hit"):
            pack(MOD / f"effects/mt_{key}_left", {"play": ([ImageOps.mirror(im) for im in cells], ticks)}, anchor)
    for count in range(1, 4):
        mark = Image.new("RGBA", (72, 72))
        draw = ImageDraw.Draw(mark)
        for i in range(3):
            x = 25 + i * 8
            draw.polygon(((x, 5), (x + 3, 8), (x, 11), (x - 3, 8)),
                         fill="#f4c46d" if i < count else "#372745", outline="#2a1833")
            if i < count:
                draw.point((x, 7), fill="#ffeca6")
        pack(MOD / f"effects/mt_burden_{count}", {"play": ([mark], 60)}, 57 / 72)

    occupied = []
    eyes = frames("ulthold-vfx")
    for source in eyes:
        mark = Image.new("RGBA", (72, 72))
        draw = ImageDraw.Draw(mark)
        draw.ellipse((20, 8, 51, 21), outline="#d189ed", fill="#512e64", width=2)
        draw.arc((24, 10, 47, 20), 0, 180, fill="#be8847", width=2)
        mark.alpha_composite(source.crop((27, 33, 46, 39)), dest=(26, 11))
        occupied.append(mark)
    pack(MOD / "effects/mt_carrying", {"play": (occupied, 54)}, 57 / 72)

    parked = []
    woven = Image.open(ART / "ui" / "stationary.png").convert("RGBA")
    for source in eyes:
        mark = Image.new("RGBA", (72, 72))
        mark.alpha_composite(woven, dest=(24, 32))
        mark.alpha_composite(source.crop((27, 33, 46, 39)), dest=(27, 35))
        parked.append(mark)
    pack(MOD / "effects/mt_parked", {"play": (parked, 18)}, 55 / 72)

    for key in ("skill", "skill2", "ult"):
        icon(key).save(MOD / f"icons/mt_{key}.png")
    bind_champion()
