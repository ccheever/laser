from bridge import bridge
import os, re, shutil, sys
from pathlib import Path

def integrated(rust, tree, pkg, tmp, run):
    # Replace implementation modules only in the disposable workspace.
    (pkg/'examples/bg_source.rs').unlink()
    bridge(pkg/'src',tmp)
    shutil.copyfile('oracle/adapter/build.rs',pkg/'build.rs')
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
    assert counts['exact-pkg-background'][0]>0 and counts['exact-module-registry'][0]>0,counts
    return {k:dict(passed=v[0],ignored=v[1]) for k,v in counts.items()}

def swift_probes(tree,run):
    probes=['ios_background_store_and_wake_run_on_macos','ios_background_swift_seeds_are_refused']
    if sys.platform!='darwin':
        print("Swift probes require macOS and Xcode",flush=True)
        return dict(requires='macOS and Xcode',skipped=probes)
    report=run('swift-ignored',['cargo','test','--offline','--locked','-p','exact-pkg-background',
                              '--lib','swift_tests::','--','--ignored'],cwd=tree)
    for name in probes:
        assert f'test swift_tests::{name} ... ok' in report,report
    assert 'test result: ok. 2 passed; 0 failed;' in report
    return dict(passed=probes)
