"""Original 24 pixel symbols for Soul Escort."""
from assets import MOD,ROOT
from PIL import Image,ImageDraw
navy='#16142e'; gold='#ffb744';red='#ff4f56';cream='#fff0b9';ice='#e3fbff';purple='#aa6dff';ink='#382359'
def poly(coords,c,o=navy):d.polygon(coords,c,outline=o)
def brush():
 d.line((8,15,21,2),navy,5);d.line((8,15,21,2),'#ad5133',3);d.line((8,14,20,2),gold)
 d.line((8,12,11,15),cream,2)
 poly([(2,22),(4,15),(7,12),(11,16),(9,20)],'#753759');d.line((3,20,7,14,9,16),red,2);d.point((8,15),cream)
def gem(x,y,w,c): poly([(x-w,y),(x,y-w),(x+w,y),(x,y+w)],c)
def star(x,y,r):
 d.line((x-r,y,x+r,y),ice);d.line((x,y-r,x,y+r),ice)
imgs=[]
for k in ('attack','passive','skill','skill2','ult'):
 im=Image.new('RGBA',(24,24));d=ImageDraw.Draw(im)
 if k=='attack':
  poly([(0,15),(2,9),(7,6),(14,7),(21,14),(22,21),(16,15),(9,11),(4,12)],purple);d.line((2,12,6,8,11,8,18,14),ice);brush()
 if k=='passive':
  poly([(1,5),(9,5),(12,7),(18,4),(22,5),(22,19),(12,22),(1,20)],ink)
  d.line((2,6,9,7,11,9,16,6,21,6),cream,2);d.line((3,11,9,12),purple,2);d.line((3,15,9,16),purple,2)
  gem(16,14,6,red);gem(16,14,3,cream)
 if k=='skill':
  poly([(2,5),(8,3),(19,5),(20,19),(14,22),(4,19)],'#ce7859')
  poly([(2,3),(17,6),(15,20),(3,18)],cream)
  d.line((4,6,10,7),'#ce7859',2);d.line((4,9,8,10),'#ce7859');d.rectangle((11,15,14,18),red);brush()
 if k=='skill2':
  for i,y in enumerate((5,10,15)):
   d.line((0,y+6,11,y-1),'#6847bf',3);d.line((2+i,y+4,10,y),ice)
  d.ellipse((12,1,19,9),outline=gold,width=2)
  poly([(8,7),(19,4),(22,15),(12,19)],'#ff6b32')
  poly([(10,8),(18,6),(20,14),(13,16)],gold,'#b74235')
  d.line((13,9,15,14),cream,3);d.line((7,7,20,4),ink,3);d.line((10,17,23,14),ink,3);d.line((16,17,17,21),red,2)
  star(6,19,2);star(18,9,1)
 if k=='ult':
  poly([(0,3),(6,6),(11,4),(16,6),(23,3),(20,10),(4,10)],'#7545b8')
  d.line((0,3,5,6,11,5,17,6,23,3),ice)
  for x in (5,18):
   d.rectangle((x-2,9,x+1,21),ink,outline=navy);d.line((x,10,x,19),purple)
  d.line((3,10,20,10),purple,2);gem(12,15,5,purple);star(12,15,3)
  for x,y in [(2,20),(5,18),(8,16),(20,20),(17,18),(15,16)]:
   d.ellipse((x-2,y-1,x+2,y+2),navy,outline='#cfadff')
  d.line((9,22,14,22),purple)
 im.save(MOD/'icons'/('se_'+k+'.png'));imgs.append(im)
sheet=Image.new('RGB',(160,64),'#282837')
for i,a in enumerate(imgs):
 for y in (4,36):sheet.paste(a,(4+i*32,y),a if y==4 else a.getchannel('A').point(lambda n:n//2))
sheet.resize((640,256),0).save(ROOT/'docs/soul/Icons.png')
