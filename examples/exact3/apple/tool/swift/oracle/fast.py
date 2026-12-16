"""Keep only declarations reachable from the selected mutation probes."""
import re

decl=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:const|fn|record) (\w+)\b')
def used(s):
    body=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',s)
    return set(re.findall(r'\b\w+\b',body))

def project(src,cases):
    items=list(decl.finditer(src))
    body={m[1]:src[m.start():items[i+1].start() if i+1<len(items) else len(src)] for i,m in enumerate(items)}
    assert len(body)==len(items)
    need=used(cases)
    todo=list(need)
    while todo:
        name=todo.pop()
        if name not in body:continue
        add=used(body[name])-need
        todo.extend(add)
        need.update(add)
    imports=re.match(r'from "types.lsrk" import (.+)',src)
    types=[t for t in imports[1].split(', ') if t in need]
    head='from "types.lsrk" import '+', '.join(types)+'\n' if types else ''
    return head+''.join(t for k,t in body.items() if k in need)
