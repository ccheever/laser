"""Run from each kmutate copy. Never read a join or a vector from a prior build."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import sys

root = Path.cwd()
def indent(line):
    # Snapshot digest uses two spaces per level. Joined K needs one convention.
    body=line.lstrip(" ")
    return "\t"*((len(line)-len(body))//2)+body

parts = Path('order').read_text().split() + ['oracle/replay.lsrk', 'oracle/vectors.lsrk']
src = '\n'.join(indent(line) for part in parts for line in Path(part).read_text().splitlines()
                if not line.startswith('from '))
with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR') or os.environ['CARGO_TARGET_DIR']) as d:
    path = Path(d)/'replay.lsrk'
    path.write_text(src)
    if sys.argv[1:] == ['--wasm']:
        # Discovery runs in the copied tree. check.sh also compares the
        # same predicates on all native arms and on release Wasm.
        subprocess.run([os.environ['LASER'], 'build', path, '--target=wasm32',
                        '--dev', '--lean', '--wasm-ld-arg', '-zstack-size=1048576', '-o', 'replay.wasm'], cwd=d, check=True)
        result = subprocess.check_output(['node', root/'oracle/wasm.js', 'replay.wasm'],
                                         cwd=d, text=True)
        assert int(result.split()[0]) == src.count('fn test_')
        sys.exit()
    assert not sys.argv[1:]
    result = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64', '--json'],
                            cwd=d, env=dict(os.environ, CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if sys.platform=='darwin' else os.environ,
                            stdout=subprocess.PIPE, check=True, text=True)
    report = json.loads(result.stdout)
    assert report['ok'] and len(report['arms']) == 3
    assert report['passed'] == src.count('pub fn test_')
