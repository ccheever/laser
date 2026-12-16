"""Rerun differences separately. These never erase the first result."""
from pathlib import Path
import os,sys,subprocess
import check as c
from report import cases

def run(tree,kind,names,tag):
    work=c.work
    log=work/(tag+'.log')
    env=dict(os.environ,EXACT_HOURLY_WORKERS='2',EXACT_HOURLY_TEST_THREADS='1',CARGO_PROFILE_TEST_DEBUG='0')
    if kind=='stock':
        env['CARGO_TARGET_DIR']=str(work/'oracle-target')
        cmd=c.cargo+names+['--test-threads=1']
        dest=tree
    else:
        cmd=[str(work/'adapter-test')]+names+['--test-threads=1']
        dest=tree/'loop'
        env['LO_DISPATCH_LOG']=str(work/(tag+'.tsv'))
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    result=cases(log)
    assert bool(p.returncode)==bool(result['FAILED']) and len(result['ok'])+len(result['FAILED'])==len(names)
    return result

if __name__=='__main__':
    tag,kind,tree,*names=sys.argv[1:]
    print(run(Path(tree),kind,names,tag))
