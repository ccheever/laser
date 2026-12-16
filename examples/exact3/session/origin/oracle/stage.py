import os, shutil
from pathlib import Path

def assemble(work):
    parent=Path(os.environ.get('SES_ORIGIN_GROUPS','..')).resolve()
    shutil.copy(parent/'types.lsrk',work)
    for relative in ['transport/directories.lsrk','carriers/startup.lsrk']:
        sibling=parent/relative
        if sibling.is_file():
            assert sibling.read_bytes()==(Path('vendor/session')/sibling.name).read_bytes(),sibling
    shutil.copy(parent/'shared/root_choice.lsrk',work)
    transport=Path('vendor/session/directories.lsrk').read_text()
    (work/'transport.lsrk').write_text(transport.replace('../shared/root_choice.lsrk','root_choice.lsrk'))
    # startup is one fragment of the carrier group. Stage its closed
    # source-choice function verbatim, without unrelated registry globals.
    carrier=Path('vendor/session/startup.lsrk').read_text()
    start=carrier.index('pub fn ses_carrier_engine(')
    (work/'carriers.lsrk').write_text(carrier[start:carrier.index('\n\n',start)]+'\n')
    shutil.copy("origin_rows.lsrk",work)
    local=set(Path('sources.order').read_text().split())
    snapshots=parent.parent/'base/snapshot'
    current=max((p for p in snapshots.iterdir() if p.name.isdigit() and p.is_dir()),key=lambda p:int(p.name))
    for p in sorted(Path('vendor/base').rglob('*.lsrk')):
        assert p.read_bytes()==(current/p.relative_to('vendor/base')).read_bytes(),p
    lines=[]
    for name in Path('sources.order').read_text().split():
        p=Path(name)
        if name.startswith('vendor/base/'):
            shutil.copy(p,work)
        else: lines.extend(p.read_text().splitlines())
    print('base snapshot',current.name)
    imports={}
    for s in lines:
        if not s.startswith('from '): continue
        prefix,names=s.replace('../shared/','').split(' import ')
        if prefix.split('"')[1] in local: continue
        imports.setdefault(prefix,{}).update(dict.fromkeys(names.split(', ')))
    headers=[prefix+' import '+', '.join(names) for prefix,names in imports.items()]
    return '\n'.join(headers+[s for s in lines if not s.startswith('from ')])+'\n'
