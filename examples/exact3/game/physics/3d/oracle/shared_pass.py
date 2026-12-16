"""Bounded mutations of a directly imported shared module and its client."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def sources(name):
    folder=Path('shared')
    if name in ('pack_store','search_calls'):
        raise ValueError('Use the joined check for '+name)
    assert name.isidentifier() and (folder/('check_'+name+'.lsrk')).is_file()
    files=[*folder.glob('*.lsrk'),folder/'check.sh']
    files.extend(Path('oracle')/item for item in (
        'shared_pass.py','shared.py','check.py','laser_tests.py','join.py',
        'report.py','partition.py','wasm.mjs','guards.mjs'))
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}


def check(name):
    module='shared/'+name+'.lsrk'
    build=Path(os.environ['P3_BUILD']).resolve()/'passes'/name
    build.mkdir(parents=True,exist_ok=True)
    fast='./shared/check.sh audit '+name
    full=f"""python3 -B -c 'import sys; sys.path.insert(0,"oracle"); from shared import verify; verify("{name}")'"""
    command=['kmutate',module,'--root','.','--fast',fast,'--run',full,'--max','40','--jobs','1']
    inputs=dict(compiler=os.getenv('K_PIN') or os.environ['LASER_PIN'],
                exact3=os.environ['EXACT3_PIN'],file=module,command=command,files=sources(name))
    local=build/'receipt.json'
    for path in (local,Path('shared',name+'.sweep.json')):
        prior=json.loads(path.read_bytes()) if path.exists() else {}
        if prior.get('inputs')==inputs and prior.get('complete'):
            print('Reusing',module,prior['refused'],'refusals',flush=True)
            return prior
    out=build/'changes.tsv'
    out.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(dir=build) as work:
        for file in inputs['files']:
            dest=Path(work,file)
            dest.parent.mkdir(exist_ok=True)
            shutil.copy(file,dest)
        result=subprocess.run([*command,'--out',str(out)],cwd=work,
                              env=dict(os.environ,P3_BUILD=str(build)))
    if not out.exists():
        raise RuntimeError(f'No sweep output for {module}, exit {result.returncode}')
    with out.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert 0<len(rows)<=40 and inputs['files']==sources(name)
    source=Path(module).read_text().splitlines()
    for row in rows:
        assert row['file']==module
        assert source[int(row['line'])-1].strip()==row['source'].strip()
    survivors=[{k:r[k] for k in ('line','was','became','source')}
               for r in rows if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in rows)
    complete=(refused+len(survivors)==len(rows) and result.returncode in (0,1)
              and bool(result.returncode)==bool(survivors))
    report=dict(inputs=inputs,complete=complete,tried=len(rows),refused=refused,
                survivors=survivors,results=rows)
    local.write_text(json.dumps(report,indent=2)+'\n')
    return report


if __name__=='__main__':
    result=check(sys.argv[1])
    print(result['refused'],'refused of',result['tried'])
    sys.exit(0 if result['complete'] and not result['survivors'] else 1)
