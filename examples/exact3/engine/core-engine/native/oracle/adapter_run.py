from overlay import cargo,root,prepare,tmp
from adapter.install import install
import re

def integrate():
    prepare()
    install(root,tmp/'abi')
    results={}
    for name,args in [('unit',['-p','exact-core-engine','--lib']),('worker',['-p','exact-engine-worker']),('engine',['-p','exact-core-engine'])]:
        code,text=cargo(name,*args)
        passed=sum(int(n) for n in re.findall(r'test result: ok\. (\d+) passed',text))
        results[name]=dict(command="cargo test --offline --locked "+" ".join(args),passed=passed,exit=code)
        print(results[name],flush=True)
        if code:
            results[name]['output']=text[-2600:].replace(str(tmp),'$TMPDIR')
            if name=='unit' and not passed and 'error[E' in text: break
    return results
if __name__=='__main__':
    integrate()
