"""Native 24x24 pixel motifs for the draft, plus basic and passive reference art."""
from assets import MOD,ROOT
from PIL import Image,ImageDraw
navy='#14203b';red='#fa4b4c';ice='#a5dfff';cream='#fff4cb';blue='#3b99fb';aqua='#64ecf1'
def ball(x,y,r):
    d.ellipse((x-r,y-r,x+r,y+r),fill='#6594c6',outline=navy)
    d.ellipse((x-r+1,y-r+1,x+r-1,y+r-2),fill='#c2def3')
    d.ellipse((x-r+2,y-r+1,x+r-2,y+r-3),fill='#fffafa')
    for sign in [-1,1]:
        for off in range(-r+2,r-1):
            xx=x+sign*(r//3+(off*off)//(r*2))
            d.point((xx,y+off),fill=red if off<r-2 else '#b43c52')
            if off%3==0 and r>4:d.point((xx+sign,y+off-1),fill=red)
def star(x,y,r):
    d.line((x-r,y,x+r,y),cream)
    d.line((x,y-r,x,y+r),cream)
    d.point((x,y),'white')
def diamond(x,y,r,c):
    d.polygon([(x,y-r),(x+r,y),(x,y+r),(x-r,y)],fill=c)
imgs=[]
for name in ['attack','passive','skill','skill2','ult']:
    im=Image.new('RGBA',(24,24));d=ImageDraw.Draw(im)
    if name=='attack':
        for i in (0,4,8): d.line((0,9+i,11,9+i),blue,2)
        ball(14,11,8)
    if name=='passive':
        d.polygon([(4,18),(1,9),(3,7),(8,11),(7,3),(10,2),(12,10),(14,1),(17,2),(16,11),(20,5),(23,7),(20,16),(14,22),(7,22)],fill='#b45631',outline='#472239')
        for x,y in [(3,9),(9,4),(15,3),(20,8)]:d.line((x,y,12,16),'#f59942',2)
        d.line((7,20,15,20),'#ffbe50',2);ball(11,12,5)
    if name=='skill':
        d.polygon([(0,22),(6,13),(1,14),(15,3),(21,9),(16,20),(15,15)],'#335bc9')
        for x,y in [(0,17),(3,21),(8,23)]:
            d.line((x,y,x+12,y-12),blue,3);d.line((x,y,x+12,y-12),aqua)
        ball(15,8,7);star(5,8,2);star(19,18,2)
    if name=='skill2':
        for x,y in [(4,11),(12,5),(20,11)]:
            d.line((11,22,x,y),'#2947a1',3);d.line((12,22,x,y),aqua)
            ball(x,y,4)
        d.polygon([(10,19),(14,19),(14,21),(12,23),(10,21)],cream)
    if name=='ult':
        diamond(11,12,11,'#f19b24');diamond(11,12,9,'#63373e')
        diamond(11,12,8,'#167767');diamond(11,12,6,'#284b67')
        for x,y in [(2,12),(11,3),(20,12),(11,21)]:diamond(x,y,2,'#fff7bf')
        ball(11,12,5);star(19,4,3);star(3,4,2)
    im.save(MOD/'icons'/('ac_'+name+'.png'));imgs.append(im)
chart=Image.new('RGB',(5*32,64),'#252c3a')
for i,im in enumerate(imgs):
    chart.paste(im,(4+i*32,4),im)
    chart.paste(im,(4+i*32,36),im.getchannel('A').point(lambda n:n//2))
chart.resize((800,320),0).save(ROOT/'docs/ace/Skill_Icons.png')
