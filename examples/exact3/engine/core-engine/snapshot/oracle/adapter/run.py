import os
import re
import subprocess
from .install import install


def integrated(rust,work,abi,parts):
    tree=install(rust,work,abi,parts)
    report={'commands':[], 'suites':{}}
    def suite(name,package,*options,stock=False):
        args=['cargo','test','--offline','--locked','-p',package,*options]
        report['commands'].append(('stock ' if stock else 'adapter ')+' '.join(args))
        log=work/(name+'.log')
        print(name,flush=True)
        with log.open('w') as f:
            proc=subprocess.run(args,cwd=rust if stock else tree,stdout=f,stderr=subprocess.STDOUT)
        data=log.read_text()
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',data)
        result=dict(exit=proc.returncode,passed=sum(int(c[0]) for c in counts),
                    failed=sum(int(c[1]) for c in counts),ignored=sum(int(c[2]) for c in counts))
        report['suites'][name]=result
        if proc.returncode:
            print(data[-1800:])
            result['error']=data[data.find('error['):][:850] if 'error[' in data else data[-1000:]
        print(result,flush=True)
        return result
    engine='exact-core-engine'
    opts=['--features','development']
    dep=suite('dependent','exact-style')
    full=suite('engine',engine,*opts)
    if full['exit']:
        unit=suite('engine_lib',engine,*opts,'--lib')
        if 'missing field `clipboard`' in full['error']:
            stock=suite('stock_contract',engine,*opts,'--test','contract',stock=True)
            assert 'missing field `clipboard`' in stock.get('error','')
    report['passed']=all(r['exit']==0 for r in report['suites'].values())
    return report
