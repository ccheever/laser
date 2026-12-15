# Keep every controller that calls the edited function, directly or
# transitively. The complete, unedited suite always runs first. There
# are no function pointers in these units, so this graph is static.
import re
from functools import lru_cache
@lru_cache(maxsize=2)
def graph(src):
    parts=re.split(r'(?m)(?=^(?:@export_abi\n|(?:pub )?fn |const |record ))',src)
    blocks=[]
    for part in parts:
        if blocks and blocks[-1].strip()=='@export_abi':
            part=blocks.pop()+part
        blocks.append(part)
    defs={}
    for part in blocks:
        m=re.search(r'^(?:pub )?fn (\w+)\(',part,re.M)
        if m:defs[m[1]]=part
    edges={name:set(re.findall(r'\b(\w+)\(',body)) & defs.keys() for name,body in defs.items()}
    tests={}
    for root in defs:
        if not root.startswith('test_gd_'):continue
        todo=[root]
        seen=set()
        while todo:
            name=todo.pop()
            if name in seen:continue
            seen.add(name)
            todo.extend(edges[name]-seen)
        tests[root]=seen
    return blocks,defs,tests

def focus(src,before):
    blocks,defs,tests=graph(src)
    target,=[name for name,body in defs.items() if before in body]
    needed=set().union(*(calls for calls in tests.values() if target in calls))
    assert target in needed, target
    omit={body for name,body in defs.items() if name not in needed}
    return ''.join(block for block in blocks if block not in omit)

