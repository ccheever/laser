"""Sweep changed fixture modules only, using their fixed Wasm vectors first."""
import hashlib
import json
from pathlib import Path
import re
import shlex
import shutil
import subprocess


def sweep(d,folder,name,pin,test):
    root=d/'faults'
    root.mkdir(exist_ok=True)
    for f in ['prelude','client.lsrk','rows.lsrk',name]:
        shutil.copyfile(d/f,root/f)
    shutil.copyfile('oracle/wasm.mjs',root/'wasm.mjs')
    assemble='cat prelude '+name+' > engine.lsrk && '
    fast=assemble+'"$LASER" build client.lsrk --lean --release --target=wasm32 -o client.wasm && node wasm.mjs client'
    full=assemble+'"$LASER" '+shlex.join(test)
    inputs={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in
            sorted([*root.iterdir(),d/'vectors.tsv',Path(__file__)])}
    key=dict(pin=pin,inputs=inputs,fast=fast,full=full)
    cache=folder/'sweep.json'
    if cache.exists():
        old=json.loads(cache.read_text())
        if old['key']==key:
            return old
    log=d/'faults.tsv'
    args=['kmutate',name,'--root','.','--max','40','--jobs','2','--fast',fast,'--run',full,'--out',str(log)]
    proc=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (d/'sweep.log').write_text(proc.stdout)
    print(proc.stdout[-500:],flush=True)
    summary,=[s for s in proc.stdout.splitlines() if ' seeded, ' in s]
    assert re.search(r'0 timed out, \d+ SURVIVED',summary),summary
    result=dict(key=key,summary=summary)
    import csv
    with log.open() as stream:
        found=sorted([row[k] for k in ('file','line','was','became')] for row in csv.DictReader(stream,delimiter='\t') if row['result']=='SURVIVED')
    with Path('mutation-survivors.tsv').open() as stream:
        allowed=sorted([Path(row['file']).name,row['line'],row['was'],row['became']] for row in csv.DictReader(stream,delimiter='\t') if Path(row['file']).parent==folder)
    result['equivalent']=found
    if found!=allowed or (proc.returncode and not found):
        print(log.read_text(),flush=True)
        raise AssertionError(summary)
    (d/'sweep.json').write_text(json.dumps(result,indent=2)+'\n')
    return result
