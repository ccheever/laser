"""Link whole declarations reachable from the lane, retaining original vendor files."""
from pathlib import Path
import re
def joined(wire=False, test_roots=""):
    impl='\n'.join(Path(x).read_text() for x in Path('order').read_text().split())
    definitions={}
    for p in sorted(Path('vendor').rglob('*.lsrk')):
        s=p.read_text()
        items=list(re.finditer(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+)',s))
        for i,m in enumerate(items):
            key=m[1]
            assert key not in definitions,(p,key)
            end=items[i+1].start() if i+1<len(items) else len(s)
            definitions[key]=s[m.start():end]
    pending=[impl, test_roots]
    if wire: pending.append(" ".join(k for k in definitions if k.startswith(("sw_","Sw","SW_"))))
    used=set()
    while pending:
        names=set(re.findall(r'\b\w+\b',pending.pop()))
        for name in names.intersection(definitions).difference(used):
            used.add(name)
            pending.append(definitions[name])
    return '\n'.join([body for key,body in definitions.items() if key in used]+[impl])

def focused(source,names):
    """Keep just the named tests and their transitive declarations in link order."""
    items=list(re.finditer(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+)',source))
    defs={m[1]:source[m.start():items[i+1].start() if i+1<len(items) else len(source)]
          for i,m in enumerate(items)}
    assert len(items)==len(defs) and names and set(names)<=defs.keys()
    used=set()
    pending=list(names)
    while pending:
        name=pending.pop()
        if name in used: continue
        used.add(name)
        pending.extend(set(re.findall(r'\b\w+\b',defs[name])).intersection(defs))
    return '\n'.join(body for key,body in defs.items() if key in used)
