"""Joined definitions satisfy sibling function imports. Record imports stay."""
import re
from pathlib import Path

def assemble():
    paths=list(map(Path,Path('order').read_text().splitlines()))
    names={p.name for p in paths}
    def unit(path):
        def imported(m):
            if m[1]=='types.lsrk' or m[1] not in names: return m[0]
            if path.name not in ('pull.lsrk','json.lsrk','symbols.lsrk'): raise ValueError(path)
            return ''
        return re.sub(r'^from "([^"]+)" import .*$',imported,path.read_text(),flags=re.M)
    body='\n'.join(map(unit,paths))
    headers=[]
    for module in ('fields','types'):
        pattern=rf'^from "{module}.lsrk" import (.*)$'
        imports=re.findall(pattern,body,re.M)
        if imports:
            names=dict.fromkeys(n for line in imports for n in line.split(', '))
            headers.append(f'from "{module}.lsrk" import '+', '.join(names))
        body=re.sub(pattern,'',body,flags=re.M)
    return '\n'.join(headers+[body])
