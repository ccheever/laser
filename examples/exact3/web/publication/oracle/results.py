"""Preserve failed suites as well as successful ones in integration evidence."""
import json, os, re
from pathlib import Path

def collect(stage,text):
    stage['commands'] += [l for l in text.splitlines() if l.startswith('cargo test ')]
    rows=re.findall(r'test result: (?:ok|FAILED)[.] (\d+) passed; (\d+) failed; (\d+) ignored',text)
    stage['suites']=[dict(passed=int(a),failed=int(b),ignored=int(c)) for a,b,c in rows]
    stage['tests']=sum(int(a)+int(b) for a,b,_ in rows)
    stage['passed']=sum(int(a) for a,_,_ in rows)
    stage['failed']=sum(int(b) for _,b,_ in rows)
    stage['ignored']=sum(int(c) for _,_,c in rows)
    stage['failures']=sorted(re.findall(r'^---- (\S+) stdout ----$',text,re.M))

if __name__=='__main__':
    # Capture a direct rerun of the same Cargo test executables after
    # a combined log omitted the libtest stdout on a dependent failure.
    tmp=Path(os.environ['TMPDIR'])
    path=Path('evidence.json')
    report=json.loads(path.read_text())
    assert report['compiler_pin']==os.environ['K_PIN'] and report['rust_pin']==os.environ['EXACT3_PIN']
    stage=report['rung3']
    assert 'failure' in report and stage['status']=='partial adapter only'
    stage['commands']=['python3 -B oracle/adapter/run.py']
    logs=['exact_static_web','caltrain_home','llp1184_web_p2','multi_window_1212','routes']
    text='''cargo test --locked --offline -p exact-static-web --lib --test caltrain-home --test multi_window_1212 --test llp1184_web_p2 --no-fail-fast
cargo test --locked --offline -p exact-web-routes-check --no-fail-fast
'''
    for name in logs:
        suffix='-replayed.log' if name=='routes' else '-linked.log'
        output=(tmp/(name+suffix)).read_text()
        assert output.count('test result: ')==1
        text+='\n'+output
    collect(stage,text)
    assert len(stage['suites'])==len(logs)
    stage['replay']='Direct rerun of the Cargo test executables, RUST_TEST_THREADS=2'
    for name,row in zip(logs,stage['suites']):
        row['binary']=name
    stage['commands'].append('python3 -B oracle/results.py')
    path.write_text(json.dumps(report,indent=2)+'\n')
    print(stage)
