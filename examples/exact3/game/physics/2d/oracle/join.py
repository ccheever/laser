"""Select whole dependency declarations by transitive reference. No vendored edits."""
from pathlib import Path
import re

def join(contacts=True):
    files=sorted([*Path(".").glob("*.lsrk"),*Path("solver").glob("*.lsrk"),*Path("ccd").glob("*.lsrk")])
    if not contacts:
        files=[p for p in files if p.name not in ('hull.lsrk','sweep.lsrk')]
    local='\n'.join(p.read_text() for p in files)
    if not contacts:
        local=local.split('\n// Convex part and the optional adjacency')[0]
    parts={}
    for name in ['math/types','math/scalar','math/vector','math/turn','math/power','collide/rigid/part','physics/core/admission','physics/core/types','physics/core/math','physics/core/wide']:
        text=Path('vendor/game/'+name+'.lsrk').read_text()
        for m in re.finditer(r'(?m)^(?:pub )?(?:record|const|fn|sum) (\w+).*\n(?:\t.*\n|\n|//.*\n)*', text):
            assert m[1] not in parts,m[1]
            parts[m[1]]=m[0]
    needed=set()
    queue=[local]
    while queue:
        for name in re.findall(r'\b\w+\b',queue.pop()):
            if name in parts and name not in needed:
                needed.add(name)
                queue.append(parts[name])
    return '\n'.join(text for name,text in parts.items() if name in needed)+'\n'+local

if __name__=='__main__':
    print(join())
