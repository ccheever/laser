"""Link only referenced declarations from byte-identical dependency snapshots."""
from pathlib import Path
import re
def source(names):
    body='\n'.join(Path(name+'.lsrk').read_text() for name in names)
    declarations={}
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        text=path.read_text()
        starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) +(\w+)',text,re.M))
        for i,m in enumerate(starts):
            end=starts[i+1].start() if i+1<len(starts) else len(text)
            assert m[1] not in declarations, (path,m[1])
            declarations[m[1]]=text[m.start():end]
    selected=set()
    pending=set(re.findall(r'\w+',body)) & declarations.keys()
    while pending:
        key=pending.pop()
        selected.add(key)
        pending.update((set(re.findall(r'\w+',declarations[key])) & declarations.keys())-selected)
    return '\n'.join(v for k,v in declarations.items() if k in selected)+'\n'+body
