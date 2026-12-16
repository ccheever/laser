"""Run each assigned test separately to isolate its first-use binding trace."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

sys.path[0]=str(Path('oracle').resolve())
parse=runpy.run_path('holds/oracle/adapter/integration.py')['parse']


def observe(work,stock,adapted):
    _,reference,_=parse(stock.read_text())
    _,cases,paths=parse(adapted.read_text())
    assert reference==cases
    env=dict(os.environ,HOLDS_PROBE='trace')
    for name in ('SHAPES_PROGRAMS','SHAPES_REPLAY'):
        env.pop(name,None)
    trace={}
    for suite,tests in cases.items():
        for name,status in sorted(tests.items()):
            cmd=[paths[suite],'--nocapture','--test-threads=1','--exact',name]
            if status=='ignored':
                assert (suite,name)==('shapes','wide')
                cmd.append('--ignored')
            text=subprocess.check_output(cmd,env=env,cwd=work/'adapted/game/store',
                                         stderr=subprocess.STDOUT,text=True)
            assert 'test result: ok. 1 passed' in text
            trace[suite+'/'+name]=sorted(set(re.findall(r'CALLED (gs_\w+)',text)))
    no_calls=[name for name,events in trace.items() if not events]
    print(len(trace),'cases. No product call:',no_calls,flush=True)
    assert no_calls==['fallback/seeded_the_replaced_sentences_are_refused']
    out=dict(compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
             rust_pin=os.environ['EXACT3_PIN'],command='HOLDS_PROBE=trace <binary> --nocapture --test-threads=1 --exact <case> [--ignored]',
             product_cases=len(trace)-len(no_calls),judge_only=no_calls,
             bindings={key:' '.join(events) for key,events in trace.items()})
    path=Path('holds/oracle/adapter/traces.json')
    path.write_text(json.dumps(out,indent=2)+'\n')
    collect(work,path,out)


def collect(work,path,traces):
    data=json.loads((work/'latest.json').read_text())
    delivery=json.loads(Path('holds/oracle/delivery/evidence.json').read_text())
    assert not data['failures'] and not delivery['failures']
    for pin in ['compiler_pin','rust_pin']:
        assert data[pin]==delivery[pin]==traces[pin]
    assert data['host']==delivery['host'] and data['rustc']==delivery['rustc']
    cases=data['rung3']['assigned']
    assert {suite+'/'+name for suite,names in cases.items() for name in names}==set(traces['bindings'])
    data['rung3']['traces']=dict(file=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                                 product_cases=traces['product_cases'],judge_only=traces['judge_only'])
    data['commands']['traces']=[traces['command']]
    data['commands'].update(delivery['commands'])
    data['delivery']={k:delivery[k] for k in ['tests','arms','wasm_tests','proof','source_sha256']}
    audit=Path('holds/audit.json')
    if audit.exists():
        result=json.loads(audit.read_text())
        current=runpy.run_path('holds/oracle/sweep.py')['inputs']()
        if all(result.get(k)==v for k,v in current.items()):
            data['audit']=result
    Path('holds/evidence.json').write_text(json.dumps(data,indent=2)+'\n')


if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'holds-check'
    observe(work,work/'baseline.log',work/'integrated.log')
