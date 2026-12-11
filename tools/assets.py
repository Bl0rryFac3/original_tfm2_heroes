"""Compile original 72-pixel PixelLab cells without resampling."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageOps
import json
ROOT=Path(__file__).resolve().parents[1]
MOD=ROOT/'original_tfm2_heroes'
BODY=dict(idle='idle',run='newmovement',attack='basic attack',skill='presence behind',skill2='ghostly touch',ult='possesionentry',hit='hit',dead='death',cling='posessionhold',release='posessionrelease')
FX=dict(swipe='basicvfx',gain='resentmentvfx',depart='presencebehinddeparture',arrive='presencebehindarrival',fear='presencebehindfear',touch='touchvfx',entry='posessionentryvfx',hold='possesionhold',release='possesionrelease')
def write(path,data):
    path.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
def cells(src):
    im=Image.open(ROOT/'art'/('ghost-'+src+'.png')).convert('RGBA')
    if src == 'newmovement':
        assert im.size == (114, 135)
        frames = []
        for y in range(0, 135, 45):
            for x in range(0, 114, 38):
                frame = Image.new('RGBA', (72, 72))
                frame.paste(im.crop((x, y, x + 38, y + 45)), (17, 13))
                frames.append(frame)
        return frames
    assert im.width%72==im.height%72==0
    frames=[im.crop((x,y,x+72,y+72)) for y in range(0,im.height,72) for x in range(0,im.width,72)]
    while frames and frames[-1].getbbox() is None: frames.pop()
    return frames
def pack(path,tracks,anchor):
    sheet=Image.new('RGBA',(72*max(len(a) for a,t in tracks.values()),72*len(tracks)))
    anim={}
    for y,(name,(frames,ticks)) in enumerate(tracks.items()):
        seq=[]
        for x,frame in enumerate(frames):
            sheet.paste(frame,(x*72,y*72))
            seq.append(dict(duration=ticks/len(frames)/60,data=dict(x=x*72,y=y*72,w=72,h=72)))
        anim[name]=dict(frames=seq)
    sheet.save(str(path)+'#sheet.png')
    write(Path(str(path)+'#anim.fanim'),dict(anchor_x=.5,anchor_y=anchor,anims=anim))
if __name__=='__main__':
    timings=[60,46,26,26,30,30,14,50,30,22]
    pack(MOD/'sprite/maiden',{k:(cells(v),t) for (k,v),t in zip(BODY.items(),timings)},55/72)
    for (k,v),t in zip(FX.items(),[12,18,12,14,60,16,18,30,18]):
        pack(MOD/'effects'/k,{'play':(cells(v),t)},0.5)
    # Use owner effect art for slot icons and owner idle art for the portrait.
    for name,track in [('skill','fear'),('skill2','touch'),('ult','hold')]:
        f=max(cells(FX[track]),key=lambda f:sum(f.getchannel('A').getdata()))
        f.crop(f.getbbox()).save(MOD/'icons'/(name+'.png'))
    cells('idle')[0].save(MOD/'thumbnail.png')
    for count in range(1,7):
        frame=Image.new('RGBA',(72,72))
        draw=ImageDraw.Draw(frame)
        for i in range(6):
            x=24+4*i
            draw.rectangle((x,5,x+2,8),fill='#d9b4ff' if i<count else '#342c42',outline='#6f547f')
        pack(MOD/'effects'/f'stacks_{count}',{'play':([frame],60)},55/72)

    # The same host-centered anchor is used when the tether appears and peels off.
    hold = []
    for i, source in enumerate(cells(BODY['cling'])[:-1]):
        body = source.crop((20, 12, 57, 48))
        frame = Image.new('RGBA', (72, 72))
        draw = ImageDraw.Draw(frame)
        draw.line([(25, 32), (18, 36), (18, 43), (26, 49), (36, 51),
                   (47, 49), (52, 44), (51, 39), (45, 34)],
                  fill='#573876', width=3)
        draw.line([(22, 40), (27, 46), (36, 48), (46, 46), (49, 41)],
                  fill='#dca8ff' if i % 4 < 2 else '#aa76db', width=2)
        frame.alpha_composite(body, (8 + min(i, 11 - i) // 3, 4))
        hold.append(frame)
    pack(MOD/'effects/host_attachment', {'play': (hold, 48)}, 55/72)

    warning = []
    for radius in (15, 20, 25, 29, 33, 35, 35, 35):
        frame = Image.new('RGBA', (72, 72))
        draw = ImageDraw.Draw(frame)
        bounds = (36-radius, 42-radius*0.54, 36+radius, 42+radius*0.54)
        for angle in range(0, 360, 72):
            draw.arc(bounds, angle, angle+51, fill='#60427b', width=4)
            draw.arc(bounds, angle, angle+43, fill='#e7b7ff', width=2)
        warning.append(frame)
    pack(MOD/'effects/host_fear_warning', {'play': (warning, 24)}, 42/72)

    for name in ('peel_left', 'peel_right'):
        frames = []
        for i, source in enumerate(cells(BODY['release'])[::2]):
            body = source.crop((20, 11, 56, 60))
            if name == 'peel_right':
                body = ImageOps.mirror(body)
            body.putalpha(body.getchannel('A').point(lambda a: a * (7-i) // 8))
            frame = Image.new('RGBA', (72, 72))
            frame.paste(body, (max(0, 10 - 2*i) if name == 'peel_left' else 22 + 2*i, 3 + i))
            frames.append(frame)
        pack(MOD/'effects'/name, {'play': (frames, 22)}, 55/72)
