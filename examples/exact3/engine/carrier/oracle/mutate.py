"""Run from each kmutate copy. Never read a join or a vector from a prior build."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import sys

root = Path.cwd()
parts = Path('order').read_text().split() + ['oracle/replay.lsrk', 'oracle/vectors.lsrk']
src = '\n'.join(line for part in parts for line in Path(part).read_text().splitlines()
                if not line.startswith('from '))
with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR') or os.environ['CARGO_TARGET_DIR']) as d:
    path = Path(d)/'replay.lsrk'
    path.write_text(src)
    result = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64', '--json'],
                            cwd=d, env=dict(os.environ, CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if sys.platform=='darwin' else os.environ,
                            stdout=subprocess.PIPE, check=True, text=True)
    report = json.loads(result.stdout)
    assert report['ok'] and len(report['arms']) == 3
    assert report['passed'] == src.count('pub fn test_')
