"""Replay retained-row mutations with the same Rust vectors and boundary probes."""
import os
import sys
from pathlib import Path

sys.path.insert(0, 'oracle')
import check

work = Path(os.environ['KMUTATE_ROOT'])
src = check.production(check.prepare(work, {}, False))
unit = check.source(['shared/linked/relative'])
rows = Path('oracle/relative_vectors.txt').read_text().splitlines()
tests = check.generator_vectors('relative', [bytes.fromhex(r.split()[1]) for r in rows])
tests += Path('shared/oracle/relative_tests.lsrk').read_text().split('\n', 1)[1]
path = work / 'relative_replay.lsrk'
path.write_text(check.focus(src, unit, tests) + tests)
os.execv(check.laser, [check.laser, 'test', str(path), '--json'])
