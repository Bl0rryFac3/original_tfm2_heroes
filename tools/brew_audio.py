"""Render original short cues and a local English voice using CMU Flite."""
from mangtae_audio import register,MOD,RATE
import json,subprocess,wave
import numpy as np
p=MOD/'mod.override_info'
b=json.loads(p.read_text())
rng=np.random.default_rng(147)
for key,length,gain in [('mug',.28,.34),('pour',.52,.41),('grill',.62,.38),('clink',.87,.48)]:
    t=np.arange(round(RATE*length))/RATE
    mix=np.zeros_like(t)
    def bell(at,f,a,tail):
        x=np.maximum(0,t-at)
        mix[:]+=a*np.sin(2*np.pi*f*x)*np.exp(-x/tail)*np.minimum(1,1300*x)
    def gust(at,a,tail,smooth=1):
        x=np.maximum(0,t-at)
        n=np.convolve(rng.normal(size=len(t)),np.ones(smooth)/np.sqrt(smooth),'same')
        mix[:]+=a*n*np.exp(-x/tail)*np.minimum(1,180*x)
    if key=='mug':
        gust(0,.27,.046,13);bell(.016,149,.95,.053);gust(.013,.29,.02)
        for f in (795,1220,2233):bell(.014,f,.25,.05)
    if key=='pour':
        gust(0,.18,.13,6)
        for i in range(20):bell(i*.014,rng.uniform(420,1270),.17,.018)
    if key=='grill':
        gust(0,.2,.195)
        for at in rng.random(21)*.29:gust(at,.25,.006)
        bell(.04,287,.42,.074);bell(.132,1110,.21,.22);bell(.149,1665,.18,.23)
    if key in ('grill','pour'):
        bell(.04,659,.24,.14);bell(.10,988,.31,.13);bell(.16,1318,.22,.13)
    if key=='clink':
        for at,k in [(0,1),(.033,1.22)]:
            gust(at,.24,.028);bell(at,330*k,.67,.095)
            for f,a in [(975,.54),(1552,.28),(2551,.25),(3908,.09)]:bell(at,f*k,a,.175)
        gust(.05,.13,.23,8)
        for i,f in enumerate([523,659,784,1046,1318,1568]):bell(.075+i*.036,f,.16,.145)
    mix*=np.clip((length-t)/.055,0,1);mix*=.78/max(abs(mix))
    with wave.open(str(register('bm_'+key,gain,b)),'wb') as out:
        out.setparams((1,2,RATE,0,'NONE',''));out.writeframes((mix*32767).astype('<i2').tobytes())
for k,phrase,pitch,g in [('swing','Hah!',17200,.36),('beer','Fresh from the barrel!',15850,.49),('meal','Eat up, my friend!',15900,.48),('cheers','Drinks are on me!',16250,.57)]:
    dest=register('bm_voice_'+k,g,b)
    sp='flite=text='+phrase.replace(',',r'\,')+':voice=awb'
    af=f'silenceremove=start_periods=1:start_threshold=-49dB,asetrate={pitch},aresample=22050,highpass=f=87,atempo=1.04,acompressor=threshold=0.10:ratio=2.3:makeup=1.55,alimiter=limit=0.77:level=0'
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','lavfi','-i',sp,'-af',af,'-ar','22050','-ac','1',str(dest)],check=True)
    with wave.open(str(dest)) as w:print(k,w.getnframes()/RATE)
p.write_text(json.dumps(b,indent=2)+'\n')
