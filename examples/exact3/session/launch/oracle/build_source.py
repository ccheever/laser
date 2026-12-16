from pathlib import Path
import re
import shutil


def assemble(dest,base=None,types=None):
    imports = {}
    chunks = []
    for name in Path('sources.order').read_text().splitlines():
        f = Path(name)
        if name.startswith('vendor/base/'):
            if base is not None:
                snap = sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
                assert f.read_bytes() == (snap/f.name).read_bytes()
                base[f.name] = snap.name
                print(f.name,'matches base',snap.name,flush=True)
            shutil.copyfile(f,dest/f.name)
            continue
        for line in f.read_text().splitlines():
            m = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if not m:
                chunks.append(line)
                continue
            dep = Path(types if types and m[1]=='../types.lsrk' else m[1])
            if dep.name=='types.lsrk':
                shutil.copyfile(dep,dest/dep.name)
            imports.setdefault(dep.name,{}).update(dict.fromkeys(m[2].split(', ')))
        chunks.append('')
    head = [f'from "{name}" import {", ".join(keys)}' for name,keys in imports.items()]
    return '\n'.join(head+chunks)
