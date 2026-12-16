"""Regression cases for the two early exits in the independent run."""
import suite

def check(rows):
    a,b=suite.gates
    stock={a:'FAILED', b:'FAILED', 'public':'ok'}
    capture=dict(stock, probe='ok')
    lines=''.join(f'---- {name} stdout ----\npanicked at growth.rs:{line}:9:\ncheck-failed: the integrated gate failed\n'
                  for name,line in suite.gates.items())
    suite.check_gates(stock,lines)
    failed=suite.compare_results(stock,capture,stock)
    # Simulate the gate stopping both selected cases before policy.
    short={k:v for k,v in rows.items() if k not in failed}
    suite.compare_vectors(short,failed,False)
    checks=[
        lambda: suite.check_gates(stock,lines.replace('check-failed','other')),
        lambda: suite.compare_results(stock,capture,{**stock,a:'ok'}),
        lambda: suite.compare_results(stock,dict(capture,probe='FAILED'),stock),
        lambda: suite.compare_results(stock,{**capture,b:'ok'},stock),
        lambda: suite.compare_vectors({},failed,False),
        lambda: suite.compare_vectors({**short,a:{b'unrecorded'}},failed,False),
    ]
    for bad in checks:
        try: bad()
        except AssertionError: continue
        raise AssertionError('suite accepted inconsistent results')
    return dict(synthetic_gate_failures=len(failed),inconsistencies_refused=len(checks))
