"""24 px active slots. Draw clusters at native size, including a one-pixel ink edge."""
from assets import MOD,ROOT
from PIL import Image,ImageDraw,ImageFilter,ImageEnhance
from pathlib import Path
D=ROOT/'docs/librarian/Assets'
ink='#180f26';mah='#712a32';oak='#b95131';gold='#ffc45d';lit='#fff6b0';cream='#fff8e3';shadow='#69344c'
icons=[]
def start():
 global im,d
 im=Image.new('RGBA',(24,24));d=ImageDraw.Draw(im)
def save(k):
 outline=Image.new('RGBA',(24,24),ink)
 outline.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
 outline.alpha_composite(im);icons.append(outline)
 outline.save(MOD/f'icons/lb_{k}.png')
def l(x,c,w=1):d.line(x,c,w)
def b(x,c):d.rectangle(x,c)
def p(x,c):d.polygon(x,c)
start()
p([(4,18),(10,16),(4,7),(15,13),(19,5),(18,15),(22,14),(18,18),(22,21),(14,20),(9,22),(10,19)],'#ff8727')
p([(7,18),(12,17),(15,10),(17,16),(21,16),(16,18),(18,20),(13,19),(11,21),(12,18)],lit)
p([(2,9),(10,2),(20,9),(12,18),(2,12)],mah)
p([(3,9),(11,4),(19,10),(12,16),(3,11)],'#e99454')
l((4,10,12,15,19,9),cream,2);l((5,10,12,14),gold)
p([(2,8),(10,1),(20,8),(12,14)],'#571734')
p([(3,8),(10,2),(18,8),(12,12)],'#c4383f')
l((2,8,10,1,20,8),gold);l((4,9,11,3),'#ff7960');l((3,9,12,14),'#f35546')
l((9,7,11,5,14,7,11,9,9,7),gold);l((11,6,11,8),lit)
l((2,14,5,16),cream);l((13,17,16,14),cream);b((20,11,21,11),lit)
save('skill')
start()
b((4,3,19,21),mah);b((6,4,17,19),ink)
for x in [4,18]:
 b((x,4,x+1,21),oak);l((x,4,x,20),gold);l((x,20,x+1,20),mah)
for y in [8,13,18]:
 for i,c in enumerate(['#ff5556','#55dbca','#ffd151','#858aff','#f44157','#45b0ee']):
  x=6+2*i;h=2+((i*y+i+y)%2)
  if i==4:l((x-1,y-h,x,y),c)
  else:l((x,y-h,x,y),c)
  d.point((x,y-1),cream)
 b((4,y+1,19,y+2),oak);l((4,y+1,19,y+1),gold)
b((3,2,20,4),oak);l((3,2,20,2),lit);l((5,3,18,3),gold)
l((10,3,12,1,14,3),gold);d.point((12,2),cream)
for x in (4,19):d.point((x,19),lit)
save('skill2')
start()
for x,y in [(8,19),(18,17)]:
 d.ellipse((x-2,y-2,x+2,y+2),ink)
 d.ellipse((x-1,y-1,x+1,y+1),'#b4a3de')
 d.point((x,y),shadow)
l((1,11,5,11,7,17,21,14),oak,2)
l((1,10,5,10,7,16,21,13),gold)
for x,y,c in [(7,6,'#f34e45'),(10,8,'#3acbe7'),(13,5,'#ffc25d'),(16,4,'#df4d49'),(19,6,'#7c83ec')]:
 l((x,y,x+1,12),ink,3);l((x,y,x+1,11),c,2);l((x,y,x+1,y),cream)
p([(5,12),(21,9),(20,15),(7,17)],mah)
l((5,12,21,9),gold);l((7,13,20,10),oak);l((7,16,20,13),gold)
for x,y in [(7,13),(12,12),(17,11),(20,10)]:l((x,y,x,y+2),lit)
l((1,15,4,14),gold);l((2,18,5,17),cream)
p([(2,5),(5,3),(6,6),(4,7)],cream);l((3,6,5,5),gold)
p([(9,1),(12,2),(10,4),(8,3)],cream);d.point((8,3),gold)
save('ult')
pv=Image.new('RGB',(90,60),'#37334a')
for i,f in enumerate(icons):
 for j in range(2):
  c=ImageEnhance.Brightness(f).enhance(.45 if j else 1)
  pv.paste(c,(3+30*i,3+30*j),c)
pv.save(D/'Icons-1x.png')
pv.resize((720,480),Image.Resampling.NEAREST).save(D/'Icons.png')
