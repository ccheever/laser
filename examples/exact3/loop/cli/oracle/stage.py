from pathlib import Path
import shutil

def stage(folder):
    paths = [Path(p) for p in Path('order').read_text().splitlines()]
    for src in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(src,folder)
    imports,code=[],[]
    for p in paths:
        for line in p.read_text().splitlines():
            (imports if line.startswith('from ') else code).append(line)
    source = '\n'.join(imports+code)+'\n'
    (folder/'cli.lsrk').write_text(source)
    return source
