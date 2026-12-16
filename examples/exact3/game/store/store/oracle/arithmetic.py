"""Compare checked and wrapping registration, independently of debug asserts."""
from pathlib import Path
import os
import shutil
import subprocess


def check(here, work, env):
    report=[]
    cmd=['cargo','test','--locked','--offline','--test','arithmetic','--','--nocapture']
    for checked,debug in [('yes','no'),('no','yes')]:
        flags=f'-C overflow-checks={checked} -C debug-assertions={debug}'
        results=[]
        for name in ['answers-stock','answers']:
            folder=work/name
            shutil.copyfile(here/'oracle/arithmetic.rs',folder/'tests/arithmetic.rs')
            settings=dict(env,CARGO_TARGET_DIR=str(folder/('flags-'+checked)),RUSTFLAGS=flags,
                          STORE_BINDINGS=str(work/'store-joined-check/abi/store.rs'),STORE_TEST_PROBE='')
            settings.pop('CARGO_ENCODED_RUSTFLAGS',None)
            run=subprocess.run(cmd,cwd=folder,env=settings,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            assert run.returncode==0,run.stdout[-1500:]
            results.append([s for s in run.stdout.splitlines() if s.startswith('CHECK ')])
        left,right=results
        assert left and left==right,(flags,left,right)
        assert any('overflow' in s for s in left)==(checked=='yes')
        assert any(' Ok(' in s for s in left)==(checked=='no')
        report.append(dict(flags=flags,compared=len(left),outcomes=left))
    return dict(command=' '.join(cmd),profiles=report)
