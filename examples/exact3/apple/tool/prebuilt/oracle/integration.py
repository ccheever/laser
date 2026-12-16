from pathlib import Path
import os,re,subprocess
import workspace
from adapter.install import install

def suite(w, package, args, name):
    cmd=['cargo','test','--offline','--locked','-p',package]+args
    print(' '.join(cmd),flush=True)
    log=w/(name+'.log')
    with log.open('w') as f:
        code=subprocess.call(cmd,cwd=workspace.tree,env=dict(os.environ,PREBUILT_NATIVE=str(w)),stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    result=dict(command=' '.join(cmd),exit=code,passed=sum(int(x[0]) for x in counts),
        failed=sum(int(x[1]) for x in counts),ignored=sum(int(x[2]) for x in counts))
    if code or not counts:
        failure=text.split('\nfailures:\n',1)[-1] if counts else text[-5000:]
        result['output']=failure.replace(str(workspace.tree),'$TREE').replace(str(w),'$WORK')
        print(failure[-1500:])
    print(name,code,counts,flush=True)
    return result

def linked(w,full):
    install()
    runs={}
    if full:
        jobs=[('tool','exact-apple-tool',['--lib','--','--test-threads=1','--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
              ('resident','exact-apple-tool',['--test','resident','--test','resident_sources','--','--test-threads=1']),
              ('macos','exact-macos',['--lib','--','--test-threads=1'])]
    else:
        jobs=[('focused','exact-apple-tool',['--lib','build::prebuilt::','--','--test-threads=1','--skip','device_inputs::'])]
    for name,package,flags in jobs:
        runs[name]=suite(w,package,flags,name)
    return runs

if __name__=='__main__':
    import sys,json
    w=Path(os.environ['TMPDIR'])
    result=linked(w,'full' in sys.argv)
    (w/'linked.json').write_text(json.dumps(result,indent=2))
    if any(v['exit'] for v in result.values()): sys.exit(1)
