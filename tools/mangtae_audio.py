"""Render original Mangtae wicker, spectral and synthetic voice cues."""

from array import array
import json
import math
from pathlib import Path
import random
import subprocess
import wave

MOD = Path(__file__).resolve().parents[1] / "original_tfm2_heroes"
SFX = MOD / "sound/sfx"
RATE = 22050


def register(name, gain, overrides):
    clip = name + "_clip"
    spec = {"plays": [{"delay": 0, "clip": clip, "volume": gain}]}
    (SFX / f"{name}.sound_info").write_text(json.dumps(spec, indent=2) + "\n")
    for resource in (name, clip):
        overrides["asset/base/sound/sfx/" + resource] = {
            "type": "override", "remapping": "asset/original_tfm2_heroes/sound/sfx/" + resource,
        }
    return SFX / f"{clip}.wav"


def wicker(name, dest, seconds, pitch, grit, transients):
    rng = random.Random(name)
    noise = previous = phase = 0.0
    samples = array("h")
    for i in range(round(seconds * RATE)):
        t = i / RATE
        noise = 0.65 * noise + 0.35 * rng.uniform(-1, 1)
        phase += 2 * math.pi * pitch * (0.42 + 0.58 * (1 - t / seconds) ** 2) / RATE
        click = sum(math.exp(-43 * (t - hit)) for hit in transients if t >= hit)
        grain = noise * 0.8 + (noise - previous) * 0.25
        previous = noise
        body = math.sin(phase) * 0.43 + math.sin(phase * 2.7) * 0.17
        tail = min(1.0, t * 60) * (1 - t / seconds) ** 1.5
        signal = tail * (grain * grit * (0.7 + click * 0.5) + body * (1 - grit))
        samples.append(round(27000 * signal))
    with wave.open(str(dest), "wb") as out:
        out.setparams((1, 2, RATE, 0, "NONE", ""))
        out.writeframes(samples.tobytes())


if __name__ == "__main__":
    path = MOD / "mod.override_info"
    bindings = json.loads(path.read_text())
    for cue, length, pitch, grit, accents, gain in (
        ("wicker_hit", .16, 185, .79, (0, .013), .35),
        ("rope", .22, 357, .84, (0, .058, .11), .38),
        ("rattle_sfx", .31, 224, .9, (.015, .062, .104, .15), .35),
        ("burden_sfx", .26, 483, .18, (0,), .26),
        ("capture_sfx", .36, 275, .57, (0, .11, .16), .47),
        ("release_sfx", .42, 169, .48, (0, .093), .50),
    ):
        key = "mt_" + cue
        wicker(key, register(key, gain, bindings), length, pitch, grit, accents)

    for cue, words, gain in (
        ("basic", "Hah", .43), ("q", "Come here", .49),
        ("w", "Hear them", .48), ("r", "Into the sack", .54),
    ):
        dest = register("mt_voice_" + cue, gain, bindings)
        subprocess.run([
            "ffmpeg", "-loglevel", "error", "-y", "-f", "lavfi", "-i",
            f"flite=text='{words}':voice=awb",
            "-af", "silenceremove=start_periods=1:start_threshold=-48dB,asetrate=14900,"
                   "aresample=22050,highpass=f=112,lowpass=f=3700,atempo=1.16,"
                   "aecho=0.75:0.40:48:0.22,atrim=duration=0.99,afade=t=out:st=0.87:d=0.12",
            "-ar", str(RATE), "-ac", "1", str(dest),
        ], check=True)
    path.write_text(json.dumps(bindings, indent=2) + "\n")
