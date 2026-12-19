# Editing the seven showcases

Run these examples in this directory with Python 3.11 or newer. The guide layout uses Pillow 13.0.0. Motion exports use FFmpeg 7.1.5 and Gifsicle 1.96. Font licenses are in `fonts/`.

## Guides and collection

```sh
python -m pip install Pillow==13.0.0
python guides.py
```

The PNGs go to `exports/EN/Media`. Set the environment variable `OUT` to move the export folder. Edit the ability copy, cooldowns and subtitles in `en.json`, the order, base HP and colors in `roster.json`, and the original gameplay stills and logo in `media/`. The idle sprites and ability icons are in `assets/`. The two original heroes keep the palette and shapes in `base.py`. The five newer heroes extend that layout in `layout.py`.

## Gameplay cards

Use `cues.csv` for the final cut times in seconds, on-screen labels and captions. The out time is exclusive. Keys in order are mg, sm, bm, ac, se, bk, lb and all for the collection. Use slot −1 for movement, 0 for a basic attack, 1 for a passive, 2 and 3 for skills, and 4 for an ultimate. Omit slots the champion lacks.

```sh
python panel.py lb 4 "The cart hits the wall and scatters books." "DM  /  STAGED   ·   1×" panel.png
ffmpeg -loop 1 -framerate 30 -i panel.png -i action.mp4 -filter_complex "[1:v]scale=605:438:force_original_aspect_ratio=increase:flags=neighbor,crop=605:438[play];[0:v][play]overlay=313:73:shortest=0:eof_action=endall:repeatlast=0" -an -pix_fmt yuv420p clip.mp4
```

Provide a preframed gameplay clip. Center the action before scaling. Use steady camera positions and real ability events. Identify ordinary Exhibition Deathmatch, staged tests and preset scores in the header. Check elapsed time against the match clock, preserve the full effect and label any deliberate slow motion. Use a still opening and closing card and join the clips at their native cadence. Raw recordings and game files are excluded from the repository.

## Animated GIFs

Use the finished 944 × 536 master as input. The filename selects the release profile. The script saves a palette beside the GIF.

```sh
python export_gif.py master.mp4 exports/Librarian-Showcase.gif
```

All eight releases use 20 frames per second and a continuous loop. The collection uses a width of 608 pixels and Maiden Ghost uses 552 to stay below 10 MB. The other six retain the master width. Check the first loop and the transition back to the cover before sharing.
