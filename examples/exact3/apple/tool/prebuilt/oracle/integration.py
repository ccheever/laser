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
    # Exclude summaries of helper binaries run by the world tests.
    top=re.split(r'^     Running tests/',text,flags=re.M)[1:]
    counts=[]
    for section in top or [text]:
        counts+=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',section)[-1:]
    result=dict(command=' '.join(cmd),exit=code if counts else code or 1,passed=sum(int(x[0]) for x in counts),
        failed=sum(int(x[1]) for x in counts),ignored=sum(int(x[2]) for x in counts))
    if code or not counts:
        failure=text.split('\nfailures:\n',1)[-1] if counts else text[-5000:]
        result['output']=failure.replace(str(workspace.tree),'$TREE').replace(str(w),'$WORK')
        print(failure[-1500:])
    print(name,code,counts,flush=True)
    return result


def focused(w):
    return suite(w,'exact-apple-tool',['--lib','build::prebuilt::','--','--test-threads=1','--skip','device_inputs::'],'focused')
