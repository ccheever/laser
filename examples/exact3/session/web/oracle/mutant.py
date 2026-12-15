"""Run committed K replays only. Each kmutate copy gets private outputs."""
from pathlib import Path
import os, tempfile
from check import test, replay

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
    src = Path('build.lsrk').read_text()
    tests = replay(Path('oracle/vectors.jsonl').read_text()) + Path('oracle/capacity.lsrk').read_text()
    result = test(src, tests, Path(folder)/'mutant.lsrk')
    print(result.stdout)
    raise SystemExit(result.returncode)
