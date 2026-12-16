"""Run the committed K replays. Every kmutate copy gets private outputs."""
import json, os, tempfile
from pathlib import Path
from check import test, replay, extra_tests, port_tests, complete
from deps import join

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
    src = join('\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk'))))
    tests = replay(Path('oracle/vectors.jsonl').read_text()) + extra_tests() + port_tests()
    result = test(src, tests, Path(folder)/'mutant.lsrk')
    if result.stdout.strip():
        entries=json.loads(result.stdout)['entries']
        if any(entry['status']=='invalidated' for entry in entries):
            (Path(os.environ['CARGO_TARGET_DIR'])/'session-web/invalidated').touch()
    if result.returncode==0:
        complete(result,Path(folder)/'mutant.lsrk')
    print(result.stdout)
    raise SystemExit(result.returncode)
