"""Join core-route with the shared location sources in core-eval."""
from pathlib import Path
import re
root=Path('vendor/route')
def program():
    parts=[]
    # Same scratch lowering as core-route. Keep the invariant first.
    loops={
        'vendor/route/codec': ('h[5]==0','depth<=128','h[5]!=0'),
        'vendor/route/index': ('rtLen(a: todo, h: h)>=2 and h[5]==0','best>=0','rtLen(a: todo, h: h)<2 or h[5]!=0'),
        'vendor/route/table': ('h[5]==0','row>=0','h[5]!=0'),
    }
    for stem in (root/'order').read_text().split():
        if stem in ['values','selection','oracle/space']:continue
        origin=Path('vendor/eval/vendor/core-route') if stem.startswith('vendor/location/') else root
        code=(origin/(stem+'.lsrk')).read_text()
        if stem in loops:
            guard,bound,stop=loops[stem]
            old=f'while {guard}:\n    invariant {bound}'
            assert code.count(old)==1
            code=code.replace(old,f'while true:\n    invariant {bound}\n    if {stop}: break')
        if stem.startswith('vendor/'):
            code=re.sub('^(from .*|@export_abi)$','',code,flags=re.M)
        parts.append(code)
    return '\n'.join(parts)

def bridge():
    wire=(root/'oracle/adapter/wire.rs').read_text()
    wire=wire[:wire.index('    // Route rows')]+wire[wire.index('    pub fn plan'):]
    return 'mod route_columns {\n'+wire+'\n}\n'+Path('oracle/route.rs').read_text()
