"""Use one ordered prelude in builds, focused seeds and sampled copies."""
from pathlib import Path
import os
import sys

def join(root, manifest):
    return ''.join((root / name).read_text() for name in (root / manifest).read_text().splitlines())

def prelude(group):
    core = group.parent
    if not (core / 'base/join').exists():
        # kmutate copies only this group. The prelude stays read-only.
        core = Path(os.environ['PAGES_CORE'])
    return join(core, 'base/join')

def source(group, store=False):
    return prelude(group) + ((group / 'oracle/store.lsrk').read_text() if store else join(group, 'join'))

if __name__ == '__main__':
    sys.stdout.write(source(Path(__file__).resolve().parents[1], '--store' in sys.argv))
