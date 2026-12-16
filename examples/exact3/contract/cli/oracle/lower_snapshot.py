"""Reproduce the owner's CLI module selection and compare all staged bytes."""
from pathlib import Path
import os
import shutil
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent/'lower/oracle'))
import cli
from join import src

select = cli.reachable


def once(text, roots):
    # At 03cc742837 design_rows/oracle/deps.py supplies this same
    # declaration from tags/validation.lsrk a second time.
    line = 'const CL_TAGS_BAD: u64=0xffffffffffffffff\n'
    if text.count(line) == 2:
        text = text.replace(line, '', 1)
    return select(text, roots)


def verify(work):
    cli.reachable = once
    for path in [src/'types.lsrk', src/'vendor/base/table.lsrk',
                 *sorted((src/'shared').glob('cli_*.lsrk'))]:
        if not path.stem.endswith('_test'):
            shutil.copyfile(path, work/path.name)
    cli.stage_cli(src, work)
    lower = root/'vendor/contract/lower'
    for path in sorted(work.glob('*.lsrk')):
        pool = [lower, lower/'consumer', lower/'shared', root/'vendor/base']
        source, = [p/path.name for p in pool if (p/path.name).exists()]
        if source.read_bytes() != path.read_bytes():
            raise SystemExit(f'changed provider {source}')
        print(source.relative_to(root))
    if sys.argv[1:] == ['--check']:
        cli.check_cli(src, work)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        verify(Path(tmp))
