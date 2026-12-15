"""Resolve only the reachable top-level definitions of vendored private modules."""
from pathlib import Path as P
import re
def private_name(name):
    if name.startswith(('Num','Motion')):
        return 'WebStyles'+name
    if name.startswith(('MOTION_','KS_')):
        return 'WEB_STYLES_'+name
    if name.startswith(('num_','motion_','ks_')):
        return 'web_styles_'+name
    return name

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
    # Upstream motion calls the private number routines. Qualify the
    # whole closure so the web join cannot select another copy by name.
    aliases={k:private_name(k) for k in names}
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
