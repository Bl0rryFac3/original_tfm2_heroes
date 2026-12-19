"""Extend the v1.3.2 Page, card, cover and original playback engine in place at runtime."""
from pathlib import Path
import json
import base as master
from base import INK, MILK, PAPER, RULE, HUES, stamp,im,Image,ImageOps,ImageFont,ImageDraw,lru_cache
import os
R = Path(__file__).resolve().parent
P = json.loads((R / 'roster.json').read_text(encoding='utf8'))
keys = [p['key'] for p in P]
H = dict(zip(keys, P))
lang = master.copy
def local(k, l):
 return lang[l][k]['name']

OUT=Path(os.environ.get('OUT',str(R/'exports')))

for h in P[2:]:
 dark,tint,hue,accent=['#'+s for s in h['theme']]
 HUES[h['key']]=(dark,tint,accent,hue)
@lru_cache(None)
def font(l,i,s):
 return ImageFont.truetype(str(R/'fonts'/master.F[l][i]),s)
def path(l,k,ext):
 folder=OUT/l.upper()/'Media'
 folder.mkdir(parents=True,exist_ok=True)
 name=H[k]['file'] if k in H else master.N['all']
 return folder/(name+('-ko' if l=='ko' else '')+'.'+ext)
def sprite(k):
 p=im(R/'assets'/(k+'-idle.png'));a=80 if k=='bk' else 72
 p=p.crop((0,0,a,a))
 return p.crop(p.getbbox())
def hero(dst,k,box):
 stamp(dst,sprite(k),box)
def art(k,i):
 q=R/'assets'/(k+'-'+['attack','passive','skill','skill2','ult'][i]+'-icon.png')
 return im(q) if q.exists() else None
def icon(dst,k,i,x,y,s):
 img=art(k,i)
 if img:stamp(dst,img,(x,y,s,s))
 else:hero(dst,k,(x,y,s,s))
orig_pattern=master.pattern
def pattern(d,k,x,y,w,c):
 if k in ['mg','sm']:return orig_pattern(d,k,x,y,w,c)
 for j in range(w//22):
  u=x+22*j
  if k=='bm':
   d.rectangle((u+2,y+3,u+13,y+15),outline=c,width=2);d.line((u+14,y+6,u+17,y+6,u+17,y+12,u+14,y+12),fill=c,width=2);d.line((u,y+1,u+14,y+1),fill=c,width=2)
  if k=='ac':
   d.ellipse((u,y,u+15,y+15),outline=c,width=2);d.arc((u-6,y+1,u+5,y+14),-65,60,fill=c,width=2);d.arc((u+10,y+1,u+20,y+14),115,239,fill=c,width=2)
  if k=='se':
   d.polygon((u+8,y,u+16,y+8,u+8,y+16,u,y+8),outline=c,width=2);d.rectangle((u+7,y+6,u+9,y+10),fill=c)
  if k=='bk':
   d.polygon((u+9,y,u+15,y+10,u+12,y+15,u+6,y+15,u+3,y+10),fill=c)
  if k=='lb':
   d.line((u,y+2,u+8,y+5,u+16,y+2,u+16,y+13,u+8,y+16,u,y+13,u,y+2),fill=c,width=2);d.line((u+8,y+5,u+8,y+15),fill=c,width=2)
def wrap(l,s,w,size,kind=0):
 f=font(l,kind,size);lines=[]
 for block in s.split('\n'):
  line=''
  for word in block.split():
   n=(line+' '+word).strip()
   if line and f.getlength(n)>w-2:lines.append(line);line=word
   else:line=n
  lines.append(line)
 return lines
metrics=[]
class Page(master.Page):
 def __init__(self,l,k,size):
  super().__init__(l,k,size);self.t=lang[l]
 def top(self,label):
  # Header, logo and ink positions follow the original renderer.
  super().top(label)
 def para(self,x,y,s,w,h,pt=28,c=INK):
  size=round(pt*(.92 if self.ko else 1))
  while True:
   lines=wrap(self.l,s,w,size);f=font(self.l,0,size)
   lead=round(size*(1.41 if self.ko else 1.25))
   top=f.getbbox('한' if self.ko else 'H')[1]
   height=max(j*lead+f.getbbox(a)[3]-top for j,a in enumerate(lines))
   if height<=h and max(f.getlength(a) for a in lines)<=w:break
   size-=1
  assert size>=17,(s,size)
  metrics.append((self.l,self.k,size,y,s))
  for j,a in enumerate(lines):self.d.text((x,y+j*lead-top),a,c,font=f)
  return height
 def txt(self,x,y,s,pt=26,c=INK,kind=0,w=0,right=False,latin=False):
  if (x,y)==(46,151) and font(self.l,2,round(pt*(.83 if self.ko else 1))).getlength(s)>240:
   for size in range(35 if self.ko else 38,24,-1):
    rows=wrap(self.l,s,234,size,2)
    if len(rows)<=2 and max(font(self.l,2,size).getlength(v) for v in rows)<=234:break
   if len(rows)==2:
    for ix,value in enumerate(rows):ret=super().txt(x,133+ix*38,value,round(size/.83) if self.ko else size,c,kind,w)
    return ret
  return super().txt(x,y,s,pt,c,kind,w,right,latin)
master.font=font;master.hero=hero;master.icon=icon;master.pattern=pattern;master.Page=Page
