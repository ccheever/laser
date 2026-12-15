import os,re


def suite(location,e,label,run):
    result={}
    totals={}
    for key,package in [('crate','exact-canvas-painter'),('dependent','exact-canvas-painter-dash')]:
        out=run('cargo','test','--offline','--locked','-p',package,
                '--no-fail-fast','--','--test-threads=1','--nocapture',cwd=location)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
        assert counts and all(int(f)==0 for _,f,_ in counts),counts
        totals[key]=sum(int(n) for n,_,_ in counts)
        assert totals[key]>0,package
        totals['ignored']=totals.get('ignored',0)+sum(int(n) for _,_,n in counts)
        result[key]=counts
    e[label]=totals
    print(label,totals,flush=True)
    return result


def integration(s,r,run,e):
    reference=suite(r,e,'stock',run)
    run('python3','oracle/adapter/overlay.py')
    os.environ['CARGO_ENCODED_RUSTFLAGS']='-Lnative='+str(s)
    os.environ["CARGO_TARGET_DIR"]=str(s/"adapter-target")
    actual=suite(s/'integrated',e,'rung3',run)
    assert reference==actual,(reference,actual)
