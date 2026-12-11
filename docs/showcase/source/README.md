# Maiden Ghost showcase

Editable English and Korean editions for Original TFM2 Heroes v1.2.1. Both use the v1.2.0 footage from Teamfight Manager 2 v0.8.0 on Windows and the v1.2.1 skill icons. Original TFM2 Heroes by Bl0rryFac3.

## Rebuild

Install Python 3.10 or newer and make FFmpeg available on your PATH. Run the following from this folder.

```text
python -m pip install -r requirements.txt
python render.py --output exports
```

Use `--locale ko` or `--locale en` to render one language. Use `--stills-only` to export the PNGs and logo. The GIFs are silent and loop automatically.

## Edit

- `cuts.json` holds the clip order, durations, image crops, camera keyframes, and Possession cues. Durations and cue times are seconds into the cut. Camera centers and crops use the 1280 × 720 source coordinates.
- `ko.json` contains the Korean labels, captions, ability text, and Possession cues.
- `render.py` contains the two layouts, captions, logo drawing, and closing frame. Change the violet and lilac accents and replace the hero sprite and portrait text for future entries.
- `media/` contains the original art used for layout and short, editable gameplay clips. The six-stack cut is separate from the stack gain so the full row is easy to read.
- `fonts/` contains the type used in the render and its licenses. The Korean Noto fonts are subsets. If you add Hangul outside the current character set, use the full Korean fonts or rebuild the subsets with the new characters.

## Footage

The title, movement, Resentment, Ghostly Touch, and Possession use a Red-side 5v5 Exhibition Deathmatch recorded with the published v1.2.0 Windows package. Possession follows one live cast without cuts or time changes. The cropped camera follows the moving host. The PNGs use a still from this cast.

The basic attack and Presence Behind use a separate Blue-side 5v5 MOBA match with the v1.2.0 code and observational DLL logging. The logger recorded cast times without changing gameplay; those clips were returned from 3× capture speed to normal game time during editing. Ghostly Touch is slowed briefly to make the hit and HP bar easier to see.
