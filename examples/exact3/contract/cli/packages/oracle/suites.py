"""Run stock and adapted binaries with the pinned CLI test inputs."""
import os, re, sys, tempfile
from group_runner import run, work, rust, repo, oracle, evidence, failures, clean

def suites(modules):
    tools=repo.parent/'oracle/adapter'
    run(3,'stage',['python3',tools/'integrate.py','stock'])
    env=dict(CLI_WORK=str(work),TMPDIR=tempfile.mkdtemp(dir=work.parent,prefix='fixtures-'))
    (work/'link.rs').write_text(''.join(f'#[path="abi/{m}.rs"] pub mod {m};\n' for m in modules))
    run(3,'link',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                  'link.rs','-Lnative=.',*['-lstatic='+m for m in modules]])
    src=work/'tree/contract/cli/src'
    for f in [src/'declaration.rs',src/'package_views.rs',*(src/'declaration').glob('*.rs')]:
        f.touch()
    pairs=[]
    for arm in ('stock','adapter'):
        if arm=='adapter':
            run(3,'install',['python3',oracle/'adapter/install.py'])
            env.update(RUSTC_WRAPPER=str(tools/'compiler.py'),RUSTDOCFLAGS='-L dependency='+str(work))
        log=run(3,arm,['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p',
                       'exact-agent-mcp','--','--test-threads=2'],cwd=work/'tree',exits=(0,101),**env)
        contract,dep=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',log,maxsplit=1,flags=re.M)
        def totals(text):
            matches=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M)
            assert matches
            return dict(zip(('passed','failed','ignored'),[sum(map(int,col)) for col in zip(*matches)]))
        cases=re.findall(r'^test ((?:packages|package_designs|package_icons|declaration)::.*?) \.\.\. (ok|FAILED)$',contract,re.M)
        failed=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',log,re.M))
        results=dict(contract=totals(contract),dependent=totals(dep),failed=failed,assigned=dict(cases))
        assert cases and results['dependent']['passed']>0
        if failed:
            results['failure_output']=clean('\n'.join(re.findall(r"^thread .*?panicked at .*?\n.*?$",log,re.M)))
        evidence['rungs']['3'][-1].update(results)
        pairs.append(results)
        print(arm,results['contract'],results['dependent'],len(cases))
    a,b=pairs
    evidence['new_failures']=sorted(set(b['failed'])-set(a['failed']))
    evidence['rung3_passed']=all(not r['failed'] and r['contract']['failed']==0 and
                                 r['dependent']['failed']==0 for r in pairs)
    if evidence['new_failures'] or a['assigned']!=b['assigned'] or a['dependent']!=b['dependent']:
        failures.append('integration regression')
