"""Sample production sources in isolation, then verify exact equivalences."""
import csv
import os
import shlex
import subprocess
from join import root

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def sample(work):
    env=dict(os.environ,WEB_TYPES=str(root.parent/'types.lsrk'))
    report={}
    with (root/'mutation-survivors.tsv').open() as f:
        reasons={key(r):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
    for path in sorted(root.glob('*.lsrk')):
        name=path.stem
        n=40 if name in ('shadow','paint_parts','paint_ranges') else 5
        run='./check.sh shifts' if name=='paint_ranges' else './check.sh focus '+name
        output=work/(name+'.tsv')
        command=['kmutate',path.name,'--root','.',*(['--max',str(n)] if n!=40 else []),
                 '--jobs','2','--run',run,'--out',output.name]
        output.unlink(missing_ok=True)
        proc=subprocess.run([*command[:-1],str(output)],cwd=root,env=env)
        with output.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==n and all(r['file']==path.name for r in rows)
        refused=sum(r['result']=='refused' for r in rows)
        equivalent=sum(r['result']=='SURVIVED' and bool(reasons.get(key(r))) for r in rows)
        assert proc.returncode==0 or (proc.returncode==1 and refused<n)
        print(name,refused,'refused of',n,equivalent,'equivalent',flush=True)
        report[name]=dict(command=shlex.join(command),tried=n,refused=refused,equivalent=equivalent)
        (root/'oracle/mutations'/output.name).write_bytes(output.read_bytes())
    return report
