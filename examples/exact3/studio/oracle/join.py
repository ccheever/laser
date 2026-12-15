"""Join only referenced definitions from the frozen dependency files.
Studio API's JSON codec needs its own base snapshot. Studio uses typed
values, never its JSON codec. Preserve vendor files byte for byte."""
import re
from pathlib import Path

def join():
    local='\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines())
    defs={}
    for f in Path('vendor/order').read_text().splitlines():
        data=re.sub(r'(?m)^from .*\n','',Path(f).read_text())
        for part in re.split(r'(?m)(?=^(?:pub )?(?:fn |record |sum |const ))',data):
            match=re.match(r'(?:pub )?\w+ (\w+)',part)
            if match:
                assert match[1] not in defs,match[1]
                defs[match[1]]=part.replace('@export_abi','')
    need=set()
    todo=[local,'base_find']
    while todo:
        for word in re.findall(r'\b\w+\b',todo.pop()):
            if word in defs and word not in need:
                need.add(word)
                todo.append(defs[word])
    return '\n'.join(v for k,v in defs.items() if k in need)+'\n'+local
