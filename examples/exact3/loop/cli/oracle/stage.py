from pathlib import Path

def stage(folder):
    paths = [Path(p) for p in Path('order').read_text().splitlines()]
    # Follow the lead's combined build. A separately imported base_float
    # loses its no_alloc proof in the TOML reader.
    names=['fields','number','text','toml/reader']
    base = [Path('vendor/base',name+'.lsrk') for name in names]
    (folder/'base.lsrk').write_text('\n'.join(line for p in base
        for line in p.read_text().splitlines() if not line.startswith('from '))+'\n')
    (folder/'types.lsrk').write_bytes(Path('vendor/types.lsrk').read_bytes())
    (folder/'unit_catalog.lsrk').write_bytes(Path('vendor/unit_catalog.lsrk').read_bytes())
    imports,code,shared,catalog=[],[],[],[]
    for p in paths:
        for line in p.read_text().splitlines():
            if line.startswith('from "types.lsrk"'):
                shared.extend(line.split(' import ')[1].split(', '))
            elif line.startswith('from "unit_catalog.lsrk"'):
                catalog.append(line)
            elif line.startswith('from '):
                imports.extend(line.split(' import ')[1].split(', '))
            else: code.append(line)
    source = 'from "base.lsrk" import '+', '.join(imports)+'\n'+'\n'.join(code)+'\n'
    if catalog: source='\n'.join(catalog)+'\n'+source
    if shared: source='from "types.lsrk" import '+', '.join(dict.fromkeys(shared))+'\n'+source
    (folder/'cli.lsrk').write_text(source)
    return source
