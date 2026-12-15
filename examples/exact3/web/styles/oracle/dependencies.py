"""Resolve only the reachable top-level definitions of vendored private modules."""
from pathlib import Path as P
import re
def closure(roots,check=True):
    items={}
    for f in sorted(P('vendor').rglob('*.lsrk')):
        if 'base' in f.parts: continue
        if check: assert f.read_bytes()==(P('../..')/str(f.relative_to('vendor')).replace('num/num_text','num/text')).read_bytes(),f
        for match in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',f.read_text()):
            items[match[1]]=match[0]
    names=set(roots.split())
    while True:
        more=set(re.findall(r'\b\w+\b','\n'.join(items[n] for n in names))) & items.keys()
        if not more-names:break
        names |= more
    return '\n'.join(s for n,s in items.items() if n in names)

def support(write=False):
    for name, roots in [
        ('printer','motion_animations_parse num_unsigned num_float ks_region_from_name')
    ]:
        path=P('support')/(name+'.lsrk')
        body=closure(roots)+'\n'
        if write:
            path.parent.mkdir(exist_ok=True)
            path.write_text(body)
        assert path.read_text()==body
