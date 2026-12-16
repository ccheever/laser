"""Bound mutation work by verifying the source closure of each recorded sample."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
from group_runner import work, run, evidence, failures, oracle, repo, clean
from audit_gate import before_audit

saved = oracle/'samples'
saved.mkdir(exist_ok=True)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def closure(module):
    pending = [module+'.lsrk',module+'_test.lsrk']
    files = {}
    while pending:
        name = pending.pop()
        if name in files:
            continue
        path = work/name
        files[name] = path
        pending.extend(re.findall(r'^from "([^"]+)" import ',path.read_text(),re.M))
    if module == 'placement':
        files['extent.c'] = oracle/'extent.c'
    return files


def inputs(module, files, fast):
    hashes = {name:sha(path) for name,path in files.items()}
    for path in (oracle/module).glob('*.tsv'):
        hashes[str(path.relative_to(oracle))] = sha(path)
    if module == 'termination':
        for name in ('edges.tsv','termination.tsv'):
            hashes[name] = sha(oracle/name)
    hashes['kmutate'] = sha(Path(shutil.which('kmutate')))
    hashes.update(compiler=evidence['compiler_pin'],exact3=evidence['exact3_pin'])
    if fast:
        hashes['wasm.js'] = sha(repo.parent/'shared/oracle/wasm.js')
    return hashes


def verify(module, step, table):
    with table.open() as stream:
        rows = list(csv.DictReader(stream,delimiter='\t'))
    live = [r for r in rows if r['result']=='SURVIVED']
    refused = sum(r['result']=='refused' for r in rows)
    step.update(seeded=len(rows),refused=refused,survivors=live,
                timeouts=[r for r in rows if r['result']=='timeout'])
    with (repo/'mutation-survivors.tsv').open() as stream:
        known = {tuple(r[:4]) for r in list(csv.reader(stream,delimiter='\t'))[1:]
                 if r[4] and r[0]==module+'.lsrk'}
    got = {(r['file'],r['line'],r['was'],r['became']) for r in live}
    assert rows and all(r['file']==module+'.lsrk' for r in rows)
    if len(rows)!=min(40,step['possible']) or refused+len(live)!=len(rows) or known!=got:
        failures.append('audit_'+module)


def audit(module):
    before_audit()
    files = closure(module)
    name = 'audit_'+module
    table,cache = saved/(module+'.tsv'), saved/(module+'.json')
    fast = True
    if cache.exists() and table.exists() and not os.getenv('CLI_FRESH_MUTATIONS'):
        data = json.loads(cache.read_text())
        if (data['inputs']==inputs(module,files,data['fast']) and data['table']==sha(table)
                and data['step']['audit_pin']==evidence['compiler_pin']):
            step = dict(data['step'],reused=True,inputs=data['inputs'],table_sha256=data['table'])
            verify(module,step,table)
            evidence['rungs']['2'].append(step)
            print(name,'verified',step['audit_pin'],flush=True)
            return
    directory = work/('sample-'+module)
    directory.mkdir(exist_ok=True)
    for file,path in files.items():
        shutil.copyfile(path,directory/file)
    shutil.copyfile(repo.parent/'shared/oracle/wasm.js',directory/'wasm.js')
    root = module+'_test.lsrk'
    tests = re.findall(r'^pub fn (test_cli_\w+)\(', (directory/root).read_text(), re.M)
    assert tests
    src = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    exports = ' '.join('--wasm-export laser_'+t for t in tests)
    wasm = ('"$LASER" build '+root+' --release --target=wasm32 '+exports+
            ' -o test.wasm && node wasm.js test.wasm '+' '.join(tests))
    full = src+'"$LASER" test '+root
    if module=='placement':
        full += (' && "$LASER" build placement.lsrk --release --lean --emit-abi abi --static-lib libplacement.a'
                 ' && cc -O3 -ffp-contract=off -Iabi extent.c libplacement.a -o extent && ./extent')
    pending = work/(module+'-new.tsv')
    pending.unlink(missing_ok=True)
    log = run(2,name,['kmutate',module+'.lsrk','--root','.','--jobs','2','--max','40',
              '--seed','1','--timeout','180','--out',pending,'--fast',src+wasm,'--run',full],
              cwd=directory,exits=(0,1))
    assert 'unchanged copy passed' in log
    step = evidence['rungs']['2'][-1]
    step.update(possible=int(re.search(r'(\d+) possible faults',log)[1]),audit_pin=evidence['compiler_pin'])
    verify(module,step,pending)
    shutil.copyfile(pending,table)
    data = dict(inputs=inputs(module,files,fast),table=sha(table),fast=fast,step=dict(step))
    cache.write_text(json.dumps(data,indent=2)+'\n')
    step.update(inputs=data['inputs'],table_sha256=data['table'])
