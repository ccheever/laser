"""Refuse omitted and substituted shared diagnostics, using the fixed K replays."""
import json
import os
import shutil
from group_runner import run, work, evidence, repo, oracle
from samples_local import audit_module, checksum, setup


def diagnostics(module):
    lockfile=repo/'diagnostic-lock.json'
    locks=json.loads(lockfile.read_text()) if lockfile.exists() else {}
    files=setup(module)
    files['mutations.py']=oracle/'mutations.py'
    inputs=checksum(module,files,[])
    previous=locks.get(module,{})
    names=[action+'_diagnostic_'+module for action in ('omit','replace')]
    if (previous.get('sha256')==inputs['sha256'] and not os.getenv('CLI_FRESH_MUTATIONS')
        and [s['name'] for s in previous['steps']]==names and
        all(s['exit']==1 and s['refused']==1 for s in previous['steps'])):
        for step in previous['steps']:
            evidence['rungs']['2'].append(dict(step,reused=True))
        return
    folder=work/('diagnostic-'+module)
    folder.mkdir(exist_ok=True)
    for filename,path in files.items():
        shutil.copyfile(path,folder/filename)
    for sibling in (work/'order').read_text().split():
        shutil.copyfile(work/(sibling+'.lsrk'),folder/(sibling+'.lsrk'))
    command=['python3','strings_fast.py','fast'] if module=='strings' else ['python3','entry_fast.py',module]
    run(2,'clean_diagnostic_'+module,command,cwd=folder)
    src=folder/(module+'.lsrk')
    good=src.read_text()
    push='return cli_diagnostic_push(edit rows:, batch:, row:)'
    assert good.count(push)==1
    change=push.replace('row:)', 'row: cli_diagnostic(phase: row.pass, id: '+('3' if module=='strings' else '8')+', message: row.message, span: row.span, file: row.file, related: row.related))')
    for step,bad in zip(names,('return true',change)):
        try:
            mutant=good.replace(push,bad)
            # The reduced table replay has only one caller of push.
            # Remove its now-unused import so a type error cannot count.
            if module=='strings' and bad=='return true':
                mutant=mutant.replace(', cli_diagnostic_push\n','\n')
            src.write_text(mutant)
            output=run(2,step,command,cwd=folder,exits=(1,))
            assert 'AssertionError' in output and 'test_cli_' in output, output[-600:]
            evidence['rungs']['2'][-1].update(refused=1,inputs_sha256=inputs['sha256'],audit_pin=inputs['compiler_pin'])
        finally:
            src.write_text(good)
    locks[module]={**inputs,'steps':evidence['rungs']['2'][-2:]}
    if os.getenv('RECORD_MANIFEST')=='1':
        lockfile.write_text(json.dumps(locks,indent=2,sort_keys=True)+'\n')


def sweep(only=None):
    from extras import MODULES
    for name in [*(work/'order').read_text().split(),*MODULES]:
        if only and name not in only: continue
        if name in ('schema_data','messages'): continue
        audit_module(name)
    if only: return
    for module in ('strings','context'):
        diagnostics(module)
