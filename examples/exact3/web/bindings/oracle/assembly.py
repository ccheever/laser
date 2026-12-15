"""Joined definitions satisfy sibling function imports. Record imports stay."""
import re
from pathlib import Path

def assemble():
    paths=list(map(Path,Path('order').read_text().splitlines()))
    names={p.name for p in paths}
    def unit(path):
        def imported(m):
            if m[1] not in names: return m[0]
            if path.name not in ('pull.lsrk','json.lsrk'): raise ValueError(path)
            return ''
        return re.sub(r'^from "([^"]+)" import .*$',imported,path.read_text(),flags=re.M)
    body='\n'.join(map(unit,paths))
    fields=r'^from "fields.lsrk" import (.*)$'
    imports=re.findall(fields,body,re.M)
    return 'from "fields.lsrk" import '+', '.join(imports)+'\n'+re.sub(fields,'',body,flags=re.M)
