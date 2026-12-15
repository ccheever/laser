"""Use the lead order. Select only transitive providers for the small replay."""
from pathlib import Path
import re,sys,os
q=Path(os.environ['Q'])
def join(d,name='join'):
    return ''.join((d/f).read_text().rstrip()+'\n' for f in (d/name).read_text().splitlines() if f)
c=q.parent
providers=join(c,'base/join')+join(c,'base/data.join')+join(c/'events')+join(c/'content')
body=join(q)
if 'full' in sys.argv:
    print(providers+body)
else:
    blocks={}
    for m in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+).*\n(?:[\t ].*\n|\n|//.*\n)*',providers,re.M):
        if m[1] in blocks: raise ValueError(f"duplicate provider {m[1]}")
        blocks[m[1]]=m[0]
    needed=set(re.findall(r'\w+',body)) | {'GcSpan'}
    while True:
        n=len(needed)
        for k,b in blocks.items():
            if k in needed: needed.update(re.findall(r'\w+',b))
        if n==len(needed): break
    print(''.join(v for k,v in blocks.items() if k in needed)+body)
