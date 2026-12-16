"""Fail fast on a witnessed wasm assertion. Never count a build error."""
from pathlib import Path
import hashlib
import re

from focus import FN, TEST, focused
from join import body


def refuse(work, run, laser, suite, report, arms):
    witnesses = []
    faults = Path('oracle/faults.tsv').read_text().splitlines()
    for i, line in enumerate(faults):
        path, old, new = line.split('\t')
        unit = body(Path(path))
        assert old != new and unit.count(old)==1 and suite.count(unit)==1, (path,old)
        start = suite.index(unit) + unit.index(old)
        case = suite[:start]+new+suite[start+len(old):]
        # Keep only the tests that can reach the changed function. The
        # successful, complete wasm replay already ran each of them.
        fn = list(FN.finditer(suite,0,start))[-1]
        subset = focused(case,fn[0])
        names = set(TEST.findall(subset))
        src = f'fault_{i}.lsrk'
        (work/src).write_text(subset)
        run(laser,'build',src,'--target=wasm32','--lean','--release','-o','fault.wasm')
        log = run('node',Path.cwd()/'oracle/wasm.cjs','fault.wasm',sample=True)
        match = re.search(r'^Error: laser_(test_\w+) returned \d+$',log,re.M)
        if match:
            assert match[1] in names
            witness = match[1]
            stage = 'wasm32'
        else:
            # A successful fast replay is inconclusive. Run the complete
            # native and Pilot suite before declaring a survivor.
            assert int(log)==len(names)
            (work/src).write_text(case)
            m=report(src,True)
            assert m['failed'] and m['arms']==arms
            witness=next(t['name'] for t in m['entries'][0]['tests'] if t['status']=='failed')
            stage='three-arm'
        witnesses.append(dict(fault=hashlib.sha256(line.encode()).hexdigest(),
                              stage=stage,test=witness))
    assert witnesses and len(witnesses)==len(faults)
    return witnesses
