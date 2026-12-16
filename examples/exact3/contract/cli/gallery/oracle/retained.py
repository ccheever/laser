"""Recheck the sampled fault table against its complete replay inputs."""
import csv
import hashlib
import inspect
import json
import os
import re
import shutil
from pathlib import Path
from group_runner import evidence, work, oracle, repo, run, clean, failures
from audit_gate import before_audit
from samples import digest


def identity(module, directory, join):
    files={}
    pending=[module+'.lsrk']
    if join:
        from joins import replay
        files['join replay']=hashlib.sha256(inspect.getsource(replay).encode()).hexdigest()
        pending+=['actions_test.lsrk','event-prefix.in','roles.in']
        if module=='events':
            pending+=['handler_test.lsrk']
    else:
        pending+=[module+'_test.lsrk']
    while pending:
        name=pending.pop()
        if name in files:
            continue
        p=directory/name
        files[name]=digest(p)
        pending+=re.findall(r'^\s*from "([^"]+)" import ',p.read_text(),re.M)
    for path in sorted((repo/'vendor').rglob('*.lsrk')):
        files[str(path.relative_to(repo))]=digest(path)
    for folder in ([oracle/'joins',oracle/'inert'] if join else [oracle/module]):
        for path in sorted(folder.glob('*.tsv')):
            files[str(path.relative_to(repo))]=digest(path)
    if module in ('cells','catalog'):
        files['cells.tsv']=digest(oracle/'cells.tsv')
    if module in ('inspection','bindings'):
        files['fast_runner']=digest(repo.parent/'shared/oracle/wasm.js')
    files['kmutate']=digest(Path(shutil.which('kmutate')))
    files['pin']=evidence['compiler_pin']
    files['rust']=evidence['exact3_pin']
    return files


def save(module,files,step,table,possible):
    receipt=oracle/'samples'/(module+'.json')
    receipt.parent.mkdir(exist_ok=True)
    data=dict(inputs=files,command=step['command'],exit=step['exit'],possible=possible,
              table=table.read_text(),sha256=digest(table))
    receipt.write_text(json.dumps(data,indent=2,sort_keys=True)+'\n')


def checked_audit(module,directory=None):
    before_audit()
    join=directory is not None
    if not join:
        directory=work/'audit'
        directory.mkdir(exist_ok=True)
        for p in work.glob('*.lsrk'):
            shutil.copyfile(p,directory/p.name)
    inputs=identity(module,directory,join)
    receipt=oracle/'samples'/(module+'.json')
    cache=json.loads(receipt.read_text()) if receipt.exists() else {}
    name='audit_'+module
    src=module+'.lsrk'
    table=work/(module+'-audit.tsv')
    if cache.get('inputs')==inputs and not os.getenv('CLI_FRESH_MUTATIONS'):
        assert hashlib.sha256(cache['table'].encode()).hexdigest()==cache['sha256']
        table.write_text(cache['table'])
        possible=cache['possible']
        step=dict(name=name,cwd=clean(str(directory)),command=cache['command'],exit=cache['exit'],reused=True)
        evidence['rungs']['2'].append(step)
        print(name,'retaining',inputs['pin'],flush=True)
    else:
        table.unlink(missing_ok=True)
        env={}
        prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
        if join:
            env['JOIN_DRIVER']=str(oracle/'joins.py')
            cmd='python3 -B "$JOIN_DRIVER" '+module
            fast=prefix+cmd
            full=prefix+cmd
        elif module in ('inspection','bindings'):
            # Replay the same fixed vectors in one freestanding Wasm
            # instance. This avoids native linking and sanitizer startup.
            tests=(directory/(module+'_test.lsrk')).read_text()
            names=re.findall(r'^pub fn (test_cli_\w+)\(',tests,re.M)
            assert names
            shutil.copyfile(repo.parent/'shared/oracle/wasm.js',directory/'quick.js')
            exports=' '.join('--wasm-export laser_'+n for n in names)
            fast=prefix+f'"$LASER" build {module}_test.lsrk --release --lean --target=wasm32 {exports} -o quick.wasm && node quick.js quick.wasm '+' '.join(names)
            full=prefix+f'exec "$LASER" test {module}_test.lsrk'
        else:
            cmd='"$LASER" test '+module+'_test.lsrk'
            fast=prefix+cmd
            full=prefix+cmd+' && "$LASER" verify '+src+' --lean'
        output=run(2,name,['kmutate',src,'--root','.', '--jobs','2','--max','40',
                   '--seed','1','--timeout','600','--out',table,'--fast',fast,'--run',full],
                   cwd=directory,exits=(0,1),**env)
        step=evidence['rungs']['2'][-1]
        m=re.search(r'(\d+) possible faults, trying (\d+)',output)
        assert m and min(40,int(m[1]))==int(m[2]),output[-1000:]
        possible=int(m[1])
        save(module,inputs,step,table,possible)
    rows=list(csv.DictReader(table.open(),delimiter='\t'))
    assert len(rows)==min(40,possible)>0 and all(r['file']==src for r in rows)
    survivors=[r for r in rows if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in rows)
    with (repo/'mutation-survivors.tsv').open() as f:
        known={tuple(r[:4]) for r in csv.reader(f,delimiter='\t') if r[0]==src and r[4]}
    step.update(audit_pin=inputs['pin'],inputs_sha256=hashlib.sha256(json.dumps(inputs,sort_keys=True).encode()).hexdigest(),
                table_sha256=digest(table),possible=possible,seeded=len(rows),refused=refused,
                survivors=survivors,timeouts=[r for r in rows if r['result']=='timeout'])
    if refused+len(survivors)!=len(rows) or {(r['file'],r['line'],r['was'],r['became']) for r in survivors}!=known:
        failures.append(name)
