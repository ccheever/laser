"""Stage the private declaration closure of the plan page projector."""
from pathlib import Path
import re

def projection():
    files=['types','entry','reader','code/layout','code/bytecode','code/decode','code/unsettled','code/page']
    definitions={}
    for file in files:
        name=file+'.lsrk'
        data=(Path('vendor/plan')/name).read_bytes()
        assert data==(Path('../../plan')/name).read_bytes()
        src=data.decode()
        starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)',src,re.M))
        for i,m in enumerate(starts):
            end=starts[i+1].start() if i+1<len(starts) else len(src)
            definitions[m[1]]=src[m.start():end]
    todo={'plan_code_project','plan_code_decode'}
    needed=set()
    while todo:
        key=todo.pop()
        needed.add(key)
        todo.update((set(re.findall(r'\b\w+\b',definitions[key]))&definitions.keys())-needed)
    return '\n'.join(body for key,body in definitions.items() if key in needed)
