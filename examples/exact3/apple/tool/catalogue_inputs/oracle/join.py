"""Mirror the lead's source order and keep the vendored files unchanged."""
from pathlib import Path
import re
def join(body):
    if 'from "007/toml/reader.lsrk"' not in body:
        return '\n'.join(sorted(body.splitlines(),key=lambda line:not line.startswith("from ")))+'\n'
    base=Path("vendor/base")
    deps=['fields.lsrk','number.lsrk','text.lsrk','digest.lsrk','007/toml/reader.lsrk']
    extra=''
    lock='shared/lock_projection.lsrk' in body
    if lock:
        # Inline the published projection with its certified map and
        # the existing reader. Resolve the writer in the sibling unit.
        by_name={p.name:p for p in providers()}
        body='\n'.join(by_name[f].read_text() for f in
            ('position.lsrk','diagnostic.lsrk','map.lsrk','lock_projection.lsrk'))+'\n'+body
        body=body.replace('from "shared/lock_projection.lsrk" import','from "lock_projection.lsrk" import')
    if lock or 'shared/archive_command.lsrk' in body:
        deps=deps[1:]
        extra='from "fields.lsrk" import base_Decimal, base_Width\n'
    def source(f):
        text=(base/f).read_text()
        if extra and f=='text.lsrk':
            text=text.replace('@export_abi\n','').replace('pub fn ','fn ')
        return text
    code='\n'.join(source(f) for f in deps)+'\n'+body
    code=re.sub(r'^from "(?!shared/|catalogue/|types[.]lsrk).* import .*\n','',code,flags=re.M)
    if extra:
        # Native replay links every helper, including private ones.
        # Isolate only the reader's inline numeric and text functions.
        for f in ('number.lsrk','text.lsrk'):
            names=re.findall(r'^(?:pub )?fn (\w+)\(',source(f),re.M)
            code=re.sub(r'\b(?:'+'|'.join(names)+r')\b',lambda m:'ci_read_'+m[0],code)
    if lock: extra+='from "render.lsrk" import base_toml_render\n'
    if extra or 'from "shared/' in code: code=imports(extra+code)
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
    paths=[root/'types.lsrk',*(root/'shared'/(name+'.lsrk') for name in names)]
    if 'archive_command' in names:
        paths.extend([root/'catalogue/arguments.lsrk',root/'world/vendor/toml/render.lsrk',
                      root/'world/vendor/toml/diagnostic.lsrk'])
    if 'lock_projection' in names:
        paths.extend([root/'vendor/toml/map.lsrk',root/'world/vendor/toml/position.lsrk'])
    return paths

def stage(folder):
    import shutil
    for path in providers():
        if path.name=='render.lsrk':
            # Keep the world writer and its no_alloc callees in one
            # compilation unit. Only base_toml_render is imported.
            diag=path.with_name('diagnostic.lsrk').read_text()
            writer=diag[diag.index('@export_abi'):diag.index('fn bd_repeat')]
            body=Path('vendor/base/number.lsrk').read_text()+'\n'+writer+re.sub(r'^from .*\n','',path.read_text(),flags=re.M)
            (folder/path.name).write_text(body.replace('pub fn base_','fn base_').replace('fn base_toml_render(', 'pub fn base_toml_render(').replace('@export_abi\n',''))
        else:
            shutil.copyfile(path,folder/path.name)

def imports(body):
    headers={}
    lines=[]
    for line in body.splitlines():
        m=re.fullmatch(r'from "(?:(?:shared|catalogue)/)?([^"]+)" import (.*)',line)
        if m:
            names=headers.setdefault(m[1],[])
            for n in m[2].split(', '):
                if n not in names: names.append(n)
        else:
            lines.append(line)
    return ''.join(f'from "{f}" import {", ".join(ns)}\n' for f,ns in headers.items())+'\n'.join(lines)+'\n'
