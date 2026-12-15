"""Replay the frozen Rust component vectors inside kmutate's copied plan."""
from pathlib import Path
import gzip, os, subprocess, tempfile

root = Path(__file__).resolve().parents[1]
oracle = root / 'oracle'
paths = ('../types', '../entry', '../vendor/base/text', '../reader', '../writer',
         '../debug', '../pool', '../schema/wire','../schema/rows', 'oracle/typed', 'paths',
         'components', 'oracle/layouts', 'oracle/adapter/components')
code = '\n'.join((root / (p + '.lsrk')).read_text() for p in paths) + '\n'
vectors = gzip.decompress((oracle / 'components.txt.gz').read_bytes())
with tempfile.TemporaryDirectory(prefix='component_replay.') as tmp:
    path = Path(tmp) / 'componentstest.lsrk'
    # Reject broken DFS descent on a forward chain before a reverse edge
    # could send a mutant back into a finished vertex indefinitely.
    guard = vectors.split(b'pub fn test_plan_components_57()')[1].split(b'pub fn')[0]
    for tests in (b'pub fn test_plan_components_57()' + guard, vectors):
        path.write_bytes(code.encode() + tests)
        subprocess.run([os.environ['LASER'], 'test', path, '--json'], check=True)
