"""Render the original mono PCM cues. Requires FFmpeg with flite support."""
import json
import math
from pathlib import Path
import random
import subprocess
import wave
from array import array

mod = Path(__file__).resolve().parents[1] / "original_tfm2_heroes"
folder = mod / "sound/sfx"
overrides = json.loads((mod/"mod.override_info").read_text())
rate = 22050
def register(key, gain):
    clip = key + "_clip"
    (folder / (key + ".sound_info")).write_text(json.dumps({"plays":[{"delay":0,"clip":clip,"volume":gain}]}, indent=2)+"\n")
    for name in (key,clip):
        overrides["asset/base/sound/sfx/"+name] = {"type":"override","remapping":"asset/original_tfm2_heroes/sound/sfx/"+name}
    return folder/(clip+".wav")

for key, duration, low, high, grit in [
    ("swipe",.15,630,125,.65),("gain",.32,430,880,.05),
    ("depart",.19,740,180,.4),("arrive",.23,200,700,.33),
    ("touch",.27,580,110,.22),("entry",.34,750,105,.45),
    ("hold",.31,130,108,.10),("release",.33,180,930,.62)]:
    rng = random.Random(key)
    phase = noise = 0
    samples = array("h")
    for i in range(int(rate*duration)):
        t = i/(rate*duration)
        phase += 2*math.pi*(low+(high-low)*t)/rate
        noise = .72*noise+.28*rng.uniform(-1,1)
        env = min(1,t*14)*(1-t)**1.3
        value = (math.sin(phase)+.22*math.sin(2.02*phase))*(1-grit)*.33 + noise*grit
        samples.append(round(22000*value*env))
    with wave.open(str(register("mg_"+key,.42)), "wb") as w:
        w.setparams((1,2,rate,0,"NONE","")); w.writeframes(samples.tobytes())
for key, line in {"basic":"Ah","blink":"Behind you","touch":"So cold","possess":"Mine"}.items():
    subprocess.run(["ffmpeg","-loglevel","error","-y","-f","lavfi","-i",
        f"flite=text='{line}':voice=slt","-af",
        "silenceremove=start_periods=1:start_threshold=-55dB,highpass=f=210,lowpass=f=3800,aecho=0.7:0.25:42:0.22,atrim=duration=0.99,afade=t=out:st=0.91:d=0.08",
        "-ar",str(rate),"-ac","1",str(register("mg_voice_"+key,.56))],check=True)
(mod/"mod.override_info").write_text(json.dumps(overrides,indent=2)+"\n")
