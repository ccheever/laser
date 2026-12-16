import os
import re
import subprocess
import tempfile
from pathlib import Path
from .install import install


def runner(rust,work,tree,report):
    logs=Path(tempfile.mkdtemp(prefix='suites-', dir=work))
    print('Cargo logs in',logs,flush=True)
    def suite(name,package,*options,stock=False):
        args=['cargo','test','--offline','--locked','-p',package,*options]
        report['commands'].append(('stock ' if stock else 'adapter ')+' '.join(args))
        log=logs/(name+'.log')
        print(name,flush=True)
        with log.open('w') as f:
            env=os.environ.copy()
            if not stock:
                env['CARGO_TARGET_DIR']=str(work/'adapted')
            proc=subprocess.run(args,cwd=rust if stock else tree,env=env,stdout=f,stderr=subprocess.STDOUT)
        data=log.read_text()
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',data)
        result=dict(exit=proc.returncode,passed=sum(int(c[0]) for c in counts),
                    failed=sum(int(c[1]) for c in counts),ignored=sum(int(c[2]) for c in counts))
        result['failed_tests']=sorted(re.findall(r'(?m)^test (.*?) \.\.\. FAILED$',data))
        report['suites'][name]=result
        if proc.returncode:
            print(data[-1800:])
            errors=re.findall(r'error\[.*?\n.*?\n.*?\n.*',data)
            errors+=re.findall(r'(?m)^test .*? \.\.\. FAILED$|^called .*?lake build: .*$',data)
            message='\n'.join(dict.fromkeys(errors)) or data
            for path in [work,tree,rust]:
                message=message.replace(str(path),'<'+path.name+'>')
            result['error']=message[:1600]
        print(result,flush=True)
        return result
    return suite


def supplemental(rust,suite):
    # Keep the failed full gate. Exercise every other integration binary
    # and compare unavailable Lean tooling with the stock contract oracle.
    targets=sorted(p.stem for p in (rust/'engine/core-engine/tests').glob('*.rs')
                   if p.stem!='contract')
    other=suite('engine_other_tests','exact-core-engine','--features','development',
                '--no-fail-fast',*(arg for t in targets for arg in ('--test',t)))
    if other['failed'] and all(t.startswith('oracle::') for t in other['failed_tests']):
        suite('stock_oracle','exact-core-engine','--features','development','--test','oracle',stock=True)


def matches_stock(suites):
    # The pinned contract target cannot compile. Only accept the same
    # diagnostic at the same source location, then check every other test.
    if all(r['exit']==0 for r in suites.values()):
        return True
    if not {'engine','stock_contract','engine_lib','dependent','engine_other_tests'} <= suites.keys():
        return False
    if suites['dependent']['exit'] or suites['engine_lib']['exit']:
        return False
    full,stock = suites['engine'],suites['stock_contract']
    if (full['exit'] != stock['exit'] or full['failed'] or full.get('error') != stock.get('error')
            or 'missing field `clipboard`' not in full.get('error','')):
        return False
    other=suites['engine_other_tests']
    if not other['exit']:
        return True
    reference=suites.get('stock_oracle')
    if not reference or other['exit'] != reference['exit']:
        return False
    names=other['failed_tests']
    return (0 < len(names) == other['failed'] == reference['failed']
            and names == reference['failed_tests']
            and sorted(other['error'].splitlines()) == sorted(reference['error'].splitlines()))


def integrated(rust,work,abi,parts):
    tree=install(rust,work,abi,parts)
    report={'commands':[], 'suites':{}}
    if 'mount' in parts:
        from .compare import exercise as compare_eval
        report["evaluation_abi"]=compare_eval(rust,work,tree,abi,parts)
        from .owner import exercise
        report['projection_abi']=exercise(work,abi)
        from .refusal import exercise as pair_refusal
        report['pair_refusal']=pair_refusal(work)
    suite=runner(rust,work,tree,report)
    engine='exact-core-engine'
    opts=['--features','development']
    suite('dependent','exact-style')
    full=suite('engine',engine,*opts)
    if full['exit']:
        suite('engine_lib',engine,*opts,'--lib')
        if 'missing field `clipboard`' in full['error']:
            stock=suite('stock_contract',engine,*opts,'--test','contract',stock=True)
            assert 'missing field `clipboard`' in stock.get('error','')
            supplemental(rust,suite)
    report['passed']=all(r['exit']==0 for r in report['suites'].values())
    report['comparison_passed']=matches_stock(report['suites'])
    return report
