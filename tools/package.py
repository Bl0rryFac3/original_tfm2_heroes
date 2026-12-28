"""Only package installed game assets, never test code, game files or logs."""
from pathlib import Path
import json,zipfile
r=Path(__file__).resolve().parents[1]
mod=r/'original_tfm2_heroes';d=json.loads((mod/'mod.mod_info').read_text())
assert d['author']=='Bl0rryFac3' and mod.name==d['mod_id']
dll=(mod/(mod.name+'.dll')).read_bytes()
assert all(k not in dll for k in (b'gravity.log',b'gm_fixture',b'biker.log',b'bi_fixture',b'xeno.log',b'xe_fixture',b'go.log',b'go_fixture',b'go_cal',b'archmage.log',b'am_fixture',b'ace.log',b'ace lab setup',b'brew.log',b'mangtae-combat.log',b'lab setup',b'brew_probe',b'librarian.log',b'lb_fixture',b'blood.log',b'bk_trial',b'soul.log',b'trial_sync',b'test_guard'))
out=r/'builds';out.mkdir(exist_ok=True)
path=out/(mod.name+'_v'+d['version']+'.zip')
with zipfile.ZipFile(path,'w',8,compresslevel=9) as z:
    for p in sorted(mod.rglob('*')):
        if not p.is_file():continue
        assert not p.is_symlink() and p.suffix not in ('.exe','.log','.game_data','.zip','.raw','.py','.rs') and p.name!='steam_api64.dll'
        z.write(p,p.relative_to(r))
with zipfile.ZipFile(path) as z:
    assert z.testzip() is None
    assert all(z.read(n)==(r/n).read_bytes() for n in z.namelist())
    print(len(z.namelist()),'verified runtime files',path.name)
