"""Keep the production functions reachable from a replay, in production order."""
import re
import sys
from pathlib import Path

root=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'oracle'))
import groups

def source(entry,exports=()):
    text=groups.combine(groups.sources())+'\n'+entry
    blocks=re.split(r'(?m)(?=^(?:@export_abi\n)?(?:pub )?(?:fn|owner|const|record|sum) \w+)',text)
    defs={}
    for block in blocks:
        found=re.match(r'(?:pub )?(?:fn|owner|const|record|sum) (\w+)',block)
        if found:
            defs[found[1]]=block.replace('@export_abi\n','')
    names=set(re.findall(r'\b\w+\b',entry)).intersection(defs)
    names.update(exports)
    queue=list(names)
    while queue:
        name=queue.pop()
        used=set(re.findall(r'\b\w+\b',defs[name])).intersection(defs)-names
        queue.extend(used)
        names.update(used)
    exported=set(re.findall(r'@export_abi\npub fn (\w+)',entry))
    exported.update(exports)
    return '\n'.join(('@export_abi\n' if k in exported else '')+v for k,v in defs.items() if k in names)

if __name__=='__main__':
    print(source(Path(__file__).with_name('probe.lsrk').read_text()))
