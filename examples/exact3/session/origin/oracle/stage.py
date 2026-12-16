import os, shutil
from pathlib import Path

def assemble(work):
    parent=Path(os.environ.get('SES_ORIGIN_GROUPS','..')).resolve()
    shutil.copy(parent/'types.lsrk',work)
    for relative in ['transport/directories.lsrk','carriers/startup.lsrk']:
        sibling=parent/relative
        if sibling.is_file():
            assert sibling.read_bytes()==(Path('vendor/session')/sibling.name).read_bytes(),sibling
    shutil.copy('vendor/session/directories.lsrk',work/'transport.lsrk')
    (work/'carriers.lsrk').write_text(Path('vendor/session/startup.lsrk').read_text().replace('import SesCapability, ','import '))
    shutil.copy("origin_rows.lsrk",work)
    local=set(Path('sources.order').read_text().split())
    lines=[]
    for name in Path('sources.order').read_text().split():
        p=Path(name)
        if name.startswith('vendor/base/'):
            current=max((parent.parent/'base/snapshot').glob('[0-9]*'))
            assert (current/p.name).read_bytes()==p.read_bytes(),name
            shutil.copy(p,work)
        else: lines.extend(p.read_text().splitlines())
    print('base snapshot',current.name)
    imports={}
    for s in lines:
        if not s.startswith('from '): continue
        prefix,names=s.split(' import ')
        if prefix.split('"')[1] in local: continue
        imports.setdefault(prefix,{}).update(dict.fromkeys(names.split(', ')))
    headers=[prefix+' import '+', '.join(names) for prefix,names in imports.items()]
    return '\n'.join(headers+[s for s in lines if not s.startswith('from ')])+'\n'
