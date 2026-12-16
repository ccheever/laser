"""Join the reachable provider declarations in lead order for a standalone group."""
from pathlib import Path
import re
import os

def dependencies(code):
    lead=Path(os.environ.get('CAP_LEAD','..')).resolve()
    sources=[lead/'controls/gesture_hooks.lsrk']
    for path in (lead/'selection/order').read_text().splitlines():
        if path and not path.startswith('#'):
            sources.append(lead/'selection'/path)
    blocks={}
    for path in sources:
        data=path.read_text()
        for m in re.finditer(r'^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+[ \t][^\n]*)*',data,re.M):
            blocks[m[1]]=m[0]
    supplied=set(re.findall(r'^(?:pub )?(?:record|const|fn) (\w+)\b',code,re.M))
    need=set()
    def visit(body):
        for name in re.findall(r'\b\w+\b',re.sub(r'//[^\n]*|b"(?:\\.|[^"\\])*"','',body)):
            if name in blocks and name not in supplied and name not in need:
                need.add(name)
                visit(blocks[name])
    visit(code)
    return '\n\n'.join(v for k,v in blocks.items() if k in need)+'\n'
