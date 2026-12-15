"""Run a copied implementation against the committed, packed Rust records."""
import gzip
import os
from pathlib import Path
import subprocess
import tempfile
from join import joined, pose

if 'KMUTATE_ROOT' in os.environ:
    assert pose.samefile(os.environ['KMUTATE_ROOT'])
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
    os.chdir(work)
    Path('replay.lsrk').write_bytes(joined('replay'))
    for name in ['roots', 'data', 'packets']:
        packed = (pose / 'oracle' / (name + '.bin.gz')).read_bytes()
        Path(name + '.bin').write_bytes(gzip.decompress(packed))
    subprocess.run([os.environ['LASER'], 'build', 'replay.lsrk', '--target=wasm32',
                    '--lean', '--release', '-o', 'replay.wasm'], check=True)
    subprocess.run(['node', str(pose / 'oracle/wasm.mjs')], check=True)
