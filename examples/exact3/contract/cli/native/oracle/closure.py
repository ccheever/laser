"""Collect whole reachable K declarations in the provider's join order."""
import re
from pathlib import Path
def closure(files, roots):
    decls={}
    names=re.compile(r'^(?:pub )?(?:fn|record|const|sum) (\w+)\b.*(?:\n(?:[ \t].*|(?=\n)))*',re.M)
    for file in files:
        for d in names.finditer(file.read_text()):
            decls[d[1]]=(file,d[0])
    todo=roots[:]
    keep=set()
    while todo:
        name=todo.pop()
        if name in keep: continue
        keep.add(name)
        for n in re.findall(r'\b\w+\b',decls[name][1]):
            if n in decls: todo.append(n)
    return ('\n\n'.join(d.expandtabs(2) for n,(_,d) in decls.items() if n in keep),
            {p for n,(p,_) in decls.items() if n in keep})
