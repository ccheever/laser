"""Sweep at most 40 faults per production file. Bind cache to every input."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

root=Path.cwd()
sys.path.insert(0,str(root.parent/'oracle'))
from group import source

paths=Path('sources.order').read_text().split()
runner=root.parent/'oracle/schedule/wasm.js'
schema=root.parent/'types.lsrk'
oracle=Path('oracle')
table=oracle/'kmutate.tsv'
manifest=oracle/'sweep.json'
cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutant.py'
compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
inputs=[Path(p) for p in paths]+[Path('sources.order'),schema,runner,root.parent/'oracle/group.py',root.parent/'oracle/test_report.py',
    *[oracle/p for p in ['mutant.py','replay.lsrk','reference.rs','original.py','vectors.txt','sweep.py']]]
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

identity=dict(compiler=compiler,inputs={os.path.relpath(f):sha(f) for f in inputs})

def sweep(work):
    assert (work/'unit.lsrk').read_text()==source(root)
    assert (work/'log4').read_bytes()==(oracle/'vectors.txt').read_bytes()
    unit=(work/'unit.lsrk').read_text()
    suite=(work/'tests.lsrk').read_text()
    assert suite.startswith(unit)
    (work/'suite.lsrk').write_text(suite[len(unit):])
    shutil.copyfile(runner,work/'wasm.js')
    shutil.copyfile(schema,work/'types.lsrk')
    os.environ.update(FRAME_FIXTURE=str(work), TMPDIR=str(work))
    rows=[]
    for path in paths:
        out=work/(path+'.tsv')
        args=['kmutate',path,'--root','.','--run',cmd,'--jobs','2','--max','40','--out',str(out)]
        run=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(path+'.log')).write_text(run.stdout)
        print(path,run.returncode,run.stdout[-450:],flush=True)
        assert run.returncode in (0,1) and out.exists()
        faults=list(csv.reader(out.open(),delimiter='\t'))
        assert len(faults)>1
        for row in faults[1:]:
            rows.append(['frame/'+path,row[1],*row[3:6]])
    with table.open('w') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(['file','line','was','became','result'])
        writer.writerows(rows)
    manifest.write_text(json.dumps(dict(**identity,results=sha(table)),indent=2)+'\n')

def verify():
    data=json.loads(manifest.read_text())
    assert data==dict(**identity,results=sha(table)), 'stale mutation results, run ./check.sh sweep'
    rows=list(csv.reader(table.open(),delimiter='\t'))[1:]
    assert {r[0] for r in rows}=={'frame/'+p for p in paths}
    assert set(r[4] for r in rows)<={'SURVIVED','refused'}
    notes=list(csv.reader(Path('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
    assert all(len(r)==6 and r[-1] for r in notes)
    assert Counter(tuple(r[:5]) for r in notes)==Counter(tuple(r) for r in rows if r[4]=='SURVIVED')
    print('Mutation sweep',Counter(r[4] for r in rows))
    return dict(results=sha(table),identity=sha(manifest),counts=Counter(r[4] for r in rows),command='./check.sh sweep')

if __name__=='__main__':
    if len(sys.argv)>1:
        sweep(Path(sys.argv[1]).resolve())
    else:
        summary=verify()
        report=Path('evidence.json')
        data=json.loads(report.read_text())
        data['rungs']['2']['sweep']=summary
        report.write_text(json.dumps(data,indent=2)+'\n')
