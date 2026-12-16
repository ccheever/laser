"""Mirror the lead's source order and keep the vendored files unchanged."""
from pathlib import Path
import re
def join(body):
    if 'from "007/toml/reader.lsrk"' not in body:
        return '\n'.join(sorted(body.splitlines(),key=lambda line:not line.startswith("from ")))+'\n'
    base=Path("vendor/base")
    deps=['fields.lsrk','number.lsrk','text.lsrk','digest.lsrk','007/toml/reader.lsrk']
    code='\n'.join((base/f).read_text() for f in deps)+'\n'+body
    code=re.sub(r'^from "(?!shared/|types[.]lsrk).* import .*\n','',code,flags=re.M)
    if 'from "shared/' in code: code=imports(code)
    return re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),code,flags=re.M)

# Laser requires real sibling files. Stage the lead's exact modules
# beside the generated entry, with no declarations in the group tree.
shared=('recipe_rows','recipe_set','snapshot_rows','input_rows','recipe_read')
def providers():
    import os
    root=Path(os.environ.get('AT_CI_PROVIDER','..'))
    names=dict.fromkeys(shared)
    for name in Path('order').read_text().splitlines():
        names.update(dict.fromkeys(re.findall(r'^from "shared/(.+?)\.lsrk"',Path(name).read_text(),re.M)))
    return [root/'types.lsrk',*(root/'shared'/(name+'.lsrk') for name in names)]

def stage(folder):
    import shutil
    for path in providers():
        shutil.copyfile(path,folder/path.name)

def imports(body):
    headers={}
    lines=[]
    for line in body.splitlines():
        m=re.fullmatch(r'from "(?:shared/)?([^"]+)" import (.*)',line)
        if m:
            names=headers.setdefault(m[1],[])
            for n in m[2].split(', '):
                if n not in names: names.append(n)
        else:
            lines.append(line)
    return ''.join(f'from "{f}" import {", ".join(ns)}\n' for f,ns in headers.items())+'\n'.join(lines)+'\n'
