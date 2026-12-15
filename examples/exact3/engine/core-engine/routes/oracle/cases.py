import json
from pathlib import Path as P

def inputs():
    trace=P('oracle/captured.json')
    if not trace.exists(): return []
    return sorted(set(record for suite in json.loads(trace.read_text()).values()
                      for case in suite.values() for record in case))

def expressions(words):
    def flag(v):
        assert v in [0,1]
        return str(bool(v)).lower()
    for record in inputs():
        op,raw=record.split(' ',1)
        data=json.loads(raw)
        if op=='entry':
            prior,native,tab,i,p,grouped,g,local,stack,visit,*d=data
            yield f'ce_routes_check_entry(prior: {words(prior)}, native: {flag(native)}, tab: {flag(tab)}, ordinal: {i}, presentation: {p}, grouped: {flag(grouped)}, root: {g}, local: {local}, stack: {stack}, expected: {words(d)})'
        elif op=='coverage':
            t,a,b,rows,result=data
            yield f'ce_routes_check_coverage(tabs: {flag(t)}, start: {a}, end: {b}, data: {words(rows)}, expected: {words(result)})'
        elif op=='admit':
            x,y=data
            yield f'(ce_session_routes({x})=={flag(y)})'
        else:
            raise ValueError(op)
