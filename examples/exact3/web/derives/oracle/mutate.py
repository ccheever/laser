"""Refresh only a changed source. Normal checks just verify the receipts."""
from pathlib import Path
import csv
import hashlib
import json
import os
import random
import runpy
import shutil
import subprocess
import sys

folder = Path('oracle/sweeps')
changed = ('inputs', 'visit')
seed = 11
limit = 40

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def rows(path):
    with Path(path).open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def dependencies():
    # The slow path compiles the entire standalone module and refusal image.
    files = [*Path('.').glob('*.lsrk'),Path('../types.lsrk'),*Path('vendor').rglob('*.lsrk'),
             *Path('oracle').glob('*.mjs'),*Path('oracle').glob('*.lsrk'),
             *map(Path,['oracle/vectors.tsv','oracle/refusal.py','oracle/trial.py','oracle/mutate.py'])]
    return {str(p):sha(p) for p in sorted(files)}

def command(name):
    return ['kmutate', name+'.lsrk','--root','.', '--seed',str(seed),'--max',str(limit),
            '--jobs','2','--timeout','90','--fast',f'python3 -B oracle/trial.py {name} fast',
            '--run',f'python3 -B oracle/trial.py {name} full','--out',str(folder/(name+'.tsv'))]

def refresh(name):
    assert name in changed
    cmd=command(name)
    target=Path(cmd[-1])
    target.unlink(missing_ok=True)
    before=dependencies()
    env=dict(os.environ,DERIVES_ROOT=str(Path.cwd()))
    result=subprocess.run(cmd,env=env)
    assert result.returncode in (0,1) and target.exists() and before==dependencies()
    assert len(rows(target))==limit
    record=dict(compiler_pin=env['K_PIN'],inputs=before,command=cmd,report=sha(target))
    target.with_suffix('.json').write_text(json.dumps(record,indent=2)+'\n')

def verify():
    pin=os.environ['K_PIN']
    deps=dependencies()
    accepted={r['sha256'] for r in rows('mutation-survivors.tsv') if r['reason'].strip()}
    current={}
    for name in changed:
        cmd=command(name)
        path=Path(cmd[-1])
        stamp=json.loads(path.with_suffix('.json').read_text())
        assert stamp==dict(compiler_pin=pin,inputs=deps,command=cmd,report=sha(path)), \
            f'Stale receipt for {name}. Refresh the changed source with python3 -B oracle/mutate.py {name}'
        entries=rows(path)
        assert len(entries)==limit
        kept=[r for r in entries if r['result']!='refused']
        for row in kept:
            assert row['result']=='SURVIVED' and row.get('sha256') in accepted,row
        current[name]=dict(refused=len(entries)-len(kept),equivalent=len(kept),
                           receipt=str(path.with_suffix('.json')))
    return current

if __name__=='__main__':
    if len(sys.argv)>1:
        refresh(sys.argv[1])
    else:
        print(verify())
