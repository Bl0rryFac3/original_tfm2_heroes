"""Native 24 px silhouette artwork. Drawn at final pixel resolution."""
from PIL import Image,ImageDraw,ImageOps,ImageEnhance
from assets import MOD,ROOT
dark='#251723';brown='#723325';red='#b6371b';wine='#65172d';copper='#c65e20';amber='#fc9919';gold='#ffcf37';pale='#fff698';white='#fffefa';ice='#ffe4c3';blue='#8acfe0';jade='#38e5c1'
def canvas():
    im=Image.new('RGBA',(24,24));return im,ImageDraw.Draw(im)
def spark(d,x,y,c):
    d.line((x-2,y,x+2,y),c);d.line((x,y-2,x,y+2),c);d.point((x,y),white)
def mug():
    im,d=canvas()
    d.rounded_rectangle((12,8,22,18),2,brown,dark)
    d.rounded_rectangle((14,9,21,16),2,ice)
    d.rounded_rectangle((14,11,19,15),1,(0,0,0,0),brown)
    d.polygon([(3,6),(17,6),(16,21),(15,22),(5,22),(4,21)],brown,dark)
    d.rectangle((5,8,15,19),copper);d.rectangle((5,8,14,16),amber);d.rectangle((6,8,12,13),gold)
    d.line((6,10,6,17),pale);d.line((8,13,8,18),red);d.line((13,9,13,17),ice);d.line((14,10,14,18),brown)
    d.rectangle((5,20,15,20),ice);d.line((6,21,13,21),copper)
    for x,y in [(7,3),(11,2),(15,4),(4,5),(10,6)]:
        d.ellipse((x-3,y-1,x+3,y+4),ice,dark)
    d.polygon([(2,6),(4,5),(5,4),(8,4),(10,2),(13,2),(13,5),(16,5),(17,8),(14,8),(12,7),(10,9),(8,8),(7,10),(4,8),(2,8)],white)
    d.line((4,8,4,13),dark);d.line((5,8,5,12),white);d.point((11,14),white);d.point((10,11),white)
    spark(d,20,3,gold);return im
def bbq():
    im,d=canvas()
    d.polygon([(1,12),(12,9),(22,11),(21,17),(17,21),(12,23),(6,21),(2,17)],dark)
    d.line([(2,14),(4,18),(11,22),(16,20),(20,17),(21,13)],jade,2)
    d.line([(4,17),(10,20),(15,19),(19,16)],white)
    d.ellipse((1,8,22,18),dark);d.ellipse((2,8,21,16),brown)
    d.polygon([(2,13),(4,9),(8,8),(14,6),(19,7),(21,11),(18,14),(9,16),(4,15)],red,ice)
    d.line([(5,12),(9,10),(17,8)],copper,3)
    for x,y in [(6,11),(10,10),(14,9)]:
        d.line((x,y,x+2,y+3),wine,2);d.line((x+1,y-1,x+3,y+1),amber)
    for x,y in [(6,7),(11,5),(16,5)]:
        d.line([(x,y),(x+1,y-2),(x-1,y-4),(x,y-5)],ice);d.point((x,y-3),white)
    spark(d,20,17,jade);return im
def toast():
    im,d=canvas()
    for x,y in [(1,4),(7,1),(11,0),(16,1),(22,4)]:
        d.line((11,10,x,y),copper,2);d.line((11,9,x,y),gold)
    d.line((11,8,11,1),pale,2)
    for side in [False,True]:
        tile,q=canvas()
        q.rounded_rectangle((0,13,6,19),1,amber,dark);q.rectangle((2,15,3,17),(0,0,0,0))
        q.polygon([(3,11),(11,8),(14,19),(7,22)],copper,dark)
        q.polygon([(4,12),(10,10),(12,17),(7,19)],amber)
        q.line((6,13,8,17),pale);q.line((10,12,11,16),red);q.line((7,20,12,18),ice)
        q.polygon([(2,9),(4,7),(6,7),(8,6),(11,7),(11,10),(8,10),(7,12),(4,11),(3,13)],white,dark)
        q.line((4,9,9,8),white,2)
        im.alpha_composite(ImageOps.mirror(tile) if side else tile)
    spark(d,11,6,pale);return im
def swing():
    im,d=canvas()
    for y in (5,9,13):
        d.line((0,y+4,13,y-2),copper,2);d.line((3,y+2,13,y-2),gold)
    im.alpha_composite(mug().transpose(Image.Transpose.ROTATE_270).resize((17,17),Image.Resampling.NEAREST),(6,4))
    spark(d,20,17,pale);return im
board=Image.new('RGB',(4*32,64),'#19202c')
for i,(key,art) in enumerate(zip(('attack','skill','skill2','ult'),(swing(),mug(),bbq(),toast()))):
    art.save(MOD/f'icons/bm_{key}.png')
    for row,im in enumerate([art,ImageEnhance.Brightness(art).enhance(.5)]):board.paste(im,(i*32+4,4+32*row),art)
board.resize((640,320),Image.Resampling.NEAREST).save(ROOT/'docs/brewmaster/Icons.png')
