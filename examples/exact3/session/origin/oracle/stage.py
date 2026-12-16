import os, shutil
from pathlib import Path

def assemble(work):
    parent=Path(os.environ.get('SES_ORIGIN_GROUPS','..')).resolve()
    shutil.copy(parent/'types.lsrk',work)
    shutil.copy(parent/'transport/directories.lsrk',work/'transport.lsrk')
    (work/'carriers.lsrk').write_text((parent/'carriers/startup.lsrk').read_text().replace('import SesCapability, ','import '))
    lines=[]
    for name in Path('sources.order').read_text().split():
        p=Path(name)
        if name.startswith('vendor/base/'):
            current=max((parent.parent/'base/snapshot').glob('[0-9]*'))
            assert (current/p.name).read_bytes()==p.read_bytes(),name
            shutil.copy(p,work)
        else: lines.extend(p.read_text().splitlines())
    print('base snapshot',current.name)
    return '\n'.join([s for s in lines if s.startswith('from ')]+[s for s in lines if not s.startswith('from ')])+'\n'
