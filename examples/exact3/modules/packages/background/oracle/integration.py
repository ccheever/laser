import os, re, shutil
from pathlib import Path

def integrated(rust, tree, pkg, tmp, run):
    # Replace implementation modules only in the disposable workspace.
    (pkg/'examples/bg_source.rs').unlink()
    for module in ('lib.rs','native.rs','limits.rs'):
        shutil.copyfile('oracle/adapter/'+module,pkg/'src'/module)
    shutil.copyfile('oracle/adapter/build.rs',pkg/'build.rs')
    shutil.copyfile(tmp/'abi/background.rs',pkg/'src/background.rs')
    for name in ('tests.rs','swift_tests.rs'):
        assert (pkg/'src'/name).read_bytes()==(rust/'modules/packages/background/src'/name).read_bytes()
    os.environ['BACKGROUND_ABI']=str(tmp)
    report=run('integrated',['cargo','test','--offline','--locked','-p','exact-pkg-background','-p','exact-module-registry'],cwd=tree)
    counts={'exact-pkg-background':[0,0],'exact-module-registry':[0,0]}
    for line in report.splitlines():
        if 'Running ' in line or 'Doc-tests ' in line:
            current='exact-pkg-background' if 'exact_pkg_background' in line else 'exact-module-registry'
        hit=re.search(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored;',line)
        if hit:
            counts[current]=[x+int(y) for x,y in zip(counts[current],hit.groups())]
    assert counts['exact-pkg-background'][0]>=9 and counts['exact-module-registry'][0]>0,counts
    return {k:dict(passed=v[0],ignored=v[1]) for k,v in counts.items()}
