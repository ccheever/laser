"""Compare whole suites with their own stock failures, keeping failures visible."""
import re

def suites(tree, work, run, record, phase):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast',
         '-p','exact-apple-session','-p','exact-apple-origin','--features','gestures']
    result=run(cmd, tree, negative=None)
    (work/(phase+'-full.log')).write_text(result)
    tests={'session':[],'origin':[]}
    failures=[]
    diagnostics=[]
    for line in result.splitlines():
        if line.startswith('     Running ') or line.startswith('   Doc-tests '):
            group='origin' if 'exact-apple-origin' in line or 'exact_apple_origin' in line else 'session'
        if line.startswith('test ') and line.endswith(' ... ok'):
            tests[group].append(line.split()[1])
        if line.startswith('test ') and line.endswith(' ... FAILED'):
            failures.append(line.split()[1])
        if 'Swift has ' in line or 'contains process state:' in line or line.startswith('error['):
            diagnostics.append(line.replace(str(tree)+'/',''))
    outcome=dict(exit=record['commands'][-1]['exit'],passed={k:len(v) for k,v in tests.items()},
                 failed=sorted(failures),diagnostics=sorted(diagnostics))
    print(phase,outcome,flush=True)
    record[phase+'_full']=outcome
    if outcome['exit'] and not failures:
        raise RuntimeError(result[-2000:])
    assert all(tests.values())
    return {k:sorted(v) for k,v in tests.items()}
