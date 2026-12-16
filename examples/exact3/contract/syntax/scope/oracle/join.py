"""Select the transitive declarations needed by this group's ABI."""
import re
from pathlib import Path
src=Path(__file__).resolve().parents[1]
def select(parts,roots):
    chunks={}
    for path in parts:
        code=re.sub(r'^\t+',lambda m:'  '*len(m[0]),path.read_text(),flags=re.M)
        for block in re.split(r'(?m)(?=^(?:pub )?(?:const|fn|record|sum) )',code):
            m=re.match(r'(?:pub )?(?:const|fn|record|sum) (\w+)',block)
            if m:
                chunks[m[1]]=block.replace('@export_abi\n','').rstrip()+'\n'
    live=set()
    todo=list(roots)
    while todo:
        key=todo.pop()
        if key in live or key not in chunks:continue
        live.add(key)
        todo.extend(re.findall(r'\b\w+\b',chunks[key]))
    return ''.join(v for k,v in chunks.items() if k in live)
def join():
    paths=[src/f for f in (src/'sources.txt').read_text().splitlines()]
    impl='\n'.join(p.read_text() for p in paths)
    shared=[src.parent/f for f in ('vendor/base/text.lsrk','shared.lsrk','walk/binds.lsrk','walk/walk.lsrk')]
    return select(shared,re.findall(r'\b\w+\b',impl))+impl
if __name__=='__main__':print(join())
