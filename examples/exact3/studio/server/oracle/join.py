"""Select the transitively referenced K declarations without editing vendors."""
from pathlib import Path
import re

def join():
    local='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    defs={}
    for group in ('base','studio/api'):
        for p in sorted(Path('vendor',group).glob('*.lsrk')):
            data=re.sub(r'(?m)^(@export_abi|from .*)\n','',p.read_text())
            for part in re.split(r'(?m)(?=^(?:pub )?(?:fn |record |sum |const ))',data):
                m=re.match(r'(?:pub )?\w+ (\w+)',part)
                if m:
                    assert m[1] not in defs,m[1]
                    defs[m[1]]=part
    need=set()
    todo=[local]
    while todo:
        for word in re.findall(r'\b\w+\b',todo.pop()):
            if word in defs and word not in need:
                need.add(word)
                todo.append(defs[word])
    return '\n'.join(v for k,v in defs.items() if k in need)+'\n'+local

if __name__=='__main__':
    print(join())
