"""One reproducible sample per group-owned production file."""
from pathlib import Path as P
from collections import Counter
import csv, hashlib, os, shlex, shutil, subprocess

def sources():
    return [p for p in P('order').read_text().splitlines() if '/' not in p]

def command(name,folder=P('$TMPDIR/mutations')):
    run='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py'
    return ['kmutate',name,'--root','.', '--jobs','2','--max','40','--seed','1055','--out',str(folder/(name+'.tsv')),'--run',run]

def record(stage,folder,name):
    assert (folder/name).read_bytes()==P(name).read_bytes()
    with (folder/(name+'.tsv')).open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    counts=Counter(r['result'] for r in rows)
    with P('mutation-survivors.tsv').open() as f:
        allowed=list(csv.DictReader(f,delimiter='\t'))
    key=lambda r: tuple(r[k] for k in ('file','line','class','was','became'))
    assert rows and set(counts)<={'refused','SURVIVED'}
    assert all(r['reason'] for r in allowed)
    assert {key(r) for r in rows if r['result']=='SURVIVED'} == {key(r) for r in allowed if r['file']==name},counts
    dest=P('oracle/mutations')/(name+'.tsv')
    dest.parent.mkdir(exist_ok=True)
    shutil.copyfile(folder/dest.name,dest)
    stage['commands'].append('STYLE_TYPES="$(realpath ../types.lsrk)" STYLE_EDIT='+name+' '+shlex.join(command(name)).replace("'$TMPDIR/mutations/"+name+".tsv'",'"$TMPDIR/mutations/'+name+'.tsv"'))
    stage[name]=dict(counts,source_sha256=hashlib.sha256(P(name).read_bytes()).hexdigest(),log=str(dest))

def audit(stage,work,files):
    folder=work/'mutations'
    folder.mkdir(exist_ok=True)
    for name in files:
        shutil.copyfile(name,folder/name)
    for name in files:
        (folder/(name+'.tsv')).unlink(missing_ok=True)
        env=dict(os.environ,STYLE_TYPES=str(P('../types.lsrk').resolve()),STYLE_EDIT=name)
        proc=subprocess.run(command(name,folder),env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(proc.stdout[-1800:],flush=True)
        assert proc.returncode in (0,1)
        record(stage,folder,name)
