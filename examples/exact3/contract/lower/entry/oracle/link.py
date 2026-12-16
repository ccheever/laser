"""Select intact declarations from the lead's flat library for small replays."""
import re
from groups import assemble, src, joined, import_records

def subset(text, roots):
    # All production declarations are at column zero. Only reachable
    # dependencies are staged so Pilot needn't parse the full library.
    spans = list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',text,re.M))
    items = {m[1]:text[m.start():n.start() if n else None] for m,n in zip(spans,spans[1:]+[None])}
    assert len(items)==len(spans)
    pending = list(roots)
    active = set()
    while pending:
        name = pending.pop()
        if name in active: continue
        active.add(name)
        code = re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '',items[name])
        pending.extend(set(re.findall(r'\b\w+',code)) & items.keys() - active)
    return '\n'.join(item for name,item in items.items() if name in active)

def prefix(roots):
    source, paths=assemble()
    types=joined(src/'types.lsrk')
    source=source.replace(types,'')
    for p in paths:
        if p.startswith('entry/'):
            source=source.replace(joined(src/p).expandtabs(2),'')
    return types+'\n'+subset(source,roots)
