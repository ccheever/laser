"""Run each assigned test separately to isolate its first-use binding trace."""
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
    Path('holds/oracle/adapter/traces.json').write_text(json.dumps(out,indent=2)+'\n')


if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'holds-check'
    observe(work,work/'baseline.log',work/'integrated.log')
