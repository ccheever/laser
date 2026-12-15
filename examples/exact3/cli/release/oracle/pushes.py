import shutil
from pathlib import Path

def contents(oracle):
    rows=(oracle.parent/'vendor/containment/rows.rs').read_text()
    assert rows.count('use crate::*;')==1
    return ('#[allow(dead_code)]\nmod push_schema {\n'+rows.replace('use crate::*;','use exact_module_schema::*;')+
            '\n}\n'+(oracle/'adapter/push.rs').read_text())

def install(oracle,target):
    s=target.read_text()
    a=s.index('pub fn push(')
    b=s.index('/// '+chr(96)+'exact symbolicate',a)
    target.write_text(s[:a]+contents(oracle)+'\n'+s[b:])

def compare(run,oracle,w,capture=False):
    (w/'push.rs').write_text(contents(oracle))
    shutil.copy(oracle/'push_cases.rs',w)
    run.link(w/'push_cases.rs','push_cases','-L','.','-lstatic=manual',crates=('serde','exact_delivery','exact_module_schema'))
    result=run.run(w/'push_cases')
    if capture:(oracle/'push.jsonl').write_text(result)
    assert (oracle/'push.jsonl').read_bytes()==result.encode()
    run.report['push_cases']=len(result.splitlines())
    print('Push',run.report['push_cases'],flush=True)
    total,passed,invalid=map(int,run.run(w/'push_cases','generated').split())
    assert total==1000000 and 0<passed<invalid<total
    run.report['generated_push']=dict(cases=total,successes=passed,invalid_profiles=invalid)
    print(run.report['generated_push'],flush=True)
