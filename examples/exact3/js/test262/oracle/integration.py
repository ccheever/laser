"""Run the two real worker processes against the bundled checkout."""
import os
import re
from pathlib import Path

def exercise(run, root, profile, reference):
    args=['cargo','test','--release','--offline','--locked','--','--test-threads=2']
    # env!("CARGO_MANIFEST_DIR") must point into this particular overlay.
    run('cargo','clean','--offline','--locked','--release','-p','exact-js-test262',cwd=root)
    output=run(*args,cwd=root)
    counts=[int(n) for n in re.findall(r'test result: ok. (\d+) passed',output)]
    assert len(counts)==len(list((root/'tests').glob('*.rs'))) and all(counts)
    cases=sorted(re.findall(r'^test (\S+) \.\.\. ok$',output,re.M))
    assert len(cases)==sum(counts)
    # Build each pair before collecting its output. Cargo shares the bin path.
    run('cargo','build','--bins','--release','--offline','--locked',cwd=root)
    reports={}
    rows={}
    for engine in ('ibex3','ibex3-es2024'):
        exe=profile/('test262-'+engine)
        records=root/(engine+'.tsv')
        ledger=root/'tests/sample'/('ledger-'+engine+'.txt')
        jobs='2' if engine.endswith('es2024') else '1'
        command=['sample','--jobs',jobs,'--records',records]
        if engine.endswith('es2024'):
            # No ES ledger ships in tests/sample. Both writes go to
            # disposable scratch copies. Compare the entire output below.
            command.append('--write-ledger')
        printed=run(exe,*command,cwd=root)
        summary,n=re.subn(rf' in [0-9]+\.[0-9] s with {jobs} workers',f' in TIME s with {jobs} workers',printed,count=1)
        assert n==1
        records=records.read_bytes()
        rows[engine]=len(records.splitlines())
        assert rows[engine] and f'{rows[engine]} tests' in summary
        reports[engine]=(records,ledger.read_bytes(),summary)
    if reference:
        expected,names,_=reference
        assert cases==names
        for engine,items in reports.items():
            for key,got,want in zip(('records','ledger','stdout'),items,expected[engine]):
                if got!=want:
                    for i,(x,y) in enumerate(zip(got.splitlines(),want.splitlines())):
                        if x!=y: raise AssertionError((engine,key,i,x,y))
                    raise AssertionError((engine,key,len(got),len(want)))
    return reports,cases,dict(command=' '.join(args),passed=counts,
        process='test262-ENGINE sample --jobs N --records FILE (1 for ibex3, 2 and --write-ledger for es2024)',records=rows)
