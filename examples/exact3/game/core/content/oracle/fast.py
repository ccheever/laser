"""Run a small subset of the fixed-vector replay first in a kmutate copy."""
from pathlib import Path
import os
import subprocess
import sys

import commands
import lifecycle
import looks
from subset import select


def literal(h):
    return 'b"' + ''.join('\\x%02x' % b for b in bytes.fromhex(h)) + '"'


def check(file):
    lines = [row[:-1] for row in Path('oracle/vectors').read_text().splitlines()]
    src = Path('providers.lsrk').read_text()
    src += ''.join(Path(p).read_text() for p in Path('join').read_text().splitlines())
    if file == 'native_owner.lsrk':
        src = ''
        cases = ''.join(Path(name).read_text() for name in
                        ('providers', file, 'oracle/owner_replay.lsrk', 'oracle/sealed_test.lsrk'))
    elif file in ('restore.lsrk', 'builder.lsrk', 'catalog.lsrk', 'decoding.lsrk', 'scopes.lsrk'):
        cases = Path('oracle', Path(file).stem + '_test.lsrk').read_text()
        if file == 'restore.lsrk':
            from published import restore
            cases += ''.join(restore(lines))
    elif file in ('resource.lsrk', 'tracking.lsrk', 'style.lsrk', 'look_error.lsrk'):
        cases = Path('oracle', Path(file).stem + '_test.lsrk').read_text()
        if file == 'look_error.lsrk':
            cases += ''.join(looks.errors(lines, literal))
    elif file == 'seeds.lsrk':
        cases = Path('oracle/seeds.lsrk').read_text() + lifecycle.seed_reuse(lines)
    elif file in ('command_value.lsrk', 'display.lsrk'):
        helper, tests = commands.edges(lines, literal)
        cases = helper + ''.join(tests)
        cases += Path('oracle/print.lsrk').read_text()
        if file == 'command_value.lsrk':
            guards = Path('oracle/guards.lsrk').read_text()
            cases += guards[guards.index('pub fn test_gc_content_private_member_bounds'):]
    else:
        raise ValueError(file)
    unit = Path('fast.lsrk')
    unit.write_text(select(src, cases) + cases)
    subprocess.run([os.environ['LASER'], 'test', unit, '--native-timeout-ms', '3600000'], check=True)


if __name__ == '__main__':
    check(sys.argv[1])
