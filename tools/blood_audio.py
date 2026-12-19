"""Original procedural blade and chain effects and CMU Flite AWB spoken cues."""
from mangtae_audio import register,MOD,RATE
import subprocess,json,wave,csv
import numpy as np
from pathlib import Path
D=MOD.parent/'docs/blood'
p=MOD/'mod.override_info';m=json.loads(p.read_text())
rng=np.random.default_rng(17026)
aud=[];rows=[]
def save(k,gain,y):
    y=y-y.mean()
    y[:32]*=np.linspace(0,1,32)
    y[-330:]*=np.linspace(1,0,330)
    y*=.79/max(abs(y))
    assert len(y)<RATE
    with wave.open(str(register("bk_"+k,gain,m)),'wb') as w:
        w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((y*32767).astype('<i2').tobytes())
    rows.append([k,round(len(y)/RATE,3),gain,round(max(abs(y)),3),round(float(np.sqrt(np.mean(y*y))),4)])
    aud.extend([y*gain,np.zeros(int(RATE*.30))])
for k,dur,g in [('edge',.20,.26),('hit',.15,.19),('thirst',.46,.28),('sword',.42,.35),('recover',.4,.27),('chain',.25,.36),('extend',.21,.22),('latch',.20,.31),('reel',.22,.20),('stun',.26,.25),('frenzy',.91,.51),('expire',.57,.26)]:
 t=np.arange(round(dur*RATE))/RATE
 y=np.zeros_like(t)
 def tone(dt,hz,l,v,sweep=0):
    u=np.maximum(0,t-dt)
    y[:]+=v*np.minimum(1,u*700)*np.exp(-u/l)*np.sin(2*np.pi*(hz*u+sweep*u*u/2))
 def hiss(dt,l,vol,grain):
    u=np.maximum(0,t-dt)
    y[:]+=vol*np.minimum(1,u*90)*np.exp(-u/l)*np.convolve(rng.normal(size=len(t)),np.ones(grain)/np.sqrt(grain),'same')
 if k in ('edge','sword','hit'):
    big=k=='sword'
    hiss(0,.09 if big else .038,.7,9);hiss(.025,.04,.27,2)
    tone(.018,220 if big else 430,.064,.35,-980)
    if k!='edge':
     tone(.042,148,.059,.80,-470);hiss(.044,.026,.5,3)
     tone(.043,1320,.052,.32)
    if big:tone(.047,630,.11,.31,1100);hiss(.088,.065,.31,11)
 elif k in ('frenzy','thirst','expire'):
    for j in range(2 if k!='expire' else 1):
     offset=.04+j*.134
     tone(offset,103,.065,.9,-307);tone(offset,174,.025,.48);hiss(offset,.04,.22,22)
    if k!='thirst':
     for f,v in [(117,.62),(176,.38),(234,.17),(466,.1)]:
      tone(.01,f,.28,v,49 if k=='frenzy' else -106)
     hiss(0,.22,.69,13)
    if k=='frenzy':
     hiss(.18,.19,.46,3);tone(.2,694,.17,.25,-45)
 elif k=='recover':
    for j,hz in enumerate((620,927,1234)):
     tone(j*.062,hz,.097,.43,120);tone(j*.062,hz*2,.064,.14)
 else:
    for i in range(dict(chain=3,extend=4,reel=5,latch=1,stun=1)[k]):
     start=.003+i*(.029 if k=='reel' else .041)
     for h in (870,1670,2100,3300):tone(start,h*rng.uniform(.9,1.1),.027,.26)
     hiss(start,.012,.52,2)
    if k=='latch':tone(.01,260,.05,1.1,-1520)
    if k=='chain':hiss(0,.067,.52,10);tone(.01,362,.066,.52,-1044)
    if k=='stun':tone(.016,1470,.081,.47,-45);tone(.02,1910,.055,.35)
 save(k,g,y)
for k,line,g in [('edge','Yield.',.40),('sword','One more.',.47),('chain','Come here.',.51),('frenzy','I am still standing.',.58)]:
 af='silenceremove=start_periods=1:start_threshold=-48dB,asetrate=14900,aresample=22050,highpass=f=83,acompressor=threshold=.09:ratio=3:makeup=1.8,aecho=.85:.9:28|53:.14|.08,alimiter=limit=.89:level=0'
 y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','lavfi','-i','flite=text='+line+':voice=awb','-af',af,'-ac','1','-ar','22050','-f','f32le','-']),'<f4')
 y=y[:np.where(abs(y)>.006)[0][-1]+880]
 if len(y)>RATE*.97:
    y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','f32le','-ar','22050','-ac','1','-i','-','-af',f'atempo={len(y)/(RATE*.93)}','-f','f32le','-'],input=y.tobytes()),'<f4')
 save('voice_'+k,g,y)
with wave.open(str(D/'Blood_Knight_Audio.wav'),'wb') as w:
 w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((np.concatenate(aud)*32767).astype('<i2').tobytes())
with open(D/'Audio.csv','w',newline='') as f:
 w=csv.writer(f);w.writerow(['cue','seconds','gain','peak','RMS']);w.writerows(rows)
p.write_text(json.dumps(m,indent=2)+'\n')
