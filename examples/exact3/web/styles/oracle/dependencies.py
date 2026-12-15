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
    body='\n'.join(s for n,s in items.items() if n in names)
    # Modes and edits also join private number implementations. Qualify
    # only declared symbols. The vendored source stays byte-identical.
    aliases={k:('WebStyles'+k if k.startswith('Num') else 'web_styles_'+k)
             for k in names if k.startswith(('Num','num_'))}
    return re.sub(r'\b\w+\b',lambda m:aliases.get(m[0],m[0]),body)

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
