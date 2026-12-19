"""Use the original 72 px cells at 1:1. Export a contact ledger for review."""
from pathlib import Path
from PIL import Image,ImageOps,ImageDraw
import csv,hashlib,json
from assets import pack,write,MOD,ROOT
ART=ROOT/'art/brewmaster'
DOC=ROOT/'docs/brewmaster'
ID='original_brewmaster'
BASE='asset/original_tfm2_heroes/'
audit=[]
def cells(path):
    p=next(ART.glob(path+'*.png'))
    im=Image.open(p)
    assert im.mode=='RGBA' and im.width%72==im.height%72==0
    frames=[];seen={}
    for y in range(0,im.height,72):
        for x in range(0,im.width,72):
            c=im.crop((x,y,x+72,y+72))
            if not c.getbbox():continue
            a,b,d,e=c.getbbox();k=hashlib.sha256(c.tobytes()).hexdigest()
            audit.append([p.name,im.width,im.height,len(frames)+1,x,y,a,b,d,e,d-a,e-b,seen.get(k,''),int(0 in (a,b) or 72 in (d,e))])
            seen[k]=len(frames)+1
            frames.append(c)
    return frames
tracks={'idle':('idle',[8]*9),'run':('walk',[3]*13),'attack':('basicattack',[3,3,2,2,2]+[2]*8),
        'skill':('skill1',[4,4,3,3,4,4,3,3,3]),'skill2':('skill2',[4,4,4,3,3,5,4,3,3]),
        'ult':('ult',[4]*6+[5,4,3,3,3,3,3]),'hit':('hit',[2]*9),'dead':('death',[6]*9)}
body={k:(cells('brewmaster-'+src),sum(ts)) for k,(src,ts) in tracks.items()}
pack(MOD/'sprite/brewmaster',body,58/72)
p=MOD/'sprite/brewmaster#anim.fanim'
data=json.loads(p.read_text())
for k,(_,ts) in tracks.items():
    for f,t in zip(data['anims'][k]['frames'],ts,strict=True):f['duration']=t/60
write(p,data)
fx=[];buffs=[]
def bind(key,fs,duration,anchor=36,follow=True,status=False,z=4):
    key='bm_'+key
    pack(MOD/'effects'/key,{'play':(fs,duration)},anchor/72)
    entry=dict(name=key,anim=BASE+'effects/'+key,tag='play',z=z)
    if status:buffs.append(dict(type='Animated',**entry))
    else:fx.append(dict(type='Animation',is_follow=follow,**entry))
def shift(frames,x,y):
    output=[]
    for im in frames:
        t=Image.new('RGBA',(72,72));t.paste(im,(x,y))
        assert t.getbbox() and t.getchannel('A').histogram()==im.getchannel('A').histogram()
        output.append(t)
    return output
s={i:cells(f'{i:02}_') for i in range(1,10)}
bind('hit',s[1],12,54)
bind('heal',shift(s[3],0,-13),19,58)
for k,i,x,y,d in [('arc',2,0,-2,14),('plate',4,-12,-2,22)]:
    right=shift(s[i],x,y)
    bind(k,right,d,58)
    bind(k+'_left',[ImageOps.mirror(im) for im in right],d,58)
    if k=='arc':
        for side,q in [('',6),('_left',66)]:
            path=MOD/f'effects/bm_arc{side}#anim.fanim';labels=json.loads(path.read_text());labels['anchor_x']=q/72;write(path,labels)
bind('flash',s[7],13,80)
bind('foam',s[8],23,41,False,z=1)
bind('guard',s[5]+[s[5][4]]*5,38,51,status=True)
for k,x in [('beer',-17),('toast',-9)]:
    bind(k,shift(s[6][:7]+s[6][3:0:-1],x,0),42,61,status=True)
bind('exposed',shift(s[9][:7]+s[9][4:1:-1],18,0),42,63,status=True)
with open(DOC/'Frames.csv','w',newline='') as f:
    w=csv.writer(f);w.writerow('file width height frame source_x source_y left top right bottom visible_w visible_h duplicate_of touches_edge'.split());w.writerows(audit)
def stats(h,a,p,d,r,m):
    return dict(hp=h,attack=a,magic_power=p,defence=d,magic_resistance=r,move_speed=m,hp_regen=0,stack=0,crit_chance=0)
champ=dict(id=ID,category='Util',tags=['Melee','AP','Heal'],stat=stats(1000,80,30,26,22,980),growth=stats(100,6,15,8,4,10),sprite=BASE+'sprite/brewmaster',anim_prefix='',view_effects=fx,view_buffs=buffs)
for slot,key,t,cd,r,team in [('attack','swing',12,70,25000,'Enemy'),('skill','serve',14,420,65000,'AllyNotSelf'),('skill2','bbq',18,720,60000,'AllyNotSelf'),('ult','cheers',24,1800,60000,'EnemyChampion')]:
    champ[slot]=dict(action_name=slot,duration=body[slot][1],start_timing=t,cooltime=cd,range=r,casting_type='None' if slot=='ult' else 'Targeting',casting_target=team,cancelable=False,can_use_with_move=False,attack_type='BaseAttack' if slot=='attack' else 'Skill',effect=dict(type='Native',effect_ref='original_tfm2_heroes:bm_'+key),description=f'#asset/base/text/champion?description.{ID}.{slot}')
champ['skill_icons']=[BASE+'icons/bm_'+k for k in ('skill','skill2','ult')]
write(MOD/f'champion/{ID}.data_champion',champ)
p=MOD/'style/champion_view.champion_view';d=json.loads(p.read_text())
d['entries'][ID]=dict(face=dict(x=-1,y=-36),center=dict(x=0,y=-20),banpick_center=dict(x=0,y=-13))
write(p,d)
