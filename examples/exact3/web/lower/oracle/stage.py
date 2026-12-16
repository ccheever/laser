import os, re, shutil
from pathlib import Path


def stage_k(work, paths):
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    shared=Path('../shared/file_map.lsrk')
    (work/shared.name).unlink(missing_ok=True)
    shutil.copyfile(shared,work/shared.name)  # loader requires a regular sibling in scratch
    latest=max(Path('../../base/snapshot').glob('[0-9]*'))
    for file in Path('vendor/base').rglob('*.lsrk'):
        assert file.read_bytes()==(latest/file.name).read_bytes(),file
        print(file.name,'matches base',latest.name)
        shutil.copy(file,work)
    imports={}
    body=[]
    for p in paths:
        if p.startswith('vendor/web/derives/'): assert Path(p).read_bytes()==Path('../derives/visit.lsrk').read_bytes()
        if p.startswith('vendor/web/active/'):
            upstream=Path('../active')
            if p.endswith('/index.lsrk'): assert Path(p).read_bytes() in (upstream/'auth.lsrk').read_bytes()
            else: assert Path(p).read_bytes()==(upstream/Path(p).name).read_bytes()
        if p.startswith(('vendor/plan/','vendor/engine/')):
            assert Path(p).read_bytes()==Path('../../',p[7:]).read_bytes()
        for line in Path(p).read_text().expandtabs(2).splitlines():
            m=re.fullmatch('from "(.+)" import (.+)',line)
            if m:
                imports.setdefault(m[1],{}).update(dict.fromkeys(m[2].split(', ')))
            else:
                body.append(line)
    src=work/'weblower.lsrk'
    header=[f'from "{p}" import '+', '.join(names) for p,names in imports.items()
            if p in ('types.lsrk','file_map.lsrk') or not any(path.endswith('/'+p) for path in paths)]
    src.write_text('\n'.join(header+body)+'\n')
    return src
