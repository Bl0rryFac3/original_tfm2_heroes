"""Seeded book, paper and wood Foley plus new CMU Flite SLT readings."""
from mangtae_audio import register,MOD,RATE
import subprocess,json,wave,csv
import numpy as np
D=MOD.parent/'docs/librarian/Audio'
p=MOD/'mod.override_info';m=json.loads(p.read_text())
rng=np.random.default_rng(18007)
aud=[];rows=[]
def save(k,gain,y):
 y=y-y.mean()
 y[:42]*=np.linspace(0,1,42);y[-380:]*=np.linspace(1,0,380)
 y*=.78/max(abs(y));assert len(y)<RATE
 with wave.open(str(register('lb_'+k,gain,m)),'wb') as w:
  w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((y*32767).astype('<i2').tobytes())
 rows.append([k,round(len(y)/RATE,3),gain,round(max(abs(y)),3),round(float(np.sqrt(np.mean(y*y))),4)])
 aud.extend([y*gain,np.zeros(int(RATE*.21))])
for k,dur,g in [('swipe',.21,.24),('paper',.16,.22),('slam',.43,.42),('shelf',.5,.35),('bind',.28,.32),('break',.63,.41),('cart',.47,.4),('crash',.72,.46)]:
 t=np.arange(round(dur*RATE))/RATE;y=np.zeros_like(t)
 def tone(dt,hz,l,v,sweep=0):
  u=np.maximum(0,t-dt)
  y[:]+=v*np.minimum(1,u*1300)*np.exp(-u/l)*np.sin(2*np.pi*(hz*u+sweep*u*u/2))
 def paper(dt,l,vol,grain):
  u=np.maximum(0,t-dt)
  y[:]+=vol*np.minimum(1,u*256)*np.exp(-u/l)*np.convolve(rng.normal(size=len(t)),np.ones(grain)/np.sqrt(grain),'same')
 def thud(dt,hz,v):
  for f,mul,decay in [(1,.87,.062),(2.15,.45,.037),(3.01,.25,.024),(5.6,.17,.025)]:
   tone(dt,hz*f,decay,v*mul,-hz*1.6)
  paper(dt,.022,v*.46,11);paper(dt+.003,.011,v*.27,2)
 if k=='swipe':
  paper(.008,.052,.5,19);paper(.027,.03,.28,5);tone(.009,363,.037,.26,-1780)
 elif k=='paper':
  thud(0,228,.65);paper(.022,.029,.23,3);paper(.043,.014,.2,1)
 elif k=='slam':
  thud(.005,122,1);thud(.026,185,.57);tone(.02,76,.085,.68,-115)
  for i in range(6):paper(.026+i*.017,.035,.19,2+i)
 elif k=='shelf':
  thud(.008,168,.76);thud(.075,215,.48)
  for i,f in enumerate([587,880,1175]):tone(.018+.052*i,f,.105,.28)
 elif k=='bind':
  paper(0,.02,.53,4);tone(.01,965,.059,.46,2410);tone(.025,1470,.064,.34,-320)
 elif k=='cart':
  thud(.01,163,.74)
  for j in range(7):
   t0=.05+(1-.86**j)*.48
   thud(t0,322+45*(j%2),.32);tone(t0,1020,.016,.13)
  paper(.06,.15,.12,17)
 else:
  if k=='crash':thud(.001,94,1.2);tone(.02,68,.12,.52,-67)
  for j in range(8 if k=='crash' else 6):
   dt=.009+j*.047+rng.uniform(0,.015)
   thud(dt,rng.uniform(133,351),.78/(1+j*.31));paper(dt+.01,.063,.15,3+j)
 save(k,g,y)
# Restrained spoken reaction, no borrowed clip from another champion.
for k,line,g in [('voice_swipe','Hush.',.38),('voice_slam','Overdue.',.46),('voice_shelf','This aisle is closed.',.52),('voice_cart','Coming through!',.56),('death','Ah.',.23)]:
 af='silenceremove=start_periods=1:start_threshold=-50dB,asetrate=15550,aresample=22050,highpass=f=98,acompressor=threshold=.08:ratio=3:makeup=1.5,alimiter=limit=.9:level=0'
 y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','lavfi','-i','flite=text='+line+':voice=slt','-af',af,'-ac','1','-ar','22050','-f','f32le','-']),'<f4')
 y=y[:np.where(abs(y)>.005)[0][-1]+700]
 if len(y)>RATE*.97:
  y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','f32le','-ar','22050','-ac','1','-i','-','-af',f'atempo={len(y)/(RATE*.93)}','-f','f32le','-'],input=y.tobytes()),'<f4')
 save(k,g,y)
with wave.open(str(D/'Cues.wav'),'wb') as w:
 w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((np.concatenate(aud)*32767).astype('<i2').tobytes())
with open(D/'Audio.csv','w',newline='') as f:
 w=csv.writer(f);w.writerow(['cue','seconds','gain','peak','RMS']);w.writerows(rows)
p.write_text(json.dumps(m,indent=2)+'\n')
