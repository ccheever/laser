"""Keep the shared declarations separate. Match the lead's module names."""
import shutil
from pathlib import Path
import re,os


def assemble(folder, paths):
    loop=Path(os.environ.get('REPLAY_LOOP','..'))
    shutil.copy(loop/'types.lsrk',folder)
    shutil.copy(loop/'shared/unit_catalog.lsrk',folder)
    shutil.copy(loop/"shared/tree_digest.lsrk",folder)
    shutil.copy(loop/'schedule/admission.lsrk',folder/'schedule.lsrk')
    imports={}
    body=[]
    for path in paths:
        for line in Path(path).read_text().splitlines():
            match=re.fullmatch('from "([^"]+)" import (.+)',line)
            if match:
                src,items=match.groups()
                imports.setdefault(src,{}).update(dict.fromkeys(items.split(', ')))
            else:
                body.append(line)
    lines=[f'from "{file}" import '+', '.join(names) for file,names in imports.items()]
    (folder/'replay.lsrk').write_text('\n'.join(lines+body)+'\n')
    base=Path('vendor/base')
    for p in base.glob('*.lsrk'):
        shutil.copy(p,folder)
