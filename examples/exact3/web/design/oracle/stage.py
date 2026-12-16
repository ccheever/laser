from pathlib import Path
import os, shutil
root = Path(__file__).resolve().parents[1]
work = Path(os.environ['TMPDIR']).resolve()

def shared_json():
    # Stage imports from the web lead's shared base. There is no design copy.
    web=Path(os.environ.get('WEB_TYPES',root.parent/'types.lsrk')).parent
    return [web/'vendor/base/006'/(name+'.lsrk') for name in ('json','pull','radix')]

def stage(exclude=()):
    for p in [Path(os.environ.get('WEB_TYPES',root.parent/'types.lsrk')), *(root/'vendor/base').glob('*.lsrk'), *shared_json()]:
        shutil.copyfile(p, work/p.name)
    shutil.copyfile(root/'design_rows.lsrk',work/'design_rows.lsrk')
    exclude=(*exclude,'design_rows.lsrk')
    lines = [line for p in sorted(root.glob('*.lsrk')) if p.name not in exclude for line in p.read_text().splitlines()]
    groups = {}
    for line in lines:
        if line.startswith('from '):
            module, names = line.split(' import ')
            groups.setdefault(module,{}).update(dict.fromkeys(names.split(', ')))
    imports = [module+' import '+', '.join(names) for module,names in groups.items()]
    body = [line for line in lines if not line.startswith('from ')]
    src = '\n'.join(dict.fromkeys(imports))+'\n'+'\n'.join(body)+'\n'
    (work/'design.lsrk').write_text(src)
    return src

if __name__ == '__main__':
    stage()
