from pathlib import Path
import re, shutil

def join(work,legacy=False,through=None):
    shutil.copyfile("../types.lsrk",work/'types.lsrk')
    modules = Path('order').read_text().splitlines()
    providers = ['controls/append','controls/gesture_hooks','controls/control_hooks','seeds/hooks','packages/hooks',
                 'selection/properties','world/escape','world/bytes','world/headers','world/emit']
    if through:modules=modules[:modules.index(through)+1]
    if legacy:
        modules=modules[:modules.index("windows.lsrk")]
        providers.remove("selection/properties")
    inputs = [Path(m) for m in modules if m.startswith('vendor/')]
    inputs += [Path('../'+m+'.lsrk') for m in providers]
    inputs += [Path(m) for m in modules if not m.startswith('vendor/')]
    bodies = []
    types = set()
    for p in inputs:
        body = []
        for line in p.read_text().splitlines():
            m=re.fullmatch('from "([^"]+)" import (.*)',line)
            if m:
                if m[1]=='types.lsrk':
                    types.update(m[2].split(', '))
                else:
                    assert m[1] in [f.name for f in inputs],m[1]
            else:
                body.append(re.sub(r'^(?:  )+',lambda a:'\t'*(len(a[0])//2),line))
        bodies.append('\n'.join(body))
    head = 'from "types.lsrk" import '+', '.join(sorted(types))+'\n' if types else ''
    return head+'\n\n'.join(bodies)+'\n'
