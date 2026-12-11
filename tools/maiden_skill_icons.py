"""Draw the original 24-pixel Maiden Ghost skill glyphs."""
from pathlib import Path
from PIL import Image, ImageDraw

ICON_DIR = Path(__file__).resolve().parents[1] / "original_tfm2_heroes" / "icons"
OUTLINE = "#352046"
IRIS = "#9c64bc"
LILAC = "#d9a5ed"
PALE = "#fbebff"
PLUM = "#784779"
ROSE = "#f4a5c2"


def canvas():
    image = Image.new("RGBA", (24, 24))
    return image, ImageDraw.Draw(image)


def presence_behind():
    image, draw = canvas()
    # Two chevrons frame the ghost as she steps out of a dark seam.
    draw.polygon([(1, 11), (8, 4), (10, 5), (6, 11), (10, 17), (8, 19)],
                 fill=OUTLINE)
    draw.polygon([(2, 11), (8, 5), (8, 8), (5, 11), (8, 15), (8, 17)],
                 fill=IRIS)
    draw.line([(3, 11), (7, 7)], fill=LILAC)
    draw.polygon([(8, 12), (14, 6), (16, 8), (12, 12), (16, 16), (14, 18)],
                 fill=PLUM)
    draw.line([(9, 12), (14, 7)], fill=LILAC)
    draw.polygon([(12, 19), (14, 16), (14, 12), (15, 8), (17, 5), (21, 5),
                  (22, 8), (22, 17), (20, 21), (17, 20), (14, 22)], fill=OUTLINE)
    draw.polygon([(14, 19), (16, 15), (16, 10), (18, 7), (20, 7), (21, 9),
                  (21, 17), (19, 19), (17, 18), (15, 20)], fill=LILAC)
    draw.polygon([(16, 16), (18, 12), (18, 9), (20, 8), (21, 10), (20, 14),
                  (21, 16), (19, 18)], fill=PALE)
    draw.point((20, 11), fill=OUTLINE)
    draw.point((19, 2), fill=PALE)
    draw.point((13, 3), fill=LILAC)
    return image


def ghostly_touch():
    image, draw = canvas()
    # The wide sleeve narrows into an open hand reaching for a life spark.
    draw.polygon([(1, 21), (1, 16), (6, 13), (6, 9), (8, 8), (11, 12),
                  (16, 6), (18, 6), (19, 8), (16, 12), (19, 11), (21, 12),
                  (21, 14), (16, 18), (11, 20), (8, 23), (3, 23)], fill=OUTLINE)
    draw.polygon([(2, 21), (2, 17), (8, 14), (11, 16), (9, 21), (7, 22),
                  (3, 22)], fill=PLUM)
    draw.polygon([(2, 18), (6, 15), (9, 15), (10, 17), (8, 20), (5, 21)],
                 fill=IRIS)
    draw.line([(2, 18), (6, 17), (8, 16)], fill=LILAC)
    draw.polygon([(8, 10), (9, 11), (11, 14), (15, 9), (17, 7), (18, 8),
                  (14, 13), (14, 15), (19, 12), (20, 13), (16, 17),
                  (11, 19), (9, 17)], fill=LILAC)
    draw.line([(9, 11), (11, 15), (15, 11), (17, 8)], fill=PALE)
    draw.line([(12, 17), (16, 15), (19, 13)], fill=PALE)
    draw.polygon([(19, 1), (21, 3), (22, 5), (21, 7), (19, 7), (18, 5)],
                 fill=PLUM)
    draw.polygon([(20, 3), (21, 5), (20, 6), (19, 5)], fill=ROSE)
    draw.point((20, 4), fill=PALE)
    return image


def possession():
    image, draw = canvas()
    # The pale apparition overlaps the darker host inside a violet tether.
    draw.arc((1, 2, 22, 22), 304, 247, fill=OUTLINE, width=3)
    draw.arc((1, 2, 22, 22), 306, 246, fill=IRIS, width=2)
    draw.arc((1, 2, 22, 22), 88, 171, fill=LILAC)
    draw.arc((1, 2, 22, 22), 304, 38, fill=LILAC)
    draw.polygon([(9, 17), (10, 14), (13, 13), (13, 9), (15, 7), (18, 7),
                  (20, 9), (20, 12), (18, 14), (21, 17), (20, 19), (10, 19)],
                 fill=OUTLINE)
    draw.polygon([(11, 17), (14, 15), (15, 12), (14, 10), (16, 8), (18, 8),
                  (19, 10), (19, 12), (17, 14), (20, 17), (19, 18), (11, 18)],
                 fill=IRIS)
    draw.line([(16, 9), (18, 9), (18, 11)], fill=LILAC)
    draw.polygon([(3, 17), (4, 14), (5, 11), (5, 7), (8, 4), (11, 4),
                  (14, 7), (13, 11), (12, 13), (14, 16), (13, 18), (7, 19)],
                 fill=OUTLINE)
    draw.polygon([(5, 17), (7, 13), (6, 9), (7, 6), (10, 5), (12, 7),
                  (12, 10), (10, 13), (12, 16), (11, 18), (8, 17)], fill=LILAC)
    draw.polygon([(7, 15), (8, 12), (7, 9), (8, 7), (10, 6), (11, 8),
                  (11, 10), (9, 12), (10, 15)], fill=PALE)
    draw.point((9, 9), fill=OUTLINE)
    draw.line([(5, 19), (8, 21), (14, 21), (18, 19)], fill=PALE)
    draw.rectangle((14, 2, 15, 3), fill=LILAC)
    return image


def write_icons():
    for filename, make_icon in {
        "skill.png": presence_behind,
        "skill2.png": ghostly_touch,
        "ult.png": possession,
    }.items():
        make_icon().save(ICON_DIR / filename, optimize=True)


if __name__ == "__main__":
    write_icons()
