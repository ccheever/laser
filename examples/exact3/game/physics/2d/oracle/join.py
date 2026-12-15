"""Select whole dependency declarations by transitive reference. No vendored edits."""
from pathlib import Path
import re

def join(contacts=True,plan=False,admit=False):
    files=sorted([*Path(".").glob("*.lsrk"),*Path("solver").glob("*.lsrk"),*Path("ccd").glob("*.lsrk")])
    if not contacts:
        files=[p for p in files if p.name not in ('hull.lsrk','sweep.lsrk')]
    local='\n'.join(p.read_text() for p in files)
    local=re.sub(r'(?m)^from "fields.lsrk" import .*$', '', local).replace('pub record ','record ')
    # Optional test builds omit the contact, scheduling or admission
    # types. The scalar body cell follows those groups and is always live.
    marker='\n// FixedArray cells require flat numeric fields.'
    local,cell=local.split(marker)
    local+=marker+cell if admit else ''
    if admit:
        local+='\n'+Path('body/admit.lsrk').read_text()
    else:
        local=local.split('\n// Input columns and the derived body')[0]
    if plan:
        for path in sorted(Path('solver/plan').glob('*.lsrk')):
            local+='\n'+re.sub(r'(?m)^from "fields.lsrk" import .*$', '', path.read_text())
    else:
        local=local.split('\n// Solver row scheduling.')[0]
    if not contacts:
        local=local.split('\n// Convex part and the optional adjacency')[0]
    if not admit:local+=marker+cell
    parts={}
    game=['math/types','math/scalar','math/vector','math/turn','math/power','collide/rigid/part','physics/core/admission','physics/core/types','physics/core/math','physics/core/wide','physics/core/batches','physics/core/boundary']
    for name in ['game/'+g for g in game]+['base/libm/'+g for g in ['elementary','single','logarithm']]:
        text=Path('vendor/'+name+'.lsrk').read_text()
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

def write_graph(folder,code):
    """Keep shared rows nominal at the ABI. Fixed arrays in the replay
    tests require local declarations of these same rows."""
    import hashlib
    fields=Path('solver/fields.lsrk').read_text()
    flat=fields.replace('pub record ','record ')
    assert code.count(flat)==1
    names=re.findall(r'(?m)^pub record (\w+):',fields)
    uses='from "fields.lsrk" import '+', '.join(names)
    module=uses+'\n'+code.replace(flat,'')
    graph=folder/'graph'
    graph.mkdir(exist_ok=True)
    sources={'p2.lsrk':module,'fields.lsrk':fields}
    for name,text in sources.items():(graph/name).write_text(text)
    return {name:hashlib.sha256(text.encode()).hexdigest() for name,text in sources.items()}
