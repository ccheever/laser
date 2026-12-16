"""Verify the recording, projection and persistent notification replays."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile

import run
from run import home, here, base, core, laser

mode=sys.argv[1]
root=Path.cwd()
manifest=here/'sweeps.json'
saved=home/'evidence.json'
checks={
    'attempt':[('if not gc_frames_record(', 'if false and not gc_frames_record('),
               ('take: not proof','take: true')],
    'publication':[('if gc_held_changed(item:, other: old','if false and gc_held_changed(item:, other: old'),
                   ('if not gc_projection_publish(', 'if false and not gc_projection_publish(')],
    'pending_owner':[('return pair.even+1','return 1')],
}

def results(name):
    def rows(path):
        with path.open() as f:
            data=list(csv.DictReader(f,delimiter='\t'))
        assert 0<len(data)<=40
        assert all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in data)
        return data
    def key(r):
        return r['file'],r['line'],r['was'],r['became']
    first=rows(here/'initial'/(name+'.tsv'))
    final=rows(here/(name+'.tsv'))
    assert list(map(key,first))==list(map(key,final))
    with (home/'mutation-survivors.tsv').open() as f:
        reasons={key(r):r['reason'] for r in csv.DictReader(f,delimiter='\t') if r['file']==name+'.lsrk'}
    survivors=[key(r) for r in final if r['result']=='SURVIVED']
    assert set(survivors)==set(reasons) and all(reasons.values()),name
    return dict(sampled=len(final),initially_refused=sum(r['result']=='refused' for r in first),
                refused=len(final)-len(survivors),equivalent=len(survivors)),reasons

def digest(name,src,reasons):
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    h.update(src.encode())
    h.update(json.dumps(sorted(reasons.items())).encode())
    paths=[here/'run.py',here/'stock.py',here/'check.py',here.parent/'wasm.mjs',
           here/'initial'/(name+'.tsv'),here/(name+'.tsv'),here/(name+'.lsrk'),
           home/(name+'.lsrk'),here/'word.lsrk',*sorted(Path.cwd().glob('*.lsrk'))]
    if name=='pending_owner': paths.extend([here/'short_owner.lsrk',home/'oracle/adapter/notices.py'])
    if name=='publication': paths.extend([here/'short_projection.lsrk',base/'shape.py'])
    if name=='attempt': paths.append(here.parent/'outside.txt')
    for part in dict(attempt=['recording','breaks'],publication=['projection','held'],pending_owner=['breaks'])[name]:
        for suffix in ('-input.txt','.txt','_fixture.py','.rs','_provider.py'):
            path=base/(part+suffix)
            if path.exists(): paths.append(path)
    for path in paths:
        h.update(path.name.encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()

def refuse(name,src):
    observed=[]
    target=Path('wasm.lsrk' if name=='pending_owner' else name+'.lsrk')
    original=target.read_text()
    for before,after in checks[name]:
        assert original.count(before)==1
        target.write_text(original.replace(before,after))
        try:
            sp.run([laser,'build','wasm.lsrk','--target=wasm32','--dev','--lean','-o','tests.wasm'],check=True)
            test=sp.run(['node',here.parent/'wasm.mjs',str(src.count('pub fn test_gc_frames_'))],capture_output=True,text=True)
            hit=re.search(r'AssertionError \[ERR_ASSERTION\]: laser_(test_gc_frames_\w+)',test.stderr)
            assert test.returncode and hit,(name,test.stderr)
            line=next(i for i,s in enumerate((home/(name+'.lsrk')).read_text().splitlines(),1) if before in s)
            observed.append(dict(file=name+'.lsrk',line=line,was=before,became=after,witness=hit[1]))
        finally:
            target.write_text(original)
    return observed

rollup={}
witnesses=[]
if mode=='check':
    stock=Path(tempfile.mkdtemp(dir=root))
    sp.run([sys.executable,'-B',here/'stock.py'],cwd=stock,check=True)
for name in checks:
    os.chdir(tempfile.mkdtemp(dir=root,prefix='session-'+name+'.'))
    src=run.stage(name)
    sample,reasons=results(name)
    rollup[name]=dict(sha256=digest(name,src,reasons),sample=sample,
                      tests=src.count('pub fn test_gc_frames_')+int(name!='attempt'))
    if mode in ('check','build','session'):
        run.replay(src,False)
        if mode!='build':
            witnesses.extend(refuse(name,src))
        run.pressure(name,src,False)
os.chdir(root)
if mode=='--record':
    manifest.write_text(json.dumps(rollup,indent=2)+'\n')
    sys.exit()
if json.loads(manifest.read_text())!=rollup:
    sys.exit('Session mutation inputs changed. Check the providers and repeat the affected sample.')
if mode=='inputs':
    evidence=json.loads(saved.read_text())['rungs']
    if evidence['2'].get('session')!=rollup:
        sys.exit('Session evidence changed')
    if evidence['3'].get('notification_methods')!=['notice_create','notice_new','notice_update'] or not evidence['3'].get('substituted_slot_refused'):
        sys.exit('Missing notification controls')
if mode=='check':
    path=root/'evidence.json'
    data=json.loads(path.read_text())
    r=data['rungs']['2']
    r['session']=rollup
    r['tests']+=sum(v['tests'] for v in rollup.values())
    r['witnesses'].extend(witnesses)
    r['mutations_refused']+=len(witnesses)
    r['commands'].append('python3 -B oracle/session/check.py check')
    path.write_text(json.dumps(data,indent=2)+'\n')
print('Frames session sweep inputs verified.',len(witnesses),'live session controls refused.')
