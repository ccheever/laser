"""Run a small subset of the fixed-vector replay first in a kmutate copy."""
from pathlib import Path
import os
import subprocess
import sys

import commands
import lifecycle
from subset import select


def literal(h):
    return 'b"' + ''.join('\\x%02x' % b for b in bytes.fromhex(h)) + '"'


def check(file):
    lines = [row[:-1] for row in Path('oracle/vectors').read_text().splitlines()]
    src = Path('providers.lsrk').read_text()
    src += ''.join(Path(p).read_text() for p in Path('join').read_text().splitlines())
    if file == 'seeds.lsrk':
        cases = Path('oracle/seeds.lsrk').read_text() + lifecycle.seed_reuse(lines)
    elif file in ('command_value.lsrk', 'display.lsrk'):
        helper, tests = commands.edges(lines, literal)
        cases = helper + ''.join(tests)
        if file == 'display.lsrk':
            cases += Path('oracle/print.lsrk').read_text()
        else:
            guards = Path('oracle/guards.lsrk').read_text()
            cases += guards[guards.index('pub fn test_gc_content_private_member_bounds'):]
    else:
        raise ValueError(file)
    unit = Path('fast.lsrk')
    unit.write_text(select(src, cases) + cases)
    subprocess.run([os.environ['LASER'], 'test', unit, '--native-timeout-ms', '3600000'], check=True)


if __name__ == '__main__':
    check(sys.argv[1])
