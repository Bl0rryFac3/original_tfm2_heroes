"""Read-only comparison. python verify_pair.py INSTALL.zip SOURCE.zip [--version 1.13.0]"""
import argparse, hashlib, json, stat, zipfile, pathlib
from pathlib import PurePosixPath
def fail(msg):
    raise SystemExit(msg)
def hashes(path):
    sha=hashlib.sha256()
    with open(path,'rb') as f:
        while chunk:=f.read(4*1024*1024):
            sha.update(chunk)
    print(pathlib.Path(path).name, 'SHA256',sha.hexdigest())
def check(z):
    names=set()
    for f in z.infolist():
        p=f.filename
        if ('\\' in p or ':' in p or '..' in PurePosixPath(p).parts or p.startswith('/')
            or p.casefold() in names or stat.S_ISLNK(f.external_attr>>16)
            or str(PurePosixPath(p))!=p.rstrip('/')):
            fail('Inspect unsafe or duplicate path '+p)
        names.add(p.casefold())
    if z.testzip() is not None: fail('CRC check failed')
    return {n.filename for n in z.infolist() if not n.is_dir()}
def main():
    a=argparse.ArgumentParser(description=__doc__)
    a.add_argument('install');a.add_argument('source');a.add_argument('--version')
    x=a.parse_args()
    for path in (x.install,x.source):hashes(path)
    mod='original_tfm2_heroes'
    with zipfile.ZipFile(x.install) as z, zipfile.ZipFile(x.source) as s:
        live,src=check(z),check(s)
        for n in live:
            if not n.startswith(mod+'/') or n.lower().endswith(('.exe','.log','.game_data','.zip','.raw','.rs','.py','.pdb','steam_api64.dll')):
                fail('Unexpected runtime member '+n)
        info=json.loads(z.read(mod+'/mod.mod_info'))
        if info['author']!='Bl0rryFac3' or info['mod_id']!=mod or info['mod_type']!='native':fail('Manifest mismatch')
        if x.version and x.version!=info['version']:fail('Version mismatch')
        roots=[n[:-len('native/Cargo.toml')] for n in src if n.endswith('native/Cargo.toml')]
        if len(roots)!=1:fail('Expect one native project in full source')
        pre=roots[0]
        for n in ('native/src/lib.rs','native/Cargo.lock','tools/build.sh'):
            if pre+n not in src:fail('Missing source component '+n)
        mirror={n[len(pre):] for n in src if n.startswith(pre+mod+'/')}
        if live!=mirror:fail('Tree mismatch '+str(sorted(live^mirror)[:10]))
        for n in sorted(live):
            if s.read(pre+n)!=z.read(n): fail('Byte mismatch '+n)
        dll=z.read(mod+'/'+mod+'.dll')
        if not dll.startswith(b'MZ'):fail('No PE signature')
        pe=int.from_bytes(dll[60:64],'little')
        if dll[pe:pe+6]!=b'PE\0\0\x64\x86':fail('Not Windows x64')
        for marker in (b'gravity.log',b'gm_fixture',b'biker.log',b'bi_fixture',b'xeno.log',b'xe_fixture',b'go.log',b'go_fixture',b'go_cal',b'archmage.log',b'am_fixture',b'brew.log',b'mangtae-combat.log',b'lab setup',b'brew_probe',b'librarian.log',b'lb_fixture',b'blood.log',b'bk_trial',b'soul.log',b'trial_sync',b'test_guard',b'ace_lab'):
            if marker in dll:fail('Review debug marker '+repr(marker))
        ids=sorted(json.loads(z.read(n))['id'] for n in live if n.endswith('.data_champion'))
        print('Matched',info['version'],len(live),'runtime files and',len(src),'source files',ids)
if __name__=='__main__':main()
