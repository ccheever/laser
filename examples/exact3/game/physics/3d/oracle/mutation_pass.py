"""Run bounded checks of a Broad file against its fixed Rust vectors."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from join import paths


def inputs(module):
    group=Path('broad')
    providers=group/'oracle/providers'
    groups=providers.read_text().split()+['broad']
    files={providers,group/'oracle/vectors.txt',group/'oracle/replay.lsrk',
           group/'oracle/resident.lsrk',Path('bodies/oracle/replay.lsrk'),
           Path('types.lsrk'),Path('oracle/group.mjs'),Path('mesh/normal.lsrk')}
    for name in groups:
        files.add(Path(name)/'join')
        files.update(paths(name))
    files.update(Path('oracle')/name for name in ('mutation_pass.py','sweep.py','join.py',
        'contact_arenas.py','check.py','laser_tests.py','partition.py','report.py'))
    files.update(Path('vendor').rglob('*.lsrk'))
    if module not in paths('broad') or module.parent!=group or module.suffix!='.lsrk':
        raise ValueError(f'{module} is outside the portable Broad join')
    return dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                exact3=os.environ['EXACT3_PIN'],file=str(module),
                files={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)})


def check(module):
    expected=inputs(module)
    build=Path(os.environ['P3_BUILD']).resolve()/'passes'/module.stem
    build.mkdir(parents=True,exist_ok=True)
    cache=build/'receipt.json'
    prior=json.loads(cache.read_bytes()) if cache.exists() else {}
    fast=f'python3 -B "$P3_SWEEP/oracle/sweep.py" "$P3_SWEEP" {module}'
    command=['kmutate',str(module),'--root','.','--fast',fast,'--run',fast+' release',
             '--max','40','--jobs','1']
    if prior.get('inputs')==expected and prior.get('command')==command and prior.get('complete'):
        print('Reusing',module,prior['refused'],'refusals',flush=True)
        return not prior['survivors']
    out=build/'changes.tsv'
    out.unlink(missing_ok=True)
    env=dict(os.environ,P3_SWEEP=str(Path.cwd()),P3_BUILD=str(build))
    with tempfile.TemporaryDirectory(dir=build) as work:
        (Path(work)/module.parent).mkdir()
        shutil.copyfile(module,Path(work)/module)
        result=subprocess.run([*command,'--out',str(out)],cwd=work,env=env)
    if not out.exists():
        raise RuntimeError(f'No sweep output for {module}, exit {result.returncode}')
    with out.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert 0<len(rows)<=40 and inputs(module)==expected
    source=module.read_text().splitlines()
    for row in rows:
        assert row['file']==str(module)
        assert source[int(row['line'])-1].strip()==row['source'].strip()
    survivors=[dict(line=r['line'],was=r['was'],became=r['became'])
               for r in rows if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in rows)
    complete=(refused+len(survivors)==len(rows) and result.returncode in (0,1)
              and bool(result.returncode)==bool(survivors))
    report=dict(inputs=expected,command=command,complete=complete,tried=len(rows),refused=refused,
                survivors=survivors,results=rows)
    cache.write_text(json.dumps(report,indent=2)+'\n')
    return complete and not survivors


if __name__=='__main__':
    module=Path('broad')/(sys.argv[1]+'.lsrk')
    sys.exit(0 if check(module) else 1)
