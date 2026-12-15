"""Sample production sources in isolation, then verify exact equivalences."""
import csv, json
from focused import digests
import os
import shlex
import subprocess
from join import root

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def sample(work, only=None):
    env=dict(os.environ,WEB_TYPES=str(root.parent/'types.lsrk'))
    report={}
    with (root/'mutation-survivors.tsv').open() as f:
        reasons={key(r):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
    for path in sorted(root.glob('*.lsrk'),key=lambda p: (p.stem=='bytes',p.name)):
        name=path.stem
        if only is not None and name not in only:
            continue
        env["WEB_EDITS_DIGESTS"]=json.dumps(digests(path))
        n=40
        run='./check.sh shifts' if name=='paint_ranges' else './check.sh focus '+name
        output=work/(name+'.tsv')
        command=['kmutate',path.name,'--root','.',
                 '--jobs','2','--run',run,'--out',output.name]
        output.unlink(missing_ok=True)
        proc=subprocess.run([*command[:-1],str(output)],cwd=root,env=env)
        if not output.is_file():
            raise RuntimeError('kmutate produced no table for '+path.name+' (exit '+str(proc.returncode)+')')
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
