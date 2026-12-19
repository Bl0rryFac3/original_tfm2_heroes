"""Convert one finished master to the release GIF profile."""
from pathlib import Path
import argparse
import subprocess as sp
def encode(src,dst,fps,w,colors,loss=0):
 pal=dst.with_suffix('.pal.png');dst.parent.mkdir(exist_ok=True,parents=True)
 z=['ffmpeg','-v','error','-y','-threads','2','-i',str(src),'-filter_complex_threads','1','-filter_threads','1']
 scale=f'fps={fps},scale={w}:-2:flags=area'
 sp.run(z+['-vf',scale+f',palettegen=max_colors={colors}:stats_mode=full','-frames:v','1','-update','1',str(pal)],check=True)
 sp.run(z+['-i',str(pal),'-filter_complex','[0:v]'+scale+'[x];[x][1:v]paletteuse=dither=none:diff_mode=rectangle','-loop','0',str(dst)],check=True)
 if loss:sp.run(['gifsicle','-O2',f'--lossy={loss}','--batch',str(dst)],check=True)
 print(dst.name,fps,w,colors,loss,dst.stat().st_size,flush=True)
 return dst.stat().st_size

if __name__ == '__main__':
 parser = argparse.ArgumentParser(description=__doc__)
 parser.add_argument('movie', type=Path)
 parser.add_argument('destination', type=Path)
 args = parser.parse_args()
 if args.destination.suffix.lower() != '.gif':
  parser.error('The output must be a GIF.')
 profile = {'Maiden-Ghost-Showcase': (552,152,46),
            'Original-TFM2-Heroes-Collection': (608,164,39)}
 encode(args.movie, args.destination, 20, *profile.get(args.destination.stem, (944,248,10)))
