import os,re,subprocess
from pathlib import Path

def suite(s,location,e,label,run):
    cmd=['cargo','test','--offline','--locked','-p','exact-canvas-painter','-p','exact-canvas-painter-dash','--no-fail-fast','--','--test-threads=1','--nocapture']
    out=run(*cmd,cwd=location)
    counts=list(map(int,re.findall(r'test result: ok. (\d+) passed',out)))
    assert counts==[45,4,2,32,0,0],counts
    e[label]=dict(crate=sum(counts[:3]),dependent=counts[3],ignored=0)
    print(label,counts)

def integration(s,r,run,e):
    suite(s,r,e,'stock',run)
    run('python3','oracle/adapter/overlay.py')
    os.environ['CARGO_ENCODED_RUSTFLAGS']='-Lnative='+str(s)
    os.environ["CARGO_TARGET_DIR"]=str(s/"adapter-target")
    suite(s,s/'integrated',e,'rung3',run)
