"""Mutation audit over an isolated copy of the real K sources and replay."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import shlex

def audit(w,code,replay):
    root=w/'audit'
    root.mkdir(exist_ok=True)
    files=Path('sources.txt').read_text().splitlines()
    own='\n'.join(Path(f).read_text() for f in files)
    assert code.endswith(own)
    for f in files:
        shutil.copyfile(f,root/f)
    (root/'prelude.lsrk').write_text(code[:-len(own)])
    (root/'suite.lsrk').write_text(replay)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+='cat prelude.lsrk '+' '.join(files)+' suite.lsrk > mutated.lsrk && exec "$LASER" test mutated.lsrk'
    for f in files:
        path=w/(f+'.tsv')
        path.unlink(missing_ok=True)
        args=['kmutate',f,'--root','.','--run',cmd,'--max','1','--seed','1','--timeout','240','--out',str(path)]
        print(f,flush=True)
        p=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (w/(f+'.log')).write_bytes(p.stdout)
        if path.exists():
            results=list(csv.DictReader(path.open(),delimiter='\t'))
        else:
            results=[]
        yield dict(name='audit_'+f,command=shlex.join(args).replace(str(w),'$WORK'),
                   exit=p.returncode,results=results,log=p.stdout.decode(errors='replace')[-400:] if not results else '')

if __name__=='__main__':
    import check
    code,replay=check.stage()
    with (check.w/'audit.jsonl').open('w') as stream:
        for record in audit(check.w,code,replay):
            print(record['results'],record['log'],flush=True)
            print(json.dumps(record),file=stream,flush=True)
