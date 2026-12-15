"""Run unmodified Cargo suites against the K-backed constructor."""
import json
import os
from pathlib import Path
import re
import shutil

def integrated(run,work,oracle,rust,evidence):
    def suite(output):
        counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',output)
        passed=sum(int(x) for x,_ in counts)
        ignored=sum(int(y) for _,y in counts)
        names=sorted(re.findall(r'^test (.+?) \.\.\. (ok|ignored)\b',output,re.M))
        assert passed and len(names)==passed+ignored,(len(names),passed,ignored)
        evidence['rungs']['3'][-1].update(passed=passed,ignored=ignored)
        return names
    env=os.environ
    adapter=oracle/'adapter'
    evidence['rungs']['3']=[]
    laser=env['LASER']
    run('python3',adapter/'overlay.py','source',rung=1)
    run(laser,'verify','construct.lsrk','--target=native64','--lean','--json',rung=1)
    run(laser,'build','construct.lsrk','--owner','PlanConstruction',
        '--release','--lean','--static-lib','libconstruct.a','--emit-abi','constructabi',rung=1)
    run('python3',adapter/'overlay.py',rung=3)
    run('python3',adapter/'faults.py','bind',rung=3)
    original=run('cargo','test','--offline','--locked','--release','-p','exact-plan','--','--show-output',cwd=rust,rung=3)
    (work/'stock.log').write_text(original)
    expected=suite(original)
    flags=f'--extern plan_builder_k={work}/libplan_builder_k.rlib -L dependency={work}'
    env.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_TARGET_DIR=str(work/'target'),CARGO_PROFILE_TEST_DEBUG='0')
    evidence['adapter']=dict(rustflags=flags.replace(str(work),'$WORK'),bypassed='plan/src/builder.rs')
    for package,args in [('exact-plan',['--release']),('contract-lower',['--test','attr_cuts'])]:
        output=run('cargo','test','--offline','--locked','-p',package,*args,'--','--show-output',cwd=work/'overlay',rung=3)
        (work/(package+'.log')).write_text(output)
        names=suite(output)
        if package=='exact-plan':
            assert names==expected,(set(names)-set(expected),set(expected)-set(names))
        observed=output.count('K builder publish returned')
        assert observed,package
        evidence['rungs']['3'][-1]['observed']=observed
    if not (work/'scenario.bin').exists():
        raise ValueError('run the stock scenario first')
    shutil.copyfile(work/'scenario.bin',work/'stock-scenario.bin')
    flags=flags.replace('libplan_builder_k.rlib','libplan_builder_k-negative.rlib')
    env.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    output=run('cargo','build','--offline','--locked','-p','exact-plan','--release','--message-format=json',cwd=work/'overlay',rung=3)
    (work/'negative-build.log').write_text(output)
    run('python3',adapter/'faults.py',rung=3)
    bypass=json.loads((work/'binding_refusals.json').read_text())
    assert len(bypass)==93 and all(bypass.values())
    evidence['adapter']['refused']=bypass
