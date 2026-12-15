"""Adapter integration and independent stock-oracle capture."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
from assemble import assemble
import overlay

cargo = ['cargo','test','--offline','--locked','--profile','host-dev']
units = ['rng','state_path','census','mirror']

def build_all(run, build):
    source = build/'dt.lsrk'
    source.write_text(assemble(build,units))
    r=json.loads(run(os.environ['LASER'],'build',source,'--release','--lean','--emit-abi',
                      build/'abi','--static-lib',build/'libdt.a','--json'))
    assert r['ok'] and r['verification_mode']=='lean4'
    return dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])

def capture(run,build):
    overlay.install(build,False)
    text=run(*cargo,'-p','contract-difftest','--lib','--','--exact','dt_harvest','--nocapture',
             cwd=overlay.work).decode()
    counts={name:int(n) for name,n in re.findall(r'DT_COUNT (\w+) (\d+)',text)}
    assert len(counts)==5 and min(counts.values())>=1_000_000
    for name in units[1:]:
        data=(build/(name+'.json')).read_bytes()
        assert data==Path('oracle',name+'.json').read_bytes(), f'{name} vectors changed'
        counts[name+'_sha256']=hashlib.sha256(data).hexdigest()
    return counts

def setup_env(build):
    real=shutil.which('bun')
    assert real
    os.environ['DT_BUN']=real
    shutil.copy2('oracle/fixture_bun.py',build/'bun')
    os.environ['PATH']=str(build)+os.pathsep+os.environ['PATH']
    os.environ['LEAN_NUM_THREADS']='1'
    os.environ['ELAN_NO_UPDATE_CHECK']='1'
    os.environ['DIFFTEST_JOBS']='2'
    os.environ['RUST_TEST_THREADS']='2'

def integrated(run,build):
    overlay.install(build,True)
    setup_env(build)
    results={}
    for package in ('contract-difftest','exact-core-difftest'):
        print('Running',package,flush=True)
        text=run(*cargo,'-p',package,'--no-fail-fast',cwd=overlay.work).decode()
        rows=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',text)
        assert rows and sum(int(p) for p,_ in rows)
        results[package]=dict(passed=sum(int(p) for p,_ in rows),ignored=sum(int(i) for _,i in rows))
        print(package,results[package],flush=True)
    return results
