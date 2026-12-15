import os, re, shutil
from pathlib import Path


def stage_k(work, paths):
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    latest=max(Path('../../base/snapshot').glob('[0-9]*'))
    for file in Path('vendor/base').rglob('*.lsrk'):
        assert file.read_bytes()==(latest/file.name).read_bytes(),file
        print(file.name,'matches base',latest.name)
        shutil.copy(file,work)
    # The lead concatenates production sources literally. Retain a tabbed
    # join copy and verify the complete upstream source after expansion.
    assert Path('joined/digest.lsrk').read_bytes().expandtabs(2)==Path('vendor/base/006/digest.lsrk').read_bytes()
    imports={}
    body=[]
    for p in paths:
        if p.startswith('vendor/plan/'):
            assert Path(p).read_bytes()==Path('../../',p[7:]).read_bytes()
        for line in Path(p).read_text().expandtabs(2).splitlines():
            m=re.fullmatch('from "(.+)" import (.+)',line)
            if m:
                imports.setdefault(m[1],{}).update(dict.fromkeys(m[2].split(', ')))
            else:
                body.append(line)
    src=work/'weblower.lsrk'
    header=[f'from "{p}" import '+', '.join(names) for p,names in imports.items()
            if p=='types.lsrk' or not any(path.endswith('/'+p) for path in paths)]
    src.write_text('\n'.join(header+body)+'\n')
    return src
