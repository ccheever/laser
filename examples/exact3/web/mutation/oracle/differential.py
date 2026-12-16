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
        assert reference,name
        assert all(reference['linked'][k]==linked[k] for k in ('passed','failed','ignored','failures'))
        stock=reference['rust']
        checks[name]=matching(linked,stock,linked['exit'],reference['exit']) and all(
            linked[k]==stock[k] for k in ('passed','ignored'))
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

def publication_controls(work,publish):
    """Reject incomplete results without changing either published file."""
    from tempfile import TemporaryDirectory
    checks=[]
    with TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        (root/'oracle').mkdir()
        evidence=root/'evidence.json'
        output=root/'oracle/integration-output.txt'
        evidence.write_text('{}\n')
        output.write_text('published')
        (root/'integration-output.txt').write_text('unpublished')
        for reason in ['hourly','differential','strict']:
            data=dict(hourly_observed=reason!='hourly',differential=dict(passed=reason!='differential'),suites_passed=False)
            try:publish(root,root,data,reason=='strict')
            except SystemExit as error:assert error.code
            else:raise AssertionError('accepted '+reason)
            assert json.loads((root/'failed-evidence.json').read_text())==data
            assert evidence.read_text()=='{}\n' and output.read_text()=='published'
            checks.append(reason)
    return checks
