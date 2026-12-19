"""Compile native-sized owner frames and per-event bindings. Run from editable source."""
from assets import MOD,ROOT,pack,write
from PIL import Image,ImageOps
import json,csv
A=ROOT/'art/soul'; D=ROOT/'docs/soul'
ID='original_jeoseung_saja'; BASE='asset/original_tfm2_heroes/'
def cells(n):
    a=Image.open(next(A.glob(n+'*.png'))).convert('RGBA')
    seq=[a.crop((x,y,x+72,y+72)) for y in range(0,a.height,72) for x in range(0,a.width,72)]
    while not seq[-1].getbbox():seq.pop()
    return seq
times=[]
# The host always starts the same lantern cast. A successful teleport replaces the last 16 ticks.
tags={'idle':('Soul-idle',[7]*9,0),'run':('soul-walk',[3]*13,0),
'attack':('soul-basic',[2]*13,10),'skill':('soul-skill1',[3]*9,12),
'skill2':('soul-skill2stationary',[2]*13,10),'step':('soul-skill2soul',[2]*7+[1,1],0),
'ult':('soul-ult',[3]*13,21),'hit':('soul-hit',[2]*9,0),'dead':('soul-death',[5,5,5,5,5,5,6,6,12],0)}
body={k:(cells(n),sum(t)) for k,(n,t,c) in tags.items()}
pack(MOD/'sprite/soul',body,58/72)
p=MOD/'sprite/soul#anim.fanim';d=json.loads(p.read_text())
for k,(n,t,c) in tags.items():
    for a,h in zip(d['anims'][k]['frames'],t,strict=True):a['duration']=h/60
    times.append([k,n,len(t),sum(t),c or '-',58,'body',' '.join(map(str,t))])
write(p,d)
effects=[];buffs=[]
def bind(i,k,t,y=36,z=4,kind='victim',mirror=False):
    fs=cells('%02d_'%i)
    if mirror:fs=[ImageOps.mirror(im) for im in fs]
    # Live view buffs use the owner's body frame. Offset only transparent padding.
    if kind=='buff':
        dx,dy={2:(0,-28),5:(-14,-5),10:(0,13),11:(0,0),12:(0,20)}[i]
        moved=[]
        for f in fs:
            a=Image.new('RGBA',f.size)
            a.alpha_composite(f,(dx,dy))
            assert a.getchannel('A').histogram()==f.getchannel('A').histogram()
            moved.append(a)
        fs=moved
        y=58
    key='se_'+k
    pack(MOD/'effects'/key,{'play':(fs,t)},y/72)
    row=dict(name=key,anim=BASE+'effects/'+key,tag='play',z=z)
    if kind=='buff':buffs.append(dict(type='Animated',**row))
    else:effects.append(dict(type='Animation',is_follow=kind!='world',**row))
    times.append([key,i,len(fs),t,'-',y,kind,''])
bind(1,'ink',12,55);bind(1,'ink_l',12,55,mirror=True)
bind(2,'mark',36,88,7,'buff')
bind(3,'page',16,76)
bind(4,'writ',14,60)
bind(5,'broken',30,69,5,'buff')
bind(6,'depart',12,54,3,'world')
bind(7,'arrive',12,40,4,'world')
bind(8,'arc',12,54);bind(8,'arc_l',12,54,mirror=True)
bind(9,'fire',30,40,3,'world')
bind(10,'slow',20,43,3,'buff')
bind(11,'clasp',22,55,5,'buff')
bind(12,'ring',24,39,2,'buff')
bind(13,'link',5,54,4,'world')
bind(14,'snap',12,55,5,'world')
bind(15,'gate',24,57,3,'world')
bind(16,'fear',36,75,6)
with (D/'Animation_Timing.csv').open('w',newline='') as f:
 w=csv.writer(f);w.writerow('name source frames ticks contact pivot_y kind frame_ticks'.split());w.writerows(times)
def st(h,a,p,d,r,m):
 return dict(hp=h,attack=a,magic_power=p,defence=d,magic_resistance=r,move_speed=m,hp_regen=0,stack=0,crit_chance=0)
c=dict(id=ID,category='Assassin',tags=['AP','Melee'],stat=st(900,65,64,22,17,1120),growth=st(85,5,13,5,3,8),
 sprite=BASE+'sprite/soul',anim_prefix='',view_effects=effects,view_buffs=buffs,passive=dict(passive_ref='original_tfm2_heroes:se_ledger'))
for slot,cd,r,recipient in [('attack',54,23,'Enemy'),('skill',360,38,'EnemyWithoutTower'),('skill2',480,60,'EnemyChampion'),('ult',2160,24,'EnemyChampion')]:
 c[slot]=dict(action_name=slot,description=f'#asset/base/text/champion?description.{ID}.{slot}',duration=body[slot][1],start_timing=tags[slot][-1],cooltime=cd,range=r*1000,casting_type='Targeting',casting_target=recipient,cancelable=False,can_use_with_move=False,attack_type='BaseAttack' if slot=='attack' else 'Skill',effect=dict(type='Native',effect_ref='original_tfm2_heroes:se_'+slot))
c['skill_icons']=[BASE+'icons/se_'+x for x in ('skill','skill2','ult')]
write(MOD/f'champion/{ID}.data_champion',c)
p=MOD/'style/champion_view.champion_view';d=json.loads(p.read_text());d['entries'][ID]=dict(face=dict(x=1,y=-31),center=dict(x=0,y=-20),banpick_center=dict(x=0,y=-12));write(p,d)
