"""Run one group of unchanged Rust tests against the current production join."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys

os.chdir(Path(__file__).resolve().parents[1])
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'ce-exercise'
work.mkdir(exist_ok=True)
os.environ['TMPDIR'] = str(work)
if 'RUST_TREE' not in os.environ:
    os.environ['RUST_TREE'] = (str(Path(os.environ['LANE_ROOT']) / 'rust')
                              if os.environ.get('LANE_ROOT') else os.environ['EXACT3_BASE'])

import check as c
from adapter.run import overlay


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ('--lib', '--test'):
        raise SystemExit('usage: python3 -B oracle/exercise.py (--lib | --test NAME) [cargo test arguments]')
    # A group's own ledger may be ahead of the last aggregate merge.
    c.source_check(aggregate=False)
    groups = c.combined.manifest()
    order = []
    source = c.combined.assemble(groups, order)
    digest = hashlib.sha256(source.encode()).hexdigest()
    print('Joined K source', digest, flush=True)
    c.build('combined', source)
    tree = overlay(c)
    print('Adapters', c.report['adapter_groups'], flush=True)
    args = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine', *sys.argv[1:]]
    env = dict(os.environ, CARGO_TARGET_DIR=str(work / 'cargo'), LEAN_NUM_THREADS='2',
               RUST_TEST_THREADS='2')
    print(' '.join(args), flush=True)
    return subprocess.run(args, cwd=tree, env=env).returncode


if __name__ == '__main__':
    sys.exit(main())
