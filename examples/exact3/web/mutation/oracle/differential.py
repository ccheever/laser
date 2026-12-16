"""Compare every observed failure to the stock control, retaining both exits."""
from collections import Counter
from pathlib import Path
import json

def matching(left,right,linked_exit,rust_exit):
    for group,rc in ((left,linked_exit),(right,rust_exit)):
        if not group['passed']+group['failed']:return False
        if group['failed']!=len(group['failures']):return False
        if rc!=(101 if group['failed'] else 0):return False
    return Counter(left['failures'])==Counter(right['failures'])

def contrast(report):
    integration=report['integration']
    observed=integration['linked']
    assert set(observed)=={'web','dependent'}
    checks={}
    for name,linked in observed.items():
        reference=integration['comparison'].get(name)
        if not reference:
            checks[name]=bool(name=='web' and linked['passed'] and not linked['exit'] and not linked['failed'])
            continue
        assert all(reference['linked'][k]==linked[k] for k in ('passed','failed','ignored','failures'))
        checks[name]=matching(linked,reference['rust'],linked['exit'],reference['exit'])
    hourly=report['hourly']
    a,b=hourly['adapter'],hourly['rust']
    checks['hourly']=bool(a['calls'] and not b['calls'] and a['batches'] and b['batches'] and hourly['same_ordered_reports']
        and not any(hourly[k] for k in ('only_linked','only_rust','different_failure'))
        and matching(a,b,a['exit'],b['exit']))
    a,b=report['scenarios'],report['stock_histories']
    checks['history']=bool(report['equal_histories'] and matching(a['tests'],b['tests'],a['exit'],b['exit']))
    checks['joins']=all(not r['exit'] for r in report['joins'])
    for label,entry in [('broken',dict(passed=0,failed=0,failures=[])),
                        ('extra',dict(passed=1,failed=1,failures=['changed']))]:
        assert not matching(entry,dict(passed=1,failed=1,failures=['stock']),101,101),label
    return dict(matches=checks,passed=all(checks.values()))

if __name__=='__main__':
    data=json.loads(Path('evidence.json').read_text())
    result=contrast(data)
    print(result)
    if not result['passed']:raise SystemExit('Mismatch relative to stock Rust')
