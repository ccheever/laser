"""Keep a mutation trial local to the tested entry and its transitive callees."""
import re

def select(body,job):
    head=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)')
    starts=list(head.finditer(body))
    items={m[1]:body[m.start():starts[i+1].start() if i+1<len(starts) else len(body)]
           for i,m in enumerate(starts)}
    assert len(items)==len(starts)
    jobs=[job] if isinstance(job,str) else job
    todo={k if k.startswith('test_ms_limit_') else 'ms_'+k for k in jobs}
    seen=set()
    while todo:
        name=todo.pop()
        seen.add(name)
        todo.update((set(re.findall(r'\b\w+\b',items[name])) & items.keys())-seen)
    return '\n'.join(s for k,s in items.items() if k in seen)
