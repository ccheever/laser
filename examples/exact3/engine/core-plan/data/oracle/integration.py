"""Preserve failures and compare the complete stock and candidate ledgers."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
from tree import work, rust, oracle
from adapter.overlay import prepare

def harvest(run):
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'reference-target'))
    log=run(2,'cargo','test','--offline','--locked','-p','exact-core-plan','--lib',
            'cp_data_vectors','--','--nocapture','--test-threads=1',cwd=oracle(),env=env)
    assert re.search(r'test result: ok. 5 passed; 0 failed',log), log[-1000:]
    rows=[r.split('VECTOR ',1)[1] for r in log.splitlines() if 'VECTOR ' in r]
    assert {r.split()[0] for r in rows}=={'table','types','depth','url','cutoff','step','cell','landing','reserve'}
    return ''.join(r+'\n' for r in rows)

def integration(ev):
    for mode in ['stock','adapted']:
        cwd=rust if mode=='stock' else prepare()
        target=os.environ['CARGO_TARGET_DIR'] if mode=='stock' else str(work/'adapted-target')
        census=work/(mode+'.tsv')
        census.unlink(missing_ok=True)
        env=dict(os.environ, CARGO_TARGET_DIR=target, CP_DATA_LIB=str(work/'abi'),
                 EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census))
        cmd=['cargo','test','--offline','--locked','-p','exact-core-plan','-p','exact-engine-origin',
             '--no-fail-fast','--','--test-threads=2']
        print(mode,*cmd,flush=True)
        log=work/(mode+'.log')
        with log.open('w') as f:
            p=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT)
        result=summary(log.read_text(),mode,census)
        result.update(command=' '.join(cmd),exit=p.returncode)
        print(result,flush=True)
        ev['rungs']['3'].append(result)
    a,b=ev['rungs']['3']
    ev['same_census']=bool(a.get('ledger')) and a.get('ledger')==b.get('ledger')
    ev['same_results']=a['packages']==b['packages'] and a['failures']==b['failures']
    return all(r['exit']==0 and all(p[0] for p in r['packages'].values()) for r in (a,b)) and ev['same_results'] and ev['same_census']

def summary(log,mode,census):
    packages={p:[0,0,0] for p in ['exact-core-plan','exact-engine-origin']}
    failures=[]
    pkg=None
    for line in log.splitlines():
        if 'Running ' in line or 'Doc-tests ' in line:
            pkg='exact-engine-origin' if 'engine/origin/' in line or 'exact_engine_origin' in line or 'exact-engine-origin/' in line else 'exact-core-plan'
        row=re.match(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',line)
        if row:
            assert pkg
            for i,n in enumerate(row.groups()): packages[pkg][i]+=int(n)
        if re.match(r'^test .* \.\.\. FAILED|^error\[|^error: could not|^census differs',line):
            failures.append(line)
    info=dict(mode=mode,packages=packages,columns=['passed','failed','ignored'],failures=failures)
    if census.exists(): info.update(ledger=hashlib.sha256(census.read_bytes()).hexdigest())
    return info
