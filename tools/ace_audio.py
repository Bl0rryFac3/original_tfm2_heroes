"""Original procedural baseball effects and CMU Flite RMS spoken cues."""
from mangtae_audio import register,MOD,RATE
import subprocess,json,wave,csv
import numpy as np
from pathlib import Path
D=MOD.parent/'docs/ace'
p=MOD/'mod.override_info';m=json.loads(p.read_text())
rng=np.random.default_rng(52024)
aud=[];rows=[]
def save(k,gain,y):
    y=y-y.mean()
    y[:32]*=np.linspace(0,1,32)
    y[-330:]*=np.linspace(1,0,330)
    y*=.79/max(abs(y))
    assert len(y)<RATE
    with wave.open(str(register("ac_"+k,gain,m)),'wb') as w:
        w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((y*32767).astype('<i2').tobytes())
    rows.append([k,round(len(y)/RATE,3),gain,round(max(abs(y)),3),round(float(np.sqrt(np.mean(y*y))),4)])
    aud.extend([y*gain,np.zeros(int(RATE*.30))])
for k,sec,g in [('pitch',.215,.29),('pop',.17,.28),('power',.246,.32),('gain',.43,.36),('play',.46,.4),('three',.53,.39),('split',.255,.32),('perfect',.96,.47)]:
    t=np.arange(round(RATE*sec))/RATE
    y=np.zeros_like(t)
    def click(dt,f,l,v,fall=0):
        x=(t-dt).clip(0)
        y[:]+=v*np.exp(-x/l)*np.sin(2*np.pi*(f*x+fall*x*x*.5))*np.minimum(1,x*850)
    def air(dt,l,v,n=4):
        x=(t-dt).clip(0);noise=np.convolve(rng.standard_normal(len(t)),np.ones(n)/np.sqrt(n),'same')
        y[:]+=noise*v*np.exp(-x/l)*np.minimum(1,x*160)
    if k in ('pitch','split','play'):
        for j in range(1+(k=='split')):
            air(.013+j*.064,.053,.48,10)
            click(.015+j*.064,720+170*j,.041,.33,-2200)
        if k=='play':
            for j,f in enumerate([587,880,1174]):click(.035+.06*j,f,.085,.7)
    if k in ('pop','power','three','perfect'):
        for j in range(3 if k=='three' else 1):
            a=j*.078
            air(a,.011,.48,2);air(a+.006,.022,.25,13)
            click(a,186+21*j,.034,.94,-670);click(a+.004,990,.013,.35)
        if k=='power':click(.01,464,.065,.47,2250)
    if k in ('gain','three','perfect'):
        for i,f in enumerate([523,659,784,1046] if k=='perfect' else [784,1175]):
            a=(.21 if k=='three' else .028)+i*(.09 if k=='perfect' else .072)
            for j,v in enumerate([.43,.125,.052]):click(a,f*(1+j),.102,v)
    if k=='perfect':
        air(.06,.47,.15,18)
        for j in range(28):click(rng.uniform(.04,.23),rng.uniform(370,600),.26,.026,rng.uniform(-190,155))
    save(k,g,y)
for k,line,rate,gain in [('pitch','Strike!',18500,.39),('play','Play ball!',17900,.48),('three','Three up. Three down!',18200,.50),('perfect','Strike them out!',18300,.55)]:
    af=f'silenceremove=start_periods=1:start_threshold=-50dB,asetrate={rate},aresample=22050,highpass=f=95,acompressor=threshold=0.087:ratio=3:makeup=1.7,alimiter=limit=.85:level=0'
    y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','lavfi','-i','flite=text='+line+':voice=rms','-af',af,'-ac','1','-ar','22050','-f','f32le','-']),'<f4')
    y=y[:np.where(abs(y)>.007)[0][-1]+860]
    if len(y)>RATE*.953:
        y=np.frombuffer(subprocess.check_output(['ffmpeg','-loglevel','error','-f','f32le','-ar','22050','-ac','1','-i','-','-af',f'atempo={len(y)/(RATE*.925)}','-f','f32le','-'],input=y.tobytes()),'<f4')
    save('voice_'+k,gain,y)
with wave.open(str(D/'Ace_Audio.wav'),'wb') as w:
    w.setparams((1,2,RATE,0,'NONE',''));w.writeframes((np.concatenate(aud)*32767).astype('<i2').tobytes())
with open(D/'Audio.csv','w',newline='') as f:
    w=csv.writer(f);w.writerow(['cue','seconds','gain','peak','RMS']);w.writerows(rows)
p.write_text(json.dumps(m,indent=2)+'\n')
