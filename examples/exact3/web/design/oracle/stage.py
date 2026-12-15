from pathlib import Path
import os, shutil
root = Path(__file__).resolve().parents[1]
work = Path(os.environ['TMPDIR']).resolve()

def stage(exclude=()):
    for p in [Path(os.environ.get('WEB_TYPES',root.parent/'types.lsrk')), *(root/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(p, work/p.name)
    lines = [line for p in sorted(root.glob('*.lsrk')) if p.name not in exclude for line in p.read_text().splitlines()]
    imports = [line for line in lines if line.startswith('from ')]
    body = [line for line in lines if not line.startswith('from ')]
    src = '\n'.join(dict.fromkeys(imports))+'\n'+'\n'.join(body)+'\n'
    (work/'design.lsrk').write_text(src)
    return src

if __name__ == '__main__':
    stage()
