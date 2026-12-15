"""Resolve a private join in scratch, copying only reachable vendor declarations."""
from pathlib import Path
import re

def join(files, integrated=False):
    shared = Path('../types.lsrk')
    if not shared.exists():
        shared = Path('types.lsrk')
    owner = '\n'.join(Path(f).read_text() for f in files)
    definitions = {}
    digest = set()
    pattern = r'^(?:pub )?(?:fn|const|record|sum) +(\w+)'
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        s = re.sub(r'^(?:@export_abi|from .*?)\n', '', path.read_text(), flags=re.M)
        s = re.sub('^ +', lambda m: chr(9)*(len(m[0])//2), s, flags=re.M)
        starts = list(re.finditer(pattern,s,re.M))
        for i,m in enumerate(starts):
            name = m[1]
            assert name not in definitions, name
            end = starts[i+1].start() if i+1<len(starts) else len(s)
            if path==Path("vendor/base/digest.lsrk"): digest.add(name)
            definitions[name] = s[m.start():end]
    def references(s):
        return set(re.findall(r'\b\w+\b',s)) & definitions.keys()
    pending = references(owner)
    used = set()
    while pending:
        n = pending.pop()
        used.add(n)
        pending |= references(definitions[n])-used
    if integrated:
        base=[Path('vendor/base')/(name+'.lsrk') for name in ('fields','text','radix','number','pull','json')]
        # The lead's oracle/owners.py supplies the used private vendor
        # declarations. Listing those a second time duplicates dg_boundary.
        deps=['from "types.lsrk" import WebSpan, WebRequest, WebCompletion']
        deps.extend(body.rstrip() for k,body in definitions.items() if k in used and k in digest)
        listing=base+[Path('linked/private.lsrk')]+list(files)
        return {'linked/private.lsrk':'\n'.join(deps)+'\n','order':'\n'.join(map(str,listing))+'\n'}
    return '\n'.join([s for n,s in definitions.items() if n in used]+[shared.read_text(),owner])+'\n'

def integrated(write=False):
    for name,value in join(sorted(Path('.').glob('*.lsrk')),True).items():
        if write:
            Path(name).parent.mkdir(exist_ok=True)
            Path(name).write_text(value)
        assert Path(name).read_text()==value,name

if __name__=="__main__":
    integrated(write=True)
