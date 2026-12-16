"""Validate the frozen replay and sweep only added, independent modules."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from fault import exercise, inputs
sys.path.insert(0,'../oracle')
import group, sweep
from test_report import validate

cases=Path('oracle/cases')
order=Path('sources.order').read_text().splitlines()
added=[Path(name).stem for name in order if (cases/name).exists()]
sha=lambda data:hashlib.sha256(data).hexdigest()

def baseline():
    # Reconstruct the exact original translation unit and its manifest.
    # Extra files have their own receipts and no calls from this prefix.
    old=json.loads(sweep.receipt.read_text())
    first=len(order)-len(added)
    assert order[first:]==[name+'.lsrk' for name in added]
    prefix='\n'.join(order[:first])+'\n'
    assert sha(prefix.encode())==old['hashes']['passes/sources.order']
    import re
    unit=group.source(Path.cwd())
    for name in reversed(added):
        tail='\n'+re.sub('^from .*','',Path(name+'.lsrk').read_text(),flags=re.M)
        assert unit.endswith(tail)
        unit=unit[:-len(tail)]
    assert sha(unit.encode())==old['unit']
    for key,value in old['hashes'].items():
        if key!='passes/sources.order': assert sha((Path('..')/key).read_bytes())==value,key
    assert old['compiler']==os.environ['LASER_PIN']
    with sweep.output.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==200 and sum(r['result']=='refused' for r in rows)==199
    return dict(receipt='oracle/sweep.json',sampled=len(rows),refused=199,equivalent=1)

def signature(name):
    files=inputs(name)+[Path('oracle/fault.py'),Path('oracle/run-wasm.js'),cases/(name+'.tsv')]
    return dict(compiler=os.environ['LASER_PIN'],files={str(p):sha(p.read_bytes()) for p in files})

def collect(name):
    assert name in added
    cmd='if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/fault.py '+name+' '
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        file=Path(tmp)/'result.tsv'
        run=subprocess.run(['kmutate',name+'.lsrk','--root','.','--jobs','2','--max','40','--seed','1',
                            '--out',file,'--fast',cmd+'fast','--run',cmd+'native'])
        record(name,file,run.returncode)

def record(name,file,status):
    with file.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==40 and all(r['file']==name+'.lsrk' for r in rows)
    assert not status or any(r['result']=='SURVIVED' for r in rows)
    with (cases/(name+'.tsv')).open('w') as f:
        writer=csv.DictWriter(f,fieldnames=['file','line','was','became','result'],delimiter='\t',
                              extrasaction='ignore',lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    (cases/(name+'.json')).write_text(json.dumps(signature(name),indent=2)+'\n')

def check(name):
    receipt=cases/(name+'.json')
    assert json.loads(receipt.read_text())==signature(name),'refresh ./check.sh sweep '+name
    with (cases/(name+'.tsv')).open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==40 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    key=lambda r:tuple(r[k] for k in ('file','line','was','became'))
    remaining=[key(r) for r in rows if r['result']=='SURVIVED']
    with (cases/'equivalent.tsv').open() as f:
        reasons=[key(r) for r in csv.DictReader(f,delimiter='\t') if r['file']==name+'.lsrk' and r['reason'].strip()]
    assert sorted(remaining)==sorted(reasons),remaining
    n=validate(exercise(name,'native'),'tests.lsrk')
    assert n==exercise(name,'fast')
    return dict(receipt=str(receipt),tests=n,wasm=n,sampled=len(rows),refused=len(rows)-len(remaining),
                equivalent=len(remaining),command='./check.sh sweep '+name)

if __name__=='__main__':
    if sys.argv[1]=='sweep':
        for name in sys.argv[2:] or added:
            receipt=cases/(name+'.json')
            if not receipt.exists() or json.loads(receipt.read_text())!=signature(name): collect(name)
            print(name,check(name))
    else:
        results={'baseline':baseline(),**{name:check(name) for name in added}}
        print(results,flush=True)
        if sys.argv[1]=='check':
            path=Path('evidence.json')
            data=json.loads(path.read_text())
            data['rungs']['2']['mutation_sweep']=results
            path.write_text(json.dumps(data,indent=2)+'\n')
