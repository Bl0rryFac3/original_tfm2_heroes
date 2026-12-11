"""Render the Original TFM2 Heroes editorial layout from editable cut data."""
import argparse
from functools import lru_cache
import json
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = Path(__file__).resolve().parent
MEDIA = ROOT / "media"
VERSION = "v1.2.1"
PAPER = "#f2ede4"
INK = "#25202c"
INK_SOFT = "#51455c"
RULE = "#c9bfb0"
VIOLET = "#674586"
LILAC = "#e4d8ec"
DARK = "#211a28"
CREAM = "#faf5ec"
MUTED = "#d6c6dd"
FONTS = {
    "display": "InstrumentSerif-Regular.ttf",
    "body": "Barlow-Regular.ttf",
    "label": "Barlow-SemiBold.ttf",
    "ko": "Maiden-Korean.otf",
    "display_ko": "NotoSerifKR-Showcase.otf",
    "body_ko": "NotoSansKR-Showcase.otf",
    "label_ko": "NotoSansKR-Showcase-Bold.otf",
}
KOREAN = json.loads((ROOT / "ko.json").read_text(encoding="utf-8"))
CHAPTERS = {
    "float": ("Movement", "Float", "Maiden floats into range, her hanbok and hair trailing behind."),
    "attack": ("Basic attack", "Sleeve swipe", "Her basic attacks deal magic damage."),
    "passive": ("Passive", "Resentment", "Champion deaths grant magic power and attack speed. Each lit pip marks a stack."),
    "six": ("Passive", "Resentment", "All six pips are lit. Maiden has reached the stack cap."),
    "blink": ("Skill 1", "Presence Behind", "Maiden appears behind the farthest eligible enemy champion and Fears them for one second."),
    "touch": ("Skill 2", "Ghostly Touch", "Watch Maiden’s green HP bar as she heals from the hit."),
    "ride": ("Ultimate", "Possession", "Watch Maiden’s white hanbok and violet tether follow the host."),
    "refund": ("Ultimate", "Takedown refund", "A kill or assist on the host refunds 90% of the remaining cooldown."),
}
ABILITIES = (
    ("attack", "Sleeve swipe", "A melee basic attack that deals magic damage."),
    ("passive", "Resentment", "Champion deaths grant magic power and attack speed, up to six stacks."),
    ("blink", "Presence Behind", "Blinks behind the farthest eligible enemy champion. Fears them for 1s."),
    ("touch", "Ghostly Touch", "Deals magic damage and heals Maiden based on the HP the target loses."),
)
FPS = 12
GIF_WIDTH = 992
ICONS = {"blink": "skill.png", "touch": "skill2.png", "ride": "ult.png"}


@lru_cache
def font(role, size):
    return ImageFont.truetype(str(ROOT / "fonts" / FONTS[role]), size)


def local(locale, key, english):
    return KOREAN[key] if locale == "ko" else english


def text_font(text, role, size):
    if role != "ko" and any("\uac00" <= char <= "\ud7a3" for char in text):
        role += "_ko"
    return font(role, size)


def write(draw, xy, text, role, size, fill=INK):
    draw.text(xy, text, fill=fill, font=text_font(text, role, size))


def write_right(draw, right, y, text, role, size, fill=INK):
    width = draw.textlength(text, font=text_font(text, role, size))
    write(draw, (round(right - width), y), text, role, size, fill)


def wrapped(draw, xy, text, width, size, fill=INK_SOFT, line_height=None):
    x, y = xy
    line = ""
    f = text_font(text, "body", size)
    for word in text.split():
        trial = f"{line} {word}".strip()
        if line and draw.textlength(trial, font=f) > width:
            write(draw, (x, y), line, "body", size, fill)
            y += line_height or int(size * 1.23)
            line = word
        else:
            line = trial
    if line:
        write(draw, (x, y), line, "body", size, fill)
        return y + (line_height or int(size * 1.23))
    return y


def brand():
    """An open violet seal encloses a pale four-point spark."""
    im = Image.new("RGBA", (432, 96))
    d = ImageDraw.Draw(im)
    d.polygon([(42, 6), (69, 17), (79, 44), (68, 71), (42, 83),
               (15, 71), (5, 44), (15, 17)], fill=VIOLET)
    d.polygon([(42, 19), (60, 26), (66, 44), (60, 61), (42, 70),
               (24, 61), (18, 44), (24, 26)], fill="#332139")
    d.polygon([(42, 22), (47, 39), (64, 44), (47, 49),
               (42, 66), (37, 49), (20, 44), (37, 39)], fill=CREAM)
    d.rectangle((64, 15, 79, 28), fill=VIOLET)
    d.rectangle((72, 9, 79, 17), fill=CREAM)
    write(d, (104, 5), "ORIGINAL", "label", 30)
    write(d, (104, 39), "TFM2 HEROES", "label", 32)
    return im.crop(im.getbbox())


def logo(canvas, x, y, width):
    im = brand()
    im = im.resize((width, round(im.height * width / im.width)), Image.Resampling.LANCZOS)
    canvas.paste(im, (x, y), im)


@lru_cache
def sprite():
    cell = Image.open(MEDIA / "maiden-idle.png").convert("RGBA").crop((0, 0, 72, 72))
    return cell.crop(cell.getbbox())


def place_sprite(canvas, center, scale):
    figure = sprite().resize((sprite().width * scale, sprite().height * scale), Image.Resampling.NEAREST)
    x, y = center
    canvas.paste(figure, (x - figure.width // 2, y - figure.height // 2), figure)


def photo(canvas, source, rect, crop=None):
    image = Image.open(source).convert("RGB") if isinstance(source, Path) else source
    if crop:
        image = image.crop(crop)
    x, y, w, h = rect
    canvas.paste(ImageOps.fit(image, (w, h), Image.Resampling.LANCZOS), (x, y))


@lru_cache
def icon_image(key, size):
    icon = Image.open(MEDIA / ICONS[key]).convert("RGBA")
    return ImageOps.contain(icon, (size, size), Image.Resampling.NEAREST)


def skill_icon(canvas, key, x, y, size):
    if key in ICONS:
        icon = icon_image(key, size)
        canvas.paste(icon, (x, y), icon)


def title(draw, x, y, size, locale, fill=INK):
    write(draw, (x, y), local(locale, "hero", "Maiden Ghost"), "display", size, fill)


def stills(out, locale):
    ko = locale == "ko"
    suffix = "-ko" if ko else ""
    labels = local(locale, "labels", ("BASIC ATTACK", "PASSIVE", "SKILL 1", "SKILL 2"))
    game = local(locale, "game", "TEAMFIGHT MANAGER 2   /   0.8.0")
    poster = Image.new("RGB", (1440, 1040), PAPER)
    d = ImageDraw.Draw(poster)
    logo(poster, 60, 34, 186)
    header = local(locale, "showcase_header", "HERO SHOWCASE   /   {version}")
    write_right(d, 1380, 48, header.format(version=VERSION), "label", 23, VIOLET)
    d.line((60, 112, 1380, 112), fill=RULE, width=2)
    d.rectangle((60, 146, 491, 591), fill=LILAC)
    write(d, (85, 172), local(locale, "role", "MELEE MAGIC ASSASSIN"), "label", 20, VIOLET)
    if ko:
        title(d, 82, 216, 83, locale)
        write(d, (89, 339), KOREAN["subtitle"], "body", 24, INK_SOFT)
    else:
        write(d, (84, 195), "Maiden", "display", 101)
        write(d, (84, 281), "Ghost", "display", 101)
        write(d, (89, 414), "Cheonyeo Gwishin", "body", 25, INK_SOFT)
        write(d, (89, 449), "처녀귀신", "ko", 26, INK_SOFT)
    place_sprite(poster, (376, 467), 5)
    photo(poster, MEDIA / "hold.png", (519, 146, 861, 397))
    d.rectangle((519, 543, 1379, 590), fill=DARK)
    write(d, (539, 554), local(locale, "possession", "POSSESSION"), "label", 20, "#cbb4e9")
    shot = local(locale, "possession_shot", "Maiden stays attached as the host moves.")
    write(d, (625 if ko else 707, 552), shot, "body", 23, CREAM)
    for j, (key, name, info) in enumerate(ABILITIES):
        x = 60 if j % 2 == 0 else 348
        y = 623 if j < 2 else 805
        if ko:
            name, info = KOREAN["abilities"][j]
        d.line((x, y, x + 258, y), fill=RULE, width=2)
        skill_icon(poster, key, x + 224, y + 10, 31)
        write(d, (x, y + 13), labels[j], "label", 16, VIOLET)
        write(d, (x, y + 38), name, "display", 30 if ko else 36)
        wrapped(d, (x, y + 81), info, 246, 19 if ko else 22, line_height=26 if ko else None)
    d.rectangle((638, 624, 1380, 977), fill=DARK)
    write(d, (666, 646), local(locale, "ultimate_label", "ULTIMATE"), "label", 17, "#cbb4e9")
    skill_icon(poster, "ride", 1302, 647, 48)
    title_ult = local(locale, "possession", "Possession")
    write(d, (665, 671), title_ult, "display", 56, CREAM)
    write(d, (1054, 696), local(locale, "cooldown", "20s BASE COOLDOWN"), "label", 20, "#cbb4e9")
    rows = local(locale, "possession_rows", [
        "Attaches for up to 10s. Steers the host for the first 3s.",
        "Deals 1% of the host’s max HP as magic damage each second.",
        "One physical strike on a host ally for 50% of the host’s Attack.",
        "A warning precedes one 1s Fear on a nearby host teammate.",
        "A kill or assist on the host refunds 90% of the remaining cooldown.",
    ])
    y = 746
    for row in rows:
        d.rectangle((667, y + 11, 672, y + 16), fill="#b996d6")
        text_end = wrapped(d, (685, y), row, 653, 19 if ko else 22, CREAM, line_height=25)
        y = max(y + 41, text_end + 9)
    write(d, (60, 1000), game, "label", 16, INK_SOFT)
    poster.save(out / f"Maiden-Ghost-Showcase{suffix}.png")

    collection = Image.new("RGB", (1440, 860), PAPER)
    d = ImageDraw.Draw(collection)
    logo(collection, 60, 32, 185)
    header = local(locale, "collection_header", "ROSTER   /   {version}")
    write_right(d, 1380, 46, header.format(version=VERSION), "label", 23, VIOLET)
    d.line((60, 110, 1380, 110), fill=RULE, width=2)
    write(d, (58, 118), local(locale, "collection_title", "Original Heroes"), "display", 86 if ko else 112)
    write(d, (972, 187), "01", "display", 73, VIOLET)
    write(d, (1051, 211), local(locale, "hero", "MAIDEN GHOST"), "label", 28)
    d.rectangle((60, 290, 574, 785), fill=DARK)
    write(d, (88, 315), local(locale, "role", "MELEE MAGIC ASSASSIN"), "label", 19, "#cbb4e9")
    place_sprite(collection, (317, 509), 6)
    title(d, 88, 650, 66 if ko else 80, locale, CREAM)
    write(d, (91, 743), local(locale, "subtitle", "Cheonyeo Gwishin"), "body", 25, MUTED)
    if not ko:
        write(d, (373, 743), "처녀귀신", "ko", 22, MUTED)
    photo(collection, MEDIA / "hold.png", (602, 290, 778, 428))
    d.rectangle((602, 718, 1379, 784), fill=LILAC)
    write(d, (626, 737), local(locale, "sig_ability", "SIGNATURE ABILITY"), "label", 18, VIOLET)
    write(d, (747 if ko else 824, 726), title_ult, "display", 36 if ko else 43)
    write(d, (60, 812), game, "label", 16, INK_SOFT)
    collection.save(out / f"Original-TFM2-Heroes-Collection{suffix}.png")
    brand().save(out / "Original-TFM2-Heroes-Logo.png")


def camera_crop(clip, seconds):
    track = clip.get("camera")
    if not track:
        return clip["crop"]
    offset_x, offset_y = track[0][1:]
    for a, b in zip(track, track[1:]):
        if seconds <= b[0]:
            fraction = max(0, (seconds - a[0]) / (b[0] - a[0]))
            offset_x = a[1] + (b[1] - a[1]) * fraction
            offset_y = a[2] + (b[2] - a[2]) * fraction
            break
        offset_x, offset_y = b[1:]
    w, h = clip["view"]
    x = min(1280 - w, max(0, round(offset_x - w / 2)))
    y = min(680 - h, max(32, round(offset_y - h / 2)))
    return x, y, x + w, y + h


def serve_frame(source, clip, seconds, locale, *, collection=False):
    crop = camera_crop(clip, seconds)
    ko = locale == "ko"
    label, heading, body = local(locale, "chapters", CHAPTERS)[clip["key"]]
    if collection:
        canvas = Image.new("RGB", (1120, 630), PAPER)
        d = ImageDraw.Draw(canvas)
        logo(canvas, 36, 24, 142)
        d.line((36, 75, 1084, 75), fill=RULE)
        write(d, (37, 88), local(locale, "collection_title", "Original Heroes"), "display", 54 if ko else 64)
        header = local(locale, "collection_header", "ROSTER  /  {version}")
        write_right(d, 1084, 103, header.format(version=VERSION), "label", 20, VIOLET)
        d.rectangle((37, 175, 370, 590), fill=DARK)
        write(d, (57, 197), "01   /   " + local(locale, "hero", "MAIDEN GHOST"), "label", 18, "#cbb4e9")
        place_sprite(canvas, (207, 349), 4)
        title(d, 57, 471, 48 if ko else 52, locale, CREAM)
        write(d, (58, 537), local(locale, "subtitle", "Cheonyeo Gwishin"), "body", 23, MUTED)
        photo(canvas, source, (392, 175, 692, 370), crop)
        d.rectangle((392, 545, 1083, 589), fill=LILAC)
        write(d, (410, 553), heading, "label", 23, VIOLET)
        return canvas
    canvas = Image.new("RGB", (1120, 670), PAPER)
    d = ImageDraw.Draw(canvas)
    logo(canvas, 36, 22, 142)
    header = local(locale, "hero", "MAIDEN GHOST")
    write_right(d, 1084, 35, f"{header}   /   {VERSION}", "label", 18, VIOLET)
    d.line((36, 75, 1084, 75), fill=RULE)
    photo(canvas, source, (36, 96, 736, 533), crop)
    d.rectangle((792, 96, 1083, 628), fill=DARK)
    write(d, (815, 121), label.upper(), "label", 18, "#d6b9ec")
    skill_icon(canvas, clip["key"], 1020, 114, 37)
    parts = heading.split()
    if ko:
        width = d.textlength(heading, font=text_font(heading, "display", 36))
        size = 36 if width <= 245 else int(36 * 245 / width)
        write(d, (815, 158), heading, "display", size, CREAM)
        text_start = 218
    elif len(heading) > 14 and len(parts) > 1:
        write(d, (815, 153), " ".join(parts[:-1]), "display", 51, CREAM)
        write(d, (815, 203), parts[-1], "display", 51, CREAM)
        text_start = 268
    else:
        write(d, (815, 153), heading, "display", 50, CREAM)
        text_start = 218
    wrapped(d, (815, text_start), body, 241, 22 if ko else 23, MUTED, line_height=30 if ko else None)
    if cues := clip.get("cues"):
        for row, (timestamp, cue) in enumerate(cues):
            if ko:
                cue = KOREAN["possession_cues"][cue]
            active = seconds >= timestamp and (row == len(cues) - 1 or seconds < cues[row + 1][0])
            y = 340 + row * 46
            if active:
                d.rectangle((815, y - 3, 1059, y + 30), fill="#463253")
            write(d, (828, y), cue, "label", 18, CREAM if active else MUTED)
    else:
        place_sprite(canvas, (945, 498), 4)
    write(d, (36, 642), local(locale, "game", "TEAMFIGHT MANAGER 2   /   0.8.0"), "label", 15, INK_SOFT)
    return canvas


def closing_frame(collection, locale):
    height = 630 if collection else 670
    canvas = Image.new("RGB", (1120, height), PAPER)
    d = ImageDraw.Draw(canvas)
    logo(canvas, 36, 22, 142)
    d.line((36, 75, 1084, 75), fill=RULE)
    d.rectangle((36, 96, 1083, height - 42), fill=DARK)
    d.rectangle((805, 96, 1083, height - 42), fill=LILAC)
    place_sprite(canvas, (942, height // 2 + 20), 6)
    title(d, 69, 207, 104 if locale == "ko" else 113, locale, CREAM)
    write(d, (75, 353), local(locale, "subtitle", "Cheonyeo Gwishin"), "body", 34, MUTED)
    write(d, (76, 406), f"Original TFM2 Heroes {VERSION}", "label", 23, MUTED)
    return canvas


def frames(clip):
    src = MEDIA / clip["file"]
    w, h = 1280, 720
    command = ["ffmpeg", "-v", "error", "-ss", str(clip.get("start", 0)),
               "-i", str(src), "-t", str(clip["duration"]), "-filter_threads", "1", "-vf",
               f"fps={FPS},scale={w}:{h}:flags=lanczos", "-threads", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
    with subprocess.Popen(command, stdout=subprocess.PIPE) as pipe:
        while data := pipe.stdout.read(w*h*3):
            if len(data) != w*h*3:
                break
            yield Image.frombytes("RGB", (w, h), data)
        if pipe.wait():
            raise RuntimeError(f"Could not decode {src}")


def gif(out, clips, locale, collection=False):
    name = "Original-TFM2-Heroes-Collection" if collection else "Maiden-Ghost-Showcase"
    if locale == "ko":
        name += "-ko"
    interim = out / (name + ".tmp.mp4")
    height = 630 if collection else 670
    cmd = ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pixel_format", "rgb24",
           "-video_size", f"1120x{height}", "-framerate", str(FPS), "-i", "-",
           "-c:v", "libx264", "-crf", "14", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-threads", "3", str(interim)]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as pipe:
        opening = None
        for clip in clips:
            for index, frame in enumerate(frames(clip)):
                layout = serve_frame(frame, clip, index / FPS, locale, collection=collection)
                if opening is None:
                    opening = layout
                pipe.stdin.write(layout.tobytes())
        closing = closing_frame(collection, locale)
        for _ in range(FPS + FPS // 2):
            pipe.stdin.write(closing.tobytes())
        if opening is not None:
            for i in range(1, 6):
                pipe.stdin.write(Image.blend(closing, opening, i / 6).tobytes())
        pipe.stdin.close()
        if pipe.wait():
            raise RuntimeError("Failed to encode the frame sequence")
    palette = (f"[0:v]scale={GIF_WIDTH}:-2:flags=lanczos,split[p][v];"
               "[p]palettegen=max_colors=112:stats_mode=diff[pal];"
               "[v][pal]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-filter_complex_threads", "2", "-i", str(interim),
                    "-filter_complex", palette, "-loop", "0", str(out/(name+".gif"))], check=True)
    interim.unlink()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=ROOT / "exports")
    parser.add_argument("--stills-only", action="store_true")
    parser.add_argument("--locale", choices=("en", "ko", "both"), default="both")
    options = parser.parse_args()
    options.output.mkdir(parents=True, exist_ok=True)
    cuts = json.loads((ROOT / "cuts.json").read_text(encoding="utf-8"))
    locales = ("en", "ko") if options.locale == "both" else (options.locale,)
    for locale in locales:
        stills(options.output, locale)
        if not options.stills_only:
            gif(options.output, cuts["showcase"], locale)
            gif(options.output, cuts["collection"], locale, collection=True)


if __name__ == "__main__":
    main()
