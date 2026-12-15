"""Run the committed K replays. Every kmutate copy gets private outputs."""
import os, tempfile
from pathlib import Path
from check import test, replay
from deps import join

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
    src = join('\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk'))))
    tests = replay(Path('oracle/vectors.jsonl').read_text()) + Path('oracle/capacity.lsrk').read_text()+Path('oracle/invariants.lsrk').read_text()
    result = test(src, tests, Path(folder)/'mutant.lsrk')
    print(result.stdout)
    raise SystemExit(result.returncode)
