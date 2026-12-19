"""Compile the 35 owner PNGs. Keep original placement, preserve intentional repeated poses."""
from assets import MOD, ROOT, pack, write
from PIL import Image,ImageOps,ImageDraw
import csv,json
A=ROOT/'art/ace'
D=ROOT/'docs/ace'
BASE='asset/original_tfm2_heroes/'
ID='original_ace'
times=[]
def load(pattern):
    p=next(A.glob(pattern+'*.png'))
    a=Image.open(p).convert('RGBA')
    cells=[a.crop((x,y,x+72,y+72)) for y in range(0,a.height,72) for x in range(0,a.width,72)]
    return [x for x in cells if x.getbbox()]
tracks={
 'idle':('idle',[7]*9,0),'run':('walk',[3]*13,0),
 'attack':('basicattack',[2,2,2,1,1,1,1,2,2,2,2,2,4],12),
 'skill':('skill1',[2,2,2,2,2,2,2,2,2],8),
 'skill2':('skill2',[2,2,2,2,2,2,2,2,2],8),
 'ult':('ult',[2]*13,16),'hit':('hit',[2]*9,0),'dead':('death',[6]*9,0)}
body={k:(load('ace-'+src),sum(t)) for k,(src,t,_) in tracks.items()}
pack(MOD/'sprite/ace',body,58/72)
path=MOD/'sprite/ace#anim.fanim';data=json.loads(path.read_text())
for k,(src,t,ct) in tracks.items():
    for f,n in zip(data['anims'][k]['frames'],t,strict=True): f['duration']=n/60
    times.append([k,'ace-'+src,len(t),sum(t),ct or '-',58,'body',' '.join(map(str,t))])
write(path,data)
fx=[];buffs=[];shots=[]
def bind(name,frames,src,n,anchor=36,kind='fx',z=4):
    key='ac_'+name
    pack(MOD/'effects'/key,{'play':(frames,n)},anchor/72)
    entry=dict(name=key,anim=BASE+'effects/'+key,tag='play',z=z)
    if kind=='buff': buffs.append(dict(type='Animated',**entry))
    elif kind=='shot':shots.append(dict(type='Animated',repeat=True,**entry))
    else:fx.append(dict(type='Animation',is_follow=True,**entry))
    times.append([key,src,len(frames),n,'-',anchor,kind,''])
v={i:load(f'{i:02}_') for i in [1,2,3,4,*range(7,17)]}
def trail(track,offset,dy):
    out=[]
    for i,f in enumerate(track):
        im=Image.new('RGBA',(72,72))
        im.alpha_composite(f,(offset,dy))
        im.alpha_composite(v[1][i])
        out.append(im)
    return out
bind('ball',trail(v[2],6,0),'01+02',12,36,'shot')
for i,k in [(11,'up'),(12,'down')]:bind(k,trail(v[i],0,0),f'01+{i}',9,36,'shot')
for i,k,n,y in [(3,'impact',10,54),(4,'power',11,54),(7,'step',16,58),(9,'heal',19,68),(13,'plant',16,58),(14,'open',18,58)]:
    bind(k,v[i],i,n,y,z=1 if i>=13 else 4)
for i,k,n,y in [(8,'speed',24,64),(10,'seams',36,72),(15,'field',45,58),(16,'slow',32,54)]:
    bind(k,v[i],i,n,y,'buff',1 if i==15 else 3)
# A separate lane for each indicator. Do not stretch or center on its own opaque pixels.
for prefix,first,count,y in [('windup_stacks_', 'stack_',10,2),('pending_credits_','part_',3,8)]:
    for i in range(count):
        stamp=Image.open(A/'hud_states'/f'{prefix}{i}.png').convert('RGBA')
        cell=Image.new('RGBA',(72,72));cell.paste(stamp,((72-stamp.width)//2,y))
        bind(first+str(i),[cell],prefix+str(i),60,58,'buff',6)
# Small diamond pulse beside the bar on a completed inning.
pulse=[]
for j in range(7):
    im=Image.new('RGBA',(72,72));dr=ImageDraw.Draw(im)
    for x in (18,54):
        r=1+j//2; y=6-j//2
        dr.polygon([(x-r,y),(x,y-r),(x+r,y),(x,y+r)],outline=(255,210,87,235-32*j))
    pulse.append(im)
bind('gain',pulse,'original',16,58)
with (D/'Animation_Timing.csv').open('w',newline='') as f:
    w=csv.writer(f);w.writerow('slot source frames ticks trigger anchor_y kind frame_ticks'.split());w.writerows(times)
def stats(h,ad,d,m,v):
    return dict(hp=h,attack=ad,magic_power=0,defence=d,magic_resistance=m,move_speed=v,hp_regen=0,stack=0,crit_chance=0)
c=dict(id=ID,category='Range',tags=['AD','Range'],stat=stats(900,100,20,15,900),growth=stats(90,15,7,3,9),
       sprite=BASE+'sprite/ace',anim_prefix='',view_effects=fx,view_buffs=buffs,view_projectiles=shots,passive=dict(passive_ref='original_tfm2_heroes:ac_windup'))
for slot,key,cd,r,recipient in [('attack','pitch',60,60000,'Enemy'),('skill','play',540,60000,'EnemyWithoutTower'),('skill2','three',900,60000,'EnemyWithoutTower'),('ult','perfect',3600,50000,'EnemyChampion')]:
    aa=slot=='attack'
    c[slot]=dict(action_name=slot,description=f'#asset/base/text/champion?description.{ID}.{slot}',duration=body[slot][1],start_timing=tracks[slot][-1],cooltime=cd,range=r,casting_type='Targeting' if aa else 'None',casting_target=recipient,cancelable=aa,can_use_with_move=False,attack_type='BaseAttack' if aa else 'Skill',effect=dict(type='Native',effect_ref='original_tfm2_heroes:ac_'+key))
c['skill_icons']=[BASE+'icons/ac_'+x for x in ('skill','skill2','ult')]
write(MOD/f'champion/{ID}.data_champion',c)
p=MOD/'style/champion_view.champion_view';d=json.loads(p.read_text());d['entries'][ID]=dict(face=dict(x=-1,y=-36),center=dict(x=0,y=-20),banpick_center=dict(x=0,y=-13));write(p,d)
