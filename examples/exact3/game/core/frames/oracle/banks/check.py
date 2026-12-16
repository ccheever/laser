"""Reproduce the Frames runs of the lead's nine providers and the live owners."""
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
from run import home, here, base
import directories
import run_owner

mode=sys.argv[1]
root=Path.cwd()
manifest=here/'sweeps.json'
fixtures='pieces runindex wake summary markcache scopetable depusers scopeloans roots'.split()
changes={
    'live_run':('result[0]=as_u64(slot)','result[0]=0'),
    'run_loans':('if order==4: next[0]=c.at','if order==4: next[0]=0'),
    'live_pages':('sizes[0]=active.len','sizes[0]=0'),
    'live_users':('work[0]=walk.probes','work[0]=0'),
}

def sample(name):
    def read(path):
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==40
        assert all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in rows)
        return rows
    def key(r):
        return r['file'],r['line'],r['was'],r['became']
    first=read(here/'initial'/(name+'.tsv'))
    final=read(here/(name+'.tsv'))
    assert list(map(key,first))==list(map(key,final))
    with (home/'mutation-survivors.tsv').open() as f:
        reasons={key(r):r['reason'] for r in csv.DictReader(f,delimiter='\t') if r['file']==name+'.lsrk'}
    survivors=[key(r) for r in final if r['result']=='SURVIVED']
    assert set(survivors)==set(reasons) and all(reasons.values()),name
    return dict(sampled=len(final),initially_refused=sum(r['result']=='refused' for r in first),
                refused=len(final)-len(survivors),equivalent=len(survivors)),sorted(reasons.items())

def digest(h,paths):
    for path in paths:
        h.update(path.name.encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())

def refuse(name,n):
    before,after=changes[name]
    target=Path('wasm.lsrk')
    original=target.read_text()
    assert original.count(before)==1
    target.write_text(original.replace(before,after))
    try:
        sp.run([os.environ['LASER'],'build',target,'--target=wasm32','--dev','--lean','-o','tests.wasm'],check=True)
        test=sp.run(['node',here.parent/'wasm.mjs',str(n)],capture_output=True,text=True)
        hit=re.search(r'AssertionError \[ERR_ASSERTION\]: laser_(test_gc_frames_\w+)',test.stderr)
        assert test.returncode and hit,(name,test.stderr)
        file=home/(name+'.lsrk')
        line,=[i for i,s in enumerate(file.read_text().splitlines(),1) if before in s]
        return dict(file=file.name,line=line,was=before,became=after,witness=hit[1])
    finally:
        target.write_text(original)

def controls(r):
    dirs=[group+'_'+n for group,ops in directories.methods.items() for n in ['new','create']+ops]
    assert r['directory_methods']==dirs and r['directory_substitutions']==8
    assert r['run_methods']==['run_'+n for n in run_owner.methods] and r['run_substitutions']==3
    assert {'gc_read_contains','gc_frames_piece','gc_frames_pair','gc_frames_outside_due'}<=set(r['runtime_entries'])
    assert r['bypasses_refused']==r['answer_substitutions_refused']==len(r['runtime_entries'])

if mode=='check':
    sp.run([sys.executable,'-B',here/'stock.py',*fixtures],cwd=tempfile.mkdtemp(dir=root),check=True)
common=hashlib.sha256(os.environ['K_PIN'].encode())
digest(common,[*sorted(here.glob('*.py')),*sorted(here.glob('*.lsrk')),here.parent/'wasm.mjs',
               here.parent/'session/run.py',here.parent/'session/word.lsrk',
               here.parent/'adapter/run_owner.py',here.parent/'adapter/directories.py',
               here.parent/'fixes.txt',here.parent/'fold.txt',base/'recording_provider.py'])
for name in fixtures:
    for suffix in ('-input.txt','.txt','_fixture.py','.rs','_provider.py'):
        path=base/(name+suffix)
        if path.exists(): digest(common,[path])
words={name:len((base/(name+'.txt')).read_text().split()) for name in fixtures}
rollup={}
witnesses=[]
# live_run streams the runindex fixture directly through the native owner.
for name in [*changes,'mixed',*(n for n in fixtures if n!='runindex')]:
    os.chdir(tempfile.mkdtemp(dir=root,prefix='banks-'+name+'.'))
    h=common.copy()
    row=rollup[name]=dict(tests=0)
    if name in changes:
        row['sample'],reasons=sample(name)
        h.update(json.dumps(reasons).encode())
        digest(h,[here/'initial'/(name+'.tsv'),here/(name+'.tsv'),home/(name+'.lsrk')])
    graphs=list(run.graphs(name))
    digest(h,sorted(Path.cwd().glob('*.lsrk')))
    for label,src in graphs:
        h.update(label.encode()+b'\0'+src.encode())
        n=src.count('pub fn test_gc_frames_')
        row['tests']+=n
        if mode in ('check','build','banks'):
            print('Frames',label,flush=True)
            run.replay(src,False)
            if mode!='build' and label in changes:
                witnesses.append(refuse(label,n))
    row['sha256']=h.hexdigest()
os.chdir(root)
if mode=='--record':
    manifest.write_text(json.dumps(rollup,indent=2)+'\n')
    sys.exit()
if json.loads(manifest.read_text())!=rollup:
    sys.exit('Frames provider inputs changed. Check the providers and repeat the affected sample.')
if mode=='inputs':
    evidence=json.loads((home/'evidence.json').read_text())['rungs']
    assert evidence['2']['banks']==rollup and evidence['2']['bank_words']==words
    controls(evidence['3'])
if mode=='check':
    path=root/'evidence.json'
    data=json.loads(path.read_text())
    controls(data['rungs']['3'])
    r=data['rungs']['2']
    r['banks']=rollup
    r['bank_words']=words
    r['tests']+=sum(v['tests'] for v in rollup.values())
    r['witnesses'].extend(witnesses)
    r['mutations_refused']+=len(witnesses)
    r['commands'].append('python3 -B oracle/banks/check.py check')
    path.write_text(json.dumps(data,indent=2)+'\n')
print('Frames provider inputs verified.',len(witnesses),'changed answers refused.')
