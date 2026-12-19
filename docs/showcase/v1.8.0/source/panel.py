"""Make a 944 x 536 card to composite with an unaltered gameplay clip."""
import argparse
from layout import Page, lang, keys, master, ImageDraw, PAPER, INK, art, icon


def panel(hero, slot, caption, mode, collection=False):
    text = lang["en"][hero]
    if slot >= 0 and not text["kit"][slot]:
        raise ValueError("Choose an ability in this champion's kit")
    lines = text["lines"]
    lines.append(caption)
    which = "all" if collection else hero
    try:
        image = master.card("en", which, hero, {"key": "match"}, slot, len(lines) - 1)
    finally:
        lines.pop()
    card = Page("en", hero, image.size)
    card.p = image
    card.d = ImageDraw.Draw(image)
    card.rect(182, 3, 748, 65, PAPER)
    card.txt(191, 27, mode, 17, "#59455D", 1, 247)
    section = card.t["roster" if collection else "card"]
    card.txt(918, 26, section + "   /   " + text["name"], 20, "#624378", 1, 464, True)
    if slot in [0, 1] and art(hero, slot):
        card.rect(45, 206, 125, 104, INK)
        icon(image, hero, slot, 45, 218, 72)
    return image


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("hero", choices=keys)
    parser.add_argument("slot", type=int, choices=range(-1, 5))
    parser.add_argument("caption")
    parser.add_argument("mode")
    parser.add_argument("output")
    parser.add_argument("--collection", action="store_true")
    args = parser.parse_args()
    panel(args.hero, args.slot, args.caption, args.mode, args.collection).save(args.output)
