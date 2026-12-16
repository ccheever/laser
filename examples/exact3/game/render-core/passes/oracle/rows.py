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
import group, sweep, seam_test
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
    provider=Path('../shared/contracts/passes.lsrk')
    previous=order[:first]
    previous.insert(1,'vendor/passes.lsrk')
    prefix='\n'.join(previous)+'\n'
    assert sha(prefix.encode())==old['hashes']['passes/sources.order']
    import re
    pieces=[Path('../types.lsrk').read_text(),group.pose_math(),group.receipts(True)]
    pieces.extend((provider if name=='vendor/passes.lsrk' else Path(name)).read_text() for name in previous)
    unit=re.sub('^from .*','','\n'.join(pieces),flags=re.M)
    assert sha(unit.encode())==old['unit']
    for key,value in old['hashes'].items():
        p=provider if key=='passes/vendor/passes.lsrk' else Path('..')/key
        if key!='passes/sources.order': assert sha(p.read_bytes())==value,key
    assert old['compiler']==os.environ['LASER_PIN']
    with sweep.output.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==200 and sum(r['result']=='refused' for r in rows)==199
    return dict(receipt='oracle/sweep.json',sampled=len(rows),refused=199,equivalent=1)

def shared(name):
    return 'from "' in Path(name+'.lsrk').read_text()

def signature(name):
    files=([] if shared(name) else inputs(name))+[Path('oracle/fault.py'),Path('oracle/run-wasm.js'),cases/(name+'.tsv')]
    if shared(name):
        files=seam_test.files(name)+files[-3:]+[Path('oracle/seam_test.py'),Path('oracle/link.py'),Path('../oracle/join.py')]
    return dict(compiler=os.environ['LASER_PIN'],files={os.path.relpath(p):sha(p.read_bytes()) for p in files})

def collect(name):
    assert name in added
    cmd='if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/fault.py '+name+' '
    location='.'
    file_name=name+'.lsrk'
    if shared(name):
        location='..'
        file_name='passes/'+file_name
        cmd=cmd.replace('python3 -B oracle/fault.py','cd passes && python3 -B oracle/seam_test.py')
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        file=Path(tmp)/'result.tsv'
        run=subprocess.run(['kmutate',file_name,'--root','.','--jobs','2','--max','40','--seed','1',
                            '--out',file,'--fast',cmd+'fast','--run',cmd+'native'],cwd=location)
        record(name,file,run.returncode)

def record(name,file,status):
    with file.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    for r in rows: r['file']=Path(r['file']).name
    assert 0<len(rows)<=40 and all(r['file']==name+'.lsrk' for r in rows)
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
    assert 0<len(rows)<=40 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    key=lambda r:tuple(r[k] for k in ('file','line','was','became'))
    remaining=[key(r) for r in rows if r['result']=='SURVIVED']
    with (cases/'mutation-survivors.tsv').open() as f:
        reasons=[key(r) for r in csv.DictReader(f,delimiter='\t') if r['file']==name+'.lsrk' and r['reason'].strip()]
    assert sorted(remaining)==sorted(reasons),remaining
    run=seam_test.test if shared(name) else exercise
    n=validate(run(name,'native'),'tests.lsrk')
    assert n==run(name,'fast')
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
