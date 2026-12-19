"""Original procedural spirit effects and CMU Flite AWB spoken cues."""
from mangtae_audio import register,MOD,RATE
import subprocess,json,wave,csv
import numpy as np
from pathlib import Path
D=MOD.parent/'docs/soul'
p=MOD/'mod.override_info';m=json.loads(p.read_text())
rng=np.random.default_rng(16026)
aud=[];rows=[]
def save(k,gain,y):
    y=y-y.mean()
    y[:32]*=np.linspace(0,1,32)
    y[-330:]*=np.linspace(1,0,330)
    y*=.79/max(abs(y))
    assert len(y)<RATE
    with wave.open(str(register("se_"+k,gain,m)),'wb') as w:
        w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((y*32767).astype('<i2').tobytes())
    rows.append([k,round(len(y)/RATE,3),gain,round(max(abs(y)),3),round(float(np.sqrt(np.mean(y*y))),4)])
    aud.extend([y*gain,np.zeros(int(RATE*.30))])
for k,dur,g in [('brush',.24,.26),('writ',.38,.34),('step',.48,.32),('chain',.63,.4),('tighten',.27,.29),('release',.91,.47),('break',.29,.24),('page',.43,.28)]:
 t=np.arange(round(dur*RATE))/RATE
 y=np.zeros_like(t)
 def tone(dt,hz,l,v,sweep=0):
    u=np.maximum(0,t-dt)
    y[:]+=v*np.minimum(1,u*700)*np.exp(-u/l)*np.sin(2*np.pi*(hz*u+sweep*u*u/2))
 def hiss(dt,l,vol,grain):
    u=np.maximum(0,t-dt)
    y[:]+=vol*np.minimum(1,u*90)*np.exp(-u/l)*np.convolve(rng.normal(size=len(t)),np.ones(grain)/np.sqrt(grain),'same')
 if k in ('brush','writ','page'):
    hiss(.01,.048,.65,8);hiss(.045,.021,.23,2);tone(.018,470,.06,.18,-1800)
    if k=='writ':
        hiss(.12,.016,.73,4);tone(.12,245,.047,1,-1300);tone(.12,600,.08,.22)
    if k=='page':
        hiss(.083,.041,.47,3);tone(.13,934,.09,.28);tone(.14,1400,.12,.16)
 if k in ('step','release'):
    f=836 if k=='step' else 196
    for j,v in zip([1,2.02,2.74,3.9,5.23],[.62,.33,.29,.17,.1]):tone(.024,f*j,dur/3.8,v)
    hiss(.02,dur*.22,.35,16);tone(.03,f/2,dur*.24,.36,-108)
 if k in ('chain','tighten','break','release'):
    for i in range(5 if k=='chain' else 3):
        a=.013+i*(.078 if k=='chain' else .042)
        hiss(a,.009,.27,2)
        for j in [430,1260,1810,2670]:tone(a,rng.uniform(.88,1.15)*j,.014+i*.004,.21)
    tone(.01,193,.085,.34,-450)
    if k=='chain':tone(.06,117,.27,.63,-102)
 save(k,g,y)
for k,line,g in [('brush','Your name.',.40),('writ','Your fate is written.',.48),('step','Follow the light.',.47),('chain','Your time has come.',.57)]:
 af='silenceremove=start_periods=1:start_threshold=-48dB,asetrate=14200,aresample=22050,highpass=f=83,acompressor=threshold=.09:ratio=3:makeup=1.8,aecho=.85:.9:42|76:.20|.11,alimiter=limit=.89:level=0'
 y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','lavfi','-i','flite=text='+line+':voice=awb','-af',af,'-ac','1','-ar','22050','-f','f32le','-']),'<f4')
 y=y[:np.where(abs(y)>.006)[0][-1]+880]
 if len(y)>RATE*.97:
    y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','f32le','-ar','22050','-ac','1','-i','-','-af',f'atempo={len(y)/(RATE*.93)}','-f','f32le','-'],input=y.tobytes()),'<f4')
 save('voice_'+k,g,y)
with wave.open(str(D/'Soul_Audio.wav'),'wb') as w:
 w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((np.concatenate(aud)*32767).astype('<i2').tobytes())
with open(D/'Audio.csv','w',newline='') as f:
 w=csv.writer(f);w.writerow(['cue','seconds','gain','peak','RMS']);w.writerows(rows)
p.write_text(json.dumps(m,indent=2)+'\n')
