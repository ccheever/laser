"""Compare every reported failing name with stock, including nested test runs."""
import json
from pathlib import Path
import re


def failures(path):
    return set(re.findall(r'(?m)^test (.+) \.\.\. FAILED$',Path(path).read_text()))


def compare(evidence):
    batches=evidence['rung3']
    lead='../oracle/failures/stock-exact-static-web.txt'
    for key in ('stock','stock_web'):
        run=evidence[key]
        assert run['summaries'] and bool(run['exit'])==bool(run['failures']),key
    groups={'web':failures(lead)|set(evidence['stock_web']['failures']),
            'dependent':set(evidence['stock']['failures'])}
    result={}
    for group,stock in groups.items():
        actual=set()
        runs={k:v for k,v in batches.items() if isinstance(v,dict) and
              ((k=='dependent')==(group=='dependent'))}
        assert runs
        for k,v in runs.items():
            assert v.get('passed',0)+v.get('failed',0)+v.get('ignored',0)>0,k
            assert bool(v['exit'])==bool(v.get('failed')),k
            if v['exit']:
                names=failures(v['output'])
                assert v.get('failed') and names,k
                actual.update(names)
        result[group]=dict(stock=sorted(stock),linked=sorted(actual),
                           added=sorted(actual-stock),missing=sorted(stock-actual))
    return result


def verify(evidence):
    result=compare(evidence)
    Path('oracle/parity.json').write_text(json.dumps(result,indent=2)+'\n')
    for k,v in result.items():
        print(k,len(v['linked']),'distinct failure names, added',v['added'],'missing',v['missing'])
    assert all(not v['added'] and not v['missing'] for v in result.values()),'stock and linked failure names differ'
    return result


if __name__=='__main__':
    verify(json.loads(Path('evidence.json').read_text()))
