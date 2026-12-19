"""Read owner cells without rescaling. Move transparent margins to register the feet."""
from assets import MOD,ROOT,write
from PIL import Image,ImageOps,ImageDraw
import json,csv,hashlib
A=ROOT/'art/blood';D=ROOT/'docs/blood';ID='original_blood_knight';BASE='asset/original_tfm2_heroes/'
rows=[];times=[];raw=[]
def cells(n):
 p=next(A.glob(n+'*.png'));a=Image.open(p).convert('RGBA');b=80 if n.startswith('bloodknight') else 72
 data=p.read_bytes(); sha=hashlib.sha256(data).hexdigest()
 seq=[]
 for y in range(0,a.height,b):
  for x in range(0,a.width,b):
   r=a.crop((x,y,x+b,y+b))
   if not r.getbbox():continue
   rows.append([p.name,len(seq),r.getbbox(),b*b-r.getchannel('A').histogram()[0],sha]);seq.append(r)
 raw.append((n,seq));return seq
def place(a,x,y,size=88):
 r=Image.new('RGBA',(size,size));r.paste(a,(x,y))
 assert a.getchannel('A').histogram()[1:]==r.getchannel('A').histogram()[1:]
 return r
def pack(path,tracks,pivot):
 b=next(iter(tracks.values()))[0][0].width
 sheet=Image.new('RGBA',(b*max(len(fs) for fs,ts in tracks.values()),b*len(tracks)))
 anim={}
 for j,(k,(fs,ts)) in enumerate(tracks.items()):
  frames=[]
  for i,(im,dt) in enumerate(zip(fs,ts,strict=True)):
   sheet.paste(im,(i*b,j*b))
   frames.append(dict(duration=dt/60,data=dict(x=i*b,y=j*b,w=b,h=b)))
  anim[k]=dict(frames=frames)
 sheet.save(str(path)+'#sheet.png')
 write(path.parent/(path.name+'#anim.fanim'),dict(anchor_x=.5,anchor_y=pivot/b,anims=anim))
tags={'idle':('idle',[7]*9,0),'run':('walk',[3]*13,0),'attack':('basicattack',[2,2,2,2,1,1,1,1,1,2,2,2,1],6),
'skill':('skill1',[4,5,5,4,3,3,3,3,2],14),'skill2':('skill2',[5,5,4,4,4,3,3,2,2],10),'ult':('ult',[4,4,4,4,4,4,4,3,3],16),
'hit':('hit',[2,2,2,2,2,1,1,1,1],0),'dead':('death',[5,5,5,5,5,5,6,6,10],0),'passive':('passive',[2]*9,0)}
body={}
for k,(tag,t,contact) in tags.items():
 fs=[place(a,-6,0)for a in cells('bloodknight-'+tag)]
 body[k]=(fs,t);times.append([k,tag,len(t),sum(t),contact or '-',62,'body',' '.join(map(str,t))])
pack(MOD/'sprite/blood',body,62)
body['idle'][0][0].save(D/'Portrait.png')
effects=[];buffs=[]
def bind(k,seq,t,y=54,z=4,kind='follow',source=''):
 key='bk_'+k
 pack(MOD/'effects'/key,{'play':(seq,[t/len(seq)]*len(seq))},y)
 row=dict(name=key,anim=BASE+'effects/'+key,tag='play',z=z)
 if kind=='buff':buffs.append(dict(type='Animated',repeat=True,**row))
 else:effects.append(dict(type='Animation',is_follow=kind!='world',**row))
 times.append([key,source,len(seq),t,'-',y,kind,''])
# A brief crimson silhouette from the owner's passive. Underlay does not mask attacks.
def echo(a):
 r=Image.new('RGBA',a.size,'#ff1744');r.putalpha(a.getchannel('A').point(lambda x:x//3));return r
bind('awaken',[echo(a)for a in body['passive'][0]],18,62,1,source='passive')
v={i:cells('%02d_'%i) for i in range(1,13)}
for i,k,count,dy,z in [(3,'low',36,6,3),(9,'dazed',24,-15,6),(12,'aura',36,3,2)]:
 bind(k,[place(a,8,dy)for a in v[i]],count,62,z,'buff',i)
for i,k,n,y,z in [(1,'edge',10,51,4),(2,'hit',10,55,5),(4,'sword',15,54,5),(5,'recover',23,65,6),(8,'latch',12,55,6),(10,'ring',24,37,1),(11,'ignite',23,59,4)]:
 fs=v[i]
 if i in (1,4):fs=[place(a,24,12,96)for a in fs];y+=12
 bind(k,fs,n,y,z,source=i)
 if i in (1,4):bind(k+'_l',[ImageOps.mirror(f)for f in fs],n,y,z,source=i)
for i,k in [(6,'head'),(7,'link')]:
 for j in range(8):
  bind(k+str(j),[a.rotate(-22.5*j,resample=Image.Resampling.NEAREST) for a in v[i]],2,54,5,'world',i)
for name,head,data in [('Animation_Timing','name source frames ticks contact pivot_y kind frame_ticks',times),('Cells','source index alphaBounds alphaPixels sha256',rows)]:
 with (D/(name+'.csv')).open('w',newline='') as f:
  w=csv.writer(f);w.writerow(head.split());w.writerows(data)
im=Image.new('RGB',(1420,21*84),'#525465');d=ImageDraw.Draw(im)
for j,(name,fs) in enumerate(raw):
 y=j*84;d.text((3,y+20),name.replace('bloodknight-',''),fill='white')
 for i,r in enumerate(fs):
  x=154+79*i;im.paste(r,(x,y),r);d.text((x+8,y+67),str(i),'white')
im.save(D/'Cells.png')
def st(h,a,d,r,m):return dict(hp=h,attack=a,magic_power=0,defence=d,magic_resistance=r,move_speed=m,hp_regen=0,stack=0,crit_chance=0)
c=dict(id=ID,category='Melee',tags=['AD','Melee'],stat=st(975,100,28,18,1000),growth=st(95,22,7,4,12),
 sprite=BASE+'sprite/blood',anim_prefix='',view_effects=effects,view_buffs=buffs,passive=dict(passive_ref='original_tfm2_heroes:bk_thirst'))
for slot,cd,r,recipient in [('attack',60,25,'Enemy'),('skill',360,35,'EnemyWithoutTower'),('skill2',600,40,'EnemyChampion'),('ult',3600,40,'EnemyChampion')]:
 c[slot]=dict(action_name=slot,description=f'#asset/base/text/champion?description.{ID}.{slot}',duration=sum(body[slot][1]),start_timing=tags[slot][-1],cooltime=cd,range=r*1000,casting_type='None' if slot=='ult' else 'Targeting',casting_target=recipient,cancelable=slot=='attack',can_use_with_move=False,attack_type='BaseAttack' if slot=='attack' else 'Skill',effect=dict(type='Native',effect_ref='original_tfm2_heroes:bk_'+slot))
c['skill_icons']=[BASE+'icons/bk_'+x for x in ('skill','skill2','ult')]
write(MOD/f'champion/{ID}.data_champion',c)
p=MOD/'style/champion_view.champion_view';d=json.loads(p.read_text());d['entries'][ID]=dict(face=dict(x=1,y=-31),center=dict(x=0,y=-20),banpick_center=dict(x=0,y=-12));write(p,d)
