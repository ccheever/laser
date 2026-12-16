"""Resolve imports from the lead's declaration modules without local copies."""
import re
import sys
from pathlib import Path

here = Path(__file__).resolve().parents[1]
root = here.parent
sys.path.insert(0,str(root/'oracle'))

def imports(files):
    shared = root/'shared'
    paths = {p.name:p for p in (shared/'contracts').glob('*.lsrk')}
    paths.update({p.name:p for p in shared.glob('*.lsrk')})
    paths.update({p.name:p for p in here.glob('*.lsrk')})
    paths['types.lsrk'] = root/'types.lsrk'
    result = []
    def add(path):
        if path in result: return
        for name in re.findall(r'^from "([^"]+)" import ',path.read_text(),re.M):
            add(paths[name])
        result.append(path)
    for p in files: add(p)
    return result

def install():
    import group,join
    original=join.sources
    files=list(original(here))
    providers=[p for p in imports(files) if root/'shared' in p.parents]
    common=set(original(root/'shared'))
    def all_sources(directory):
        if directory==root/'shared':
            yield from original(directory)
            yield from (p for p in providers if p not in common)
        else:
            yield from original(directory)
    join.sources=all_sources
    def standalone(directory):
        assert directory==here
        units=[root/'types.lsrk', *providers, *files]
        text='\n'.join([units[0].read_text(), group.pose_math(),group.receipts(True),
                         *(join.linked_source(p) for p in units[1:])])
        return re.sub('^from .*','',text,flags=re.M)
    group.source=standalone

if __name__=='__main__':
    install()
    import group
    group.main(sys.argv[1])
