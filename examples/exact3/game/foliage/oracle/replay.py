"""Join the current copy, including mutations, and test only committed vectors."""
import os
from pathlib import Path
import re
import subprocess
import tempfile


def unit(spec):
    path, _, names = spec.partition(':')
    text = Path(path).read_text()
    if not names:
        return text
    # Copy complete declarations, without rewriting provider implementations.
    blocks = []
    for name in names.split(','):
        pattern = r'^(?:pub )?(?:fn|record) ' + re.escape(name) + r'(?=[:(])[^\n]*\n(?:\t[^\n]*\n)+'
        if name.isupper():
            pattern = r'^const ' + re.escape(name) + r':[^\n]*\n'
        block, = re.findall(pattern, text, re.M)
        blocks.append(block)
    return '\n'.join(blocks)


def joined():
    return '\n'.join(unit(f) for f in Path('join').read_text().split())


def unique(src):
    names = re.findall(r'^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)', src, re.M)
    if len(names) != len(set(names)):
        raise ValueError('duplicate top-level name in joined K')


if __name__ == '__main__':
    suite = joined() + '\n' + Path('oracle/vectors.lsrk').read_text()
    unique(suite)
    parent = os.environ.get('CARGO_TARGET_DIR')
    if parent: Path(parent).mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent) as scratch:
        Path(scratch, 'suite.lsrk').write_text(suite)
        result = subprocess.run([os.environ['LASER'], 'test', 'suite.lsrk'], cwd=scratch)
        raise SystemExit(result.returncode)
