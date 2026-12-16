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
    result['failure_names']=[]
    if result['failed']:
        names=text.rsplit('\nfailures:\n',1)[-1].split('\ntest result:',1)[0]
        result['failure_names']=sorted(re.findall(r'^    (\S+)$',names,re.M))
    result['complete']=bool(counts) and len(result['failure_names'])==result['failed'] and (
        (code==0 and not result['failed']) or (code==101 and result['failed']>0))
    if code or not counts:
        failure=text.split('\nfailures:\n',1)[-1] if counts else text[-5000:]
        result['output']=failure.replace(str(workspace.tree),'$TREE').replace(str(w),'$WORK')
        print(failure[-1500:])
    print(name,code,counts,flush=True)
    return result


def focused(w):
    return suite(w,'exact-apple-tool',['--lib','build::prebuilt::','--','--test-threads=1','--skip','device_inputs::'],'focused')

def compare(stock,linked):
    # Never credit a helper process, a compile error, or a truncated test log.
    if not stock['complete'] or not linked['complete']: return False
    if not stock['passed'] or not linked['passed']: return False
    if stock['failure_names']!=linked['failure_names']: return False
    return all(stock[k]==linked[k] for k in ('passed','failed','ignored','exit'))
