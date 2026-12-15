"""Extract a single replay and its unchanged transitive callees for mutation runs."""
import re
def focus(src,tests):
    units=re.split(r'(?=^(?:@export_abi|(?:pub )?fn |record |sum |const ))',src,flags=re.M)
    defs={}
    for i,unit in enumerate(units):
        m=re.match(r'(?:pub )?(?:fn|record|sum|const) (\w+)',unit)
        if m: defs[m[1]]=i
    todo=list(tests)
    seen=set()
    while todo:
        key=todo.pop()
        if key in seen:continue
        seen.add(key)
        unit=units[defs[key]]
        todo.extend(x for x in re.findall(r'\b\w+\b',unit) if x in defs)
    return ''.join(units[i] for i in sorted(defs[k] for k in seen))
