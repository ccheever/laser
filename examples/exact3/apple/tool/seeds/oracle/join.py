import os
from pathlib import Path
from shutil import copyfile

def join(work):
    lines = []
    for name in Path('order').read_text().splitlines():
        lines.extend(Path(name).read_text().splitlines())
    for path in [Path('vendor/base/text.lsrk'), Path(os.getenv('SEED_TYPES','../types.lsrk'))]:
        copyfile(path, work/path.name)
    lines.sort(key=lambda line: not line.startswith('from "'))
    (work/'seeds.lsrk').write_text('\n'.join(lines)+'\n')

if __name__ == '__main__':
    join(Path(os.environ['CARGO_TARGET_DIR'])/'at_seeds')
