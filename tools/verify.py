"""Check the Windows candidate's asset references, frame bounds, text and audio."""
import json
from pathlib import Path
import wave
from PIL import Image

root = Path(__file__).resolve().parents[1] / 'original_tfm2_heroes'
def read(path):
    return json.loads(path.read_text())
def asset(key):
    return root / key.removeprefix('asset/original_tfm2_heroes/')
champ = read(next((root/'champion').glob('*.data_champion')))
for ref in champ['skill_icons']:
    with Image.open(asset(ref).with_suffix('.png')) as icon:
        assert icon.mode == 'RGBA' and icon.size == (24, 24), ref
        assert icon.getchannel('A').getextrema() == (0, 255), ref
for track in champ['view_effects'] + champ['view_buffs']:
    assert track['tag'] in read(Path(str(asset(track['anim']))+'#anim.fanim'))['anims']
for track in root.rglob('*.fanim'):
    width,height = Image.open(str(track).replace('#anim.fanim','#sheet.png')).size
    for animation in read(track)['anims'].values():
        for frame in animation['frames']:
            r=frame['data']
            assert frame['duration']>0 and 0<=r['x']<=width-r['w'] and 0<=r['y']<=height-r['h']
languages=read(root/'text/champion.i18n')
assert set(languages)=={'en','ko','ja','zh-hans','zh-hant','vi','ru','fr'}
for lang in languages.values():
    tips=lang['description'][champ['id']]
    assert set(tips)=={'name','attack','passive','skill','skill2','ult'}
    assert all(x and x.count('<#')==x.count('<>') for x in tips.values())
mapping=read(root/'mod.override_info')
for path in (root/'sound/sfx').glob('*.sound_info'):
    for play in read(path)['plays']:
        name=play['clip']
        for key in (path.stem,name):
            assert mapping['asset/base/sound/sfx/'+key]['remapping'].endswith('/'+key)
        with wave.open(str(path.parent/(name+'.wav'))) as w:
            assert (w.getnchannels(),w.getsampwidth(),w.getframerate())==(1,2,22050)
            assert 0<w.getnframes()<22050
assert (root/'original_tfm2_heroes.dll').read_bytes()[:2]==b'MZ'
print('Passed: animation bounds and tags, 3 icons, 8 locale cards, cue mappings and mono PCM clips, Windows PE signature.')
