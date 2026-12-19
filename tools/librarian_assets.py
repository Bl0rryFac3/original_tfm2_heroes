"""Compile the original 72 px cells. Indices in the audit start at one."""
from assets import ROOT,MOD,write
from PIL import Image,ImageOps,ImageDraw
import csv,hashlib,json
A=ROOT/'art/librarian'
D=ROOT/'docs/librarian'
BASE='asset/original_tfm2_heroes/'
ID='original_librarian'
tracks={}
timing=[]
def report(name,rows):
 with (D/name).open('w',newline='',encoding='utf8') as f:csv.writer(f).writerows(rows)
rows=[['file','sha256','size','cell','alpha_bounds','visible_pixels','identical_to','edge']]
for path in sorted(A.glob('*.png')):
 key=path.stem.lower().split(' - copy')[0].replace('librarian-','').split('_')[0]
 img=Image.open(path)
 assert img.mode=='RGBA' and img.size in ((216,216),(288,288))
 fs=[];seen={}
 for i in range((img.width//72)**2):
  y,x=divmod(i,img.width//72);fr=img.crop((x*72,y*72,x*72+72,y*72+72));bb=fr.getbbox()
  h=fr.tobytes();edge=bool(bb and (min(bb[:2])==0 or max(bb[2:])==72))
  rows.append([path.name,hashlib.sha256(path.read_bytes()).hexdigest(),img.width,i+1,bb,5184-fr.getchannel('A').histogram()[0],seen.get(h,''),edge])
  seen.setdefault(h,i+1)
  if bb:
   assert len(fs)==i and not edge
   fs.append(fr)
 tracks[key]=fs
assert len(tracks)==21 and sum(map(len,tracks.values()))==207
report('Assets/Cells.csv',rows)
for group,keys in [('Body','idle specialidle walk basicattack skill1 skill2 ult hit death'.split()),('Effects',sorted(k for k in tracks if k.isnumeric()))]:
 for left in [False,True]:
  im=Image.new('RGB',(116+76*max(len(tracks[k]) for k in keys),84*len(keys)),'#444c60');d=ImageDraw.Draw(im)
  for j,k in enumerate(keys):
   d.text((10,j*84+32),k)
   for i,cell in enumerate(tracks[k]):
    x=113+i*76;y=j*84
    f=ImageOps.mirror(cell) if left else cell
    im.paste(f,(x,y),f);d.text((x+29,y+68),str(i+1),'#dbd8c3')
  im.save(D/'Assets'/(group+('-left' if left else '-right')+'.png'))
def pack(path,anims,pivot,idle=False):
 w=max(len(fs) for fs,t in anims.values());sheet=Image.new('RGBA',(72*w,len(anims)*72))
 tags={}
 for j,(k,(fs,ts)) in enumerate(anims.items()):
  frames=[]
  for i,(im,t) in enumerate(zip(fs,ts,strict=True)):
   sheet.paste(im,(i*72,j*72))
   frames.append(dict(duration=t/60,data=dict(x=i*72,y=j*72,w=72,h=72)))
  tags[k]=dict(frames=frames)
 if idle:
  # The host owns the idle track. A different state interrupts immediately.
  tags['idle']['frames']=tags['idle']['frames']*6+tags['shush']['frames']
 sheet.save(str(path)+'#sheet.png')
 write(path.with_name(path.name+'#anim.fanim'),dict(anchor_x=pivot[0]/72,anchor_y=pivot[1]/72,anims=tags))
body={
'idle':('idle',[7]*9,0,'repeat six times','none'),
'shush':('specialidle',[4]*6+[6]+[4]*6,0,'cosmetic after 378 idle ticks','none'),
'run':('walk',[3]*13,0,'move','none'),
'attack':('basicattack',[2,1,1,1,1,2,3,2,1,1,1,2,2],8,'sweep + paper','swipe + paper'),
'skill':('skill1',[2]*6+[4,4,4],12,'impact + confirmed stun','slam'),
'skill2':('skill2',[3,3,3,3,4,4,4,3,3],16,'seam + native shelf','shelf'),
'ult':('ult',[3]*6+[3,3,3,3,2,2,2],18,'launch + first cart frame','cart'),
'hit':('hit',[2]*5+[1]*4,0,'flinch','none'),
'dead':('death',[3]*12+[16],0,'hold terminal pose','death')}
timing.append(['tag','sheet','cells','frame_ticks','duration','event_tick','event_frame','recovery','pivot','visual','sound','cancellation'])
for k,(src,ts,contact,visual,sound) in body.items():
 n=next((i+1 for i in range(len(ts)) if sum(ts[:i])==contact),0) if contact else 0
 assert not contact or n
 timing.append([k,src,len(ts),' '.join(map(str,ts)),sum(ts),contact or '-',n or '-',sum(ts)-contact if n else '-',(36,58),visual,sound,'no effect before host contact' if n else 'host animation state'])
pack(MOD/'sprite/librarian',{k:(tracks[v[0]],v[1]) for k,v in body.items()},(36,58),True)
tracks['idle'][0].save(D/'Assets/Portrait.png')
effects=[];buffs=[]
def bind(key,n,time,pivot,kind,z=4,fs=None,ts=None):
 key='lb_'+key
 if fs is None:fs=tracks['%02d'%n]
 if ts is None:ts=[time/len(fs)]*len(fs)
 pack(MOD/'effects'/key,dict(play=(fs,ts)),pivot)
 row=dict(name=key,anim=BASE+'effects/'+key,tag='play',z=z)
 if kind=='buff':buffs.append(dict(type='Animated',repeat=True,**row))
 else:effects.append(dict(type='Animation',is_follow=kind=='follow',**row))
 timing.append([key,n,len(fs),' '.join(f'{v:.3g}' for v in ts),sum(ts),'-','-','-',pivot,kind,'event only','buff removal' if kind=='buff' else 'one shot'])
bind('swipe',1,7,(13,57),'follow')
bind('swipe_l',1,7,(59,57),'follow',fs=[ImageOps.mirror(f) for f in tracks['01']])
bind('paper',2,8,(36,55),'follow',5)
bind('slam',3,12,(36,38),'world',5)
bind('stun',4,24,(36,87),'buff',6)
bind('seam',5,14,(36,36),'world',1)
# Reveal from the floor in the initial idle clip. Other states never restart the rise.
shelf=tracks['06']; planted=(shelf,[5,5,5,5,5,5,5,5,220])
rise=[]
for i,f in enumerate(shelf[:4]):
 h=(i+1)*9;cell=Image.new('RGBA',(72,72))
 cell.paste(f.crop((0,20,72,20+h)),(0,59-h));rise.append(cell)
shelf_tags={k:planted for k in ('run','attack','hit','skill','skill2','ult')}
# The host holds the last dead frame after despawn. Break art is a separate confirmed event.
shelf_tags['dead']=([Image.new('RGBA',(72,72))],[1])
shelf_tags['idle']=(rise+shelf,[2]*4+planted[1])
pack(MOD/'sprite/librarian_shelf',shelf_tags,(36,59))
timing.append(['shelf',6,9,'4×2 rise + 8×5 + 220 hold',268,'-','-','-',(36,59),'summon','shelf','host removes at 240 or earlier'])
bind('bind',7,36,(36,37),'buff',3)
bind('break',8,16,(36,49),'world',5)
for i,f in enumerate(tracks['09']):
 # Remove the source's seven pixels of horizontal travel. Keep the wheel motion.
 j=min(7,i)
 for left in [False,True]:
  bind(('cart_l' if left else 'cart')+str(i),9,1,(36-j if left else 36+j,58),'world',4,[ImageOps.mirror(f) if left else f])
bind('crash',10,14,(36,49),'world',5)
bind('spill',11,180,(36,36),'world',0,ts=[5,5,6,8,16,26,34,38,42])
bind('slow',12,18,(36,45),'buff',5)
report('Animation/Timing.csv',timing)
def st(h,a,ap,d,r,m):return dict(hp=h,attack=a,magic_power=ap,defence=d,magic_resistance=r,move_speed=m,hp_regen=0,stack=0,crit_chance=0)
c=dict(id=ID,category='Melee',tags=['AP','Melee','CC','Magic'],lane_prior=dict(Jungle=100,Top=35),stat=st(1000,100,30,30,22,1000),growth=st(100,16,12,9,4,12),sprite=BASE+'sprite/librarian',anim_prefix='',view_effects=effects,view_buffs=buffs)
for slot,cd,r,recipient in [('attack',60,25,'Enemy'),('skill',300,28,'EnemyWithoutTower'),('skill2',660,46,'EnemyChampion'),('ult',2700,96,'EnemyChampion')]:
 c[slot]=dict(action_name=slot,description=f'#asset/base/text/champion?description.{ID}.{slot}',duration=sum(body[slot][1]),start_timing=body[slot][2],cooltime=cd,range=r*1000,casting_type='Targeting',casting_target=recipient,cancelable=slot=='attack',can_use_with_move=False,attack_type='BaseAttack' if slot=='attack' else 'Skill',effect=dict(type='Native',effect_ref='original_tfm2_heroes:lb_'+slot))
c['skill_icons']=[BASE+'icons/lb_'+x for x in ('skill','skill2','ult')]
write(MOD/f'champion/{ID}.data_champion',c)
p=MOD/'style/champion_view.champion_view';d=json.loads(p.read_text());d['entries'][ID]=dict(face=dict(x=1,y=-34),center=dict(x=0,y=-22),banpick_center=dict(x=0,y=-14));write(p,d)
p=MOD/'mod.override_info';a=json.loads(p.read_text())
for sub in ('#anim','#sheet'):
 a['asset/base/aseprite_resources/champions/original_librarian_shelf'+sub]=dict(type='override',remapping=BASE+'sprite/librarian_shelf'+sub)
write(p,a)
