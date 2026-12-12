# Original TFM2 Heroes • Collection 02

Sack Man and Maiden Ghost, in English and Korean. The capture runs in Teamfight Manager 2 0.8.0. Sack Man uses v1.3.1 gameplay and the upcoming 1.3.2 icons. Maiden Ghost uses the archived series footage with new captions and the current mechanics.

## Rebuild the twelve exports

Use Python 3.10 or newer with FFmpeg and Gifsicle on PATH. The reference render used Gifsicle 1.96. From this directory run the following commands.

```sh
python -m pip install -r requirements.txt
python render.py
python verify.py
```

Use `python render.py png` or `python render.py gif` to render one format. The files go in the parent folder. The renderer reads only the selected clips, sprites, fonts and data here. No game install is needed to rebuild the edit.

## Edit

- Change ability names, timings in the copy, captions and section labels in `en.json` and `ko.json`. Keep corresponding arrays in the same order.
- `edit.json` lists Sack Man clips. Cues hold a time in seconds, ability index and caption index. The movement label uses index -1. The cast detail alone runs at half speed. The second demonstration plays the entire Rattle and Snatch combination at normal speed.
- `media/cuts.json` retains Maiden Ghost’s original camera keys. The current captions and cue sequence are in the two language files and the MAIDEN table in `render.py`. The original collection order is superseded by the two-champion timeline.
- The exact three Sack Man skill images and the symbols used to draw them are in `icons`. For changes, edit the 24 rows in each .pix file and palette.json under art/mangtae/ui in the matching mod source. Run `python tools/mangtae_assets.py` from the repository root. Copy the regenerated mt_ PNGs and their sources to icons before rendering. The passive uses the three shipped battlefield marks.
- The transparent series logo is in `media/logo.png`. Barlow, Instrument Serif and Noto CJK licenses are included in `fonts`. For new Korean characters, install the Noto CJK fonts and run `sh subset.sh` on Linux before rendering.
- The Dropbox archive also includes untouched session recordings, the crop recipe, timing traces, UI evidence and the production plan. The selected clips here are sufficient for the regular build.

## Footage notes

A separate Exhibition test build placed champions and issued actions in a fixed order. It supplied three staggered stuns to demonstrate Burden. The main sequence uses the actual unlocked attack, skill and ultimate inputs. The separate range-limit cut uses a controlled early cast of the capture handler. The camera records the actual sprites, hit effects, movement and health bars. No demonstration code ships in the mod.

The master clips sample the in-game clock at 24 fps to compensate for uneven screen recording speed. The 5-second hold is continuous. The English game HUD and player names remain part of the original footage in both languages. The layout outside the playfield supplies each language’s labels. The enlarged Burden marks and Rattle detail use the supplied sheets.
