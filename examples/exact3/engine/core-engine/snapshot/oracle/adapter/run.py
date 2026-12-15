import os
import re
import subprocess
import tempfile
from pathlib import Path
from .install import install


def integrated(rust,work,abi,parts):
    tree=install(rust,work,abi,parts)
    logs=Path(tempfile.mkdtemp(prefix='suites-', dir=work))
    print('Cargo logs in',logs,flush=True)
    report={'commands':[], 'suites':{}}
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
        report['suites'][name]=result
        if proc.returncode:
            print(data[-1800:])
            result['error']='\n'.join(dict.fromkeys(re.findall(r'error\[.*?\n.*?\n.*?\n.*',data)))[:1600] or data[-1000:]
        print(result,flush=True)
        return result
    engine='exact-core-engine'
    opts=['--features','development']
    suite('dependent','exact-style')
    full=suite('engine',engine,*opts)
    if full['exit']:
        suite('engine_lib',engine,*opts,'--lib')
        if 'missing field `clipboard`' in full['error']:
            stock=suite('stock_contract',engine,*opts,'--test','contract',stock=True)
            assert 'missing field `clipboard`' in stock.get('error','')
            # Retain the failed full gate. Independently exercise every
            # other integration binary, even when one of them fails.
            targets=sorted(p.stem for p in (rust/'engine/core-engine/tests').glob('*.rs')
                           if p.stem!='contract')
            suite('engine_other_tests',engine,*opts,'--no-fail-fast',
                  *(arg for t in targets for arg in ('--test',t)))
    report['passed']=all(r['exit']==0 for r in report['suites'].values())
    return report
