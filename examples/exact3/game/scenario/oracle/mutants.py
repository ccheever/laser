"""Keep exact bodies reachable from the selected tests. K has no dynamic calls."""
import re

def select(source, group=None, file=None):
    declaration=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)',re.M)
    matches=list(declaration.finditer(source))
    parts={m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)]
           for i,m in enumerate(matches)}
    assert len(parts)==len(matches)
    if file:
        affected={m[1] for m in declaration.finditer(file)}
        while True:
            new={n for n,v in parts.items() if n not in affected and
                 affected.intersection(re.findall(r'\b[A-Za-z_]\w*\b',v))}
            if not new: break
            affected.update(new)
        stack=[n for n in affected if n.startswith('test_sc_')]
    else:
        stack=[name for name in parts if name.startswith('test_sc_'+group+'_')]
    assert stack
    live=set()
    while stack:
        name=stack.pop()
        if name in live: continue
        live.add(name)
        # Lexical overapproximation also retains indirect constants and records.
        stack.extend(n for n in re.findall(r'\b[A-Za-z_]\w*\b',parts[name]) if n in parts and n not in live)
    return ''.join(v for k,v in parts.items() if k in live)
