"""Exercise committed vectors against independent, single-source changes."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
from group_runner import run, work, repo, evidence, failures, laser

def sweep(name):
    from audit_gate import before_audit
    before_audit()
    stage=work/('mutate-'+name)
    stage.mkdir(exist_ok=True)
    for path in work.glob('*.lsrk'):
        shutil.copyfile(path,stage/path.name)
    root=name+'.lsrk'
    test=name+'_test.lsrk'
    target=work/(name+'.tsv')
    # Include all staged inputs and the observed compiler in the cache key.
    key=hashlib.sha256(evidence['compiler_pin'].encode())
    for path in sorted([*stage.glob('*.lsrk'),*(repo/'oracle').glob('*.tsv'),Path(__file__),
                        Path(shutil.which('kmutate'))]):
        key.update(path.name.encode())
        key.update(path.read_bytes())
    cache=target.with_suffix('.sha256')
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec "$LASER" test '+test
    args=['kmutate',root,'--root','.', '--jobs','2','--max','40','--seed','1',
          '--timeout','240','--out',target,'--run',cmd]
    if target.exists() and cache.exists() and cache.read_text()==key.hexdigest()+hashlib.sha256(target.read_bytes()).hexdigest():
        evidence['rungs']['2'].append(dict(name='audit_'+name,reused=True,command='kmutate '+root+' --max 40 --seed 1 --run '+cmd))
    else:
        run(2,'audit_'+name,args,cwd=stage,exits=(0,1))
    rows=list(csv.DictReader(target.open(),delimiter='\t'))
    assert rows and all(row['result'] in ('refused','SURVIVED') for row in rows)
    survivors=[r for r in rows if r['result']=='SURVIVED']
    evidence['rungs']['2'][-1].update(seeded=len(rows),refused=len(rows)-len(survivors),
                                     survivors=survivors,sha256=key.hexdigest())
    cache.write_text(key.hexdigest()+hashlib.sha256(target.read_bytes()).hexdigest())
    known={tuple(r[:4]) for r in list(csv.reader((repo/'mutation-survivors.tsv').open(),delimiter='\t'))[1:] if r[0]==root and r[4]}
    if known!={(r['file'],r['line'],r['was'],r['became']) for r in survivors}:
        print(survivors)
        failures.append('audit_'+name)
