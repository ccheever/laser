"""Run kmutate on disposable schema copies and retain the per-file results."""
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile

def read_tsv(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def identity(root):
    # Include every file consumed by the disposable native fault runner.
    parts=list(root.glob('*.lsrk'))+list((root/'vendor').rglob('*.lsrk'))
    parts+=[root.parent/'types.lsrk',root/'inputs/format.json.gz']
    parts+=list((root.parent/'generated').glob('*.lsrk'))
    parts+=[root/'oracle'/name for name in ['mutate.py','capacity.py','refusals.py','validate.py',
            'vectors.gz','outputs.json','digest_test.lsrk','descriptor_limits.lsrk',
            'arena_probe.lsrk','rows_test.lsrk','small.lsrk']]
    parts.extend(root/'oracle'/name for name in ('build_mutate.py','handoff_test.lsrk','driver_test.lsrk','fast.py',
                  'diagnostic.py','causes.json','reason_test.lsrk'))
    return {str(p.relative_to(root.parent)):hashlib.sha256(p.read_bytes()).hexdigest() for p in parts}

def sweep(root,work,selected=()):
    path=work/'mutations'
    path.mkdir()
    env=dict(os.environ,PLAN_SHARED=str(root.parent),PLAN_GENERATED=str(root.parent/'generated'),
             TMPDIR=str(work),PYTHONDONTWRITEBYTECODE='1')
    def run(file):
        target=path/(file.stem+'.tsv')
        runner='build_mutate' if file.stem in ('driver','handoff') else 'mutate'
        cmd=f'python3 -B oracle/{runner}.py '+file.name
        fast=f'python3 -B oracle/fast.py {file.name}' if runner=='mutate' else cmd
        if file.stem=='reason':
            cmd='python3 -B oracle/diagnostic.py reason.lsrk'
            fast=cmd+' --fast'
        if env.get('SCHEMA_SHELL_ENV'):
            fast='. "$SCHEMA_SHELL_ENV" && '+fast
            cmd='. "$SCHEMA_SHELL_ENV" && '+cmd
        args=['kmutate',file.name,'--root','.','--max','40','--jobs',jobs,'--fast',fast,'--run',cmd,'--out',str(target)]
        with target.with_suffix('.log').open('w') as log:
            p=subprocess.run(args,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
        if not target.is_file():
            raise RuntimeError(target.with_suffix('.log').read_text()[-1000:])
        rows=read_tsv(target)
        n=sum(r['result']=='SURVIVED' for r in rows)
        assert p.returncode==int(n>0) and (rows or file.stem=='cursor'),file
        assert all(r['result'] in ('refused','SURVIVED') for r in rows)
        print(file.name,len(rows),'seeded',n,'survived',flush=True)
        return file.name,dict(seeded=len(rows),survived=n,exit=p.returncode)
    files=sorted(root.glob('*.lsrk'),key=lambda p:(p.name!='digest.lsrk',p.name))
    if selected:
        assert set(selected)<={p.stem for p in files},selected
        files=[p for p in files if p.stem in selected]
    start=identity(root)
    jobs=str(max(1,min(2,int(env.get('SCHEMA_JOBS','2')))))
    results=dict(map(run,files))
    assert start==identity(root),'implementation changed during mutation run'
    summary=dict(host=[platform.system(),platform.machine()],pin=env.get("K_PIN") or env["LASER_PIN"],files=results,inputs=start,compiler=hashlib.sha256(Path(shutil.which(env['LASER'])).read_bytes()).hexdigest())
    (path/'summary.json').write_text(json.dumps(summary,indent=2,sort_keys=True)+'\n')
    print('Mutation directory',path,flush=True)
    return path

if __name__=='__main__':
    scratch=Path(os.environ.get('TMPDIR') or os.environ.get('CARGO_TARGET_DIR') or os.environ['LASER_CACHE_DIR']).resolve()
    scratch.mkdir(parents=True,exist_ok=True)
    work=Path(tempfile.mkdtemp(prefix='schema-faults-',dir=scratch))
    print(work,flush=True)
    sweep(Path.cwd(),work,sys.argv[1:])
