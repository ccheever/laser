"""Resolve a private join in scratch, copying only reachable vendor declarations."""
from pathlib import Path
import re

def join(files):
    shared = Path('../types.lsrk')
    if not shared.exists():
        shared = Path('types.lsrk')
    owner = '\n'.join(Path(f).read_text() for f in files)
    definitions = {}
    pattern = r'^(?:pub )?(?:fn|const|record|sum) +(\w+)'
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        s = re.sub(r'^(?:@export_abi|from .*?)\n', '', path.read_text(), flags=re.M)
        s = re.sub('^ +', lambda m: chr(9)*(len(m[0])//2), s, flags=re.M)
        starts = list(re.finditer(pattern,s,re.M))
        for i,m in enumerate(starts):
            name = m[1]
            assert name not in definitions, name
            end = starts[i+1].start() if i+1<len(starts) else len(s)
            definitions[name] = s[m.start():end]
    def references(s):
        return set(re.findall(r'\b\w+\b',s)) & definitions.keys()
    pending = references(owner)
    used = set()
    while pending:
        n = pending.pop()
        used.add(n)
        pending |= references(definitions[n])-used
    return '\n'.join([s for n,s in definitions.items() if n in used]+[shared.read_text(),owner])+'\n'
