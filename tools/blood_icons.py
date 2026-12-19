"""Original 24 px equipment and combat symbols."""
from assets import MOD,ROOT
from PIL import Image,ImageDraw
ink='#220f23';shade='#610e33';red='#ca153b';flame='#ff4648';peach='#ffa172';light='#fff4cd';steel='#8191b6';cyan='#d8ecff'
def poly(a,c,r=ink):d.polygon(a,c,outline=r)
def line(a,c,w=1):d.line(a,c,w)
def star(x,y):
 line((x-2,y,x+2,y),light);line((x,y-2,x,y+2),light)
def drop(x,y):
 poly([(x,y-10),(x-5,y-2),(x-6,y+2),(x-4,y+6),(x,y+7),(x+4,y+6),(x+6,y+2),(x+5,y-2)],red)
 line((x,y-7,x-4,y,x-4,y+3,x-2,y+5,x+1,y+5),flame,2)
 line((x,y-4,x-2,y,x-2,y+2),light)
def link(x,y):
 a=[(x-5,y+1),(x+1,y-5),(x+4,y-5),(x+6,y-3),(x+6,y),(x,y+6),(x-3,y+6),(x-5,y+4),(x-5,y+1)]
 line(a,ink,5);line(a,red,3);line(a[:4],peach);line(a[4:7],flame)
imgs=[]
for k in ('attack','passive','skill','skill2','ult'):
 im=Image.new('RGBA',(24,24));d=ImageDraw.Draw(im)
 if k=='attack':
  line((2,21,10,13),ink,5);line((2,21,10,13),red,2)
  poly([(5,13),(17,1),(23,0),(22,6),(10,18)],steel)
  line((6,13,18,2,21,1),cyan,2);line((9,14,21,2),red,2)
  line((3,12,11,20),ink,5);line((3,12,11,20),peach,2)
 if k=='passive':
  poly([(1,11),(5,17),(12,19),(18,17),(22,10),(20,20),(12,23),(3,20)],flame)
  drop(12,11)
 if k=='skill':
  poly([(0,20),(9,15),(16,7),(14,2),(19,5),(22,10),(21,15),(15,19),(7,21),(1,21)],red)
  line((2,20,11,17,16,14,19,10,17,6),flame,3)
  line((1,20,10,17,15,14,18,10,17,6),light,2)
  line((1,15,8,12,12,8),red,2);star(15,5)
 if k=='skill2':
  link(5,17);link(17,5)
  line((6,17,17,6),ink,5);line((6,17,17,6),flame,3);line((6,16,16,6),light)
  star(4,5);star(20,18)
 if k=='ult':
  poly([(1,3),(8,10),(8,6),(12,0),(16,6),(16,10),(22,3),(21,14),(17,21),(12,23),(6,20),(2,14)],red)
  line((3,7,5,14,9,18,12,21,18,16,20,8),peach,2)
  poly([(6,11),(12,6),(18,11),(16,19),(12,22),(8,19)],steel)
  poly([(5,11),(12,14),(19,11),(16,17),(12,21),(8,17)],ink)
  line((7,13,10,15),flame,2);line((17,13,14,15),flame,2)
  line((12,8,12,19),cyan);line((11,7,12,5,13,7),light)
 im.save(MOD/'icons'/('bk_'+k+'.png'));imgs.append(im)
sheet=Image.new('RGB',(160,64),'#282837')
for i,a in enumerate(imgs):
 for y in (4,36):sheet.paste(a,(4+i*32,y),a if y==4 else a.getchannel('A').point(lambda n:n//2))
sheet.save(ROOT/'docs/blood/Icons-1x.png')
sheet.resize((640,256),0).save(ROOT/'docs/blood/Icons.png')
