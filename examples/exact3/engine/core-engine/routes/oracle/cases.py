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
        elif op=='empty':
            enabled,result=data
            yield f'(ce_routes_projection(linked: {flag(enabled)}, session_route: false, spelled: false)=={result})'
        elif op=='nav':
            a,b,c,d,result=map(flag,data)
            yield f'(ce_routes_navigates(native_bar: {a}, navigation: {b}, routes: {c}, router: {d})=={result})'
        elif op=='links':
            names='selected properties bit tabs bar key chrome scroll'.split()
            assert len(data)==len(names)+1
            args=', '.join(f'{k}: {v}' for k,v in zip(names,data))
            yield f'(ce_routes_probe_links({args})=={data[-1]})'
        elif op=='dialogs':
            opened,before,result=data
            yield f'ce_routes_check_batch(open: {words(opened)}, before: {words(before,"Q")}, expected: {words(result,"Q")})'
        elif op=='admit':
            x,y=data
            yield f'(ce_session_routes({x})=={flag(y)})'
        else:
            raise ValueError(op)
