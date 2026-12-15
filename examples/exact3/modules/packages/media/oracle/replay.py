"""Run the committed vectors in a temporary copy made by kmutate."""
import os
from pathlib import Path
import re
import subprocess

source = '\n'.join(Path(f + '.lsrk').read_text() for f in Path('order').read_text().split())
source = re.sub('^from .*', '', source, flags=re.M)
tests = Path('oracle/vectors.txt').read_text()
source += '\n' + tests.replace('pub fn test_', '@export_abi\npub fn test_')
Path('replay.lsrk').write_text(source.expandtabs(2))
subprocess.run([os.environ['LASER'], 'build', 'replay.lsrk', '--lean', '--target=wasm32',
                '--wasm-ld-arg', '-z', '--wasm-ld-arg', 'stack-size=1048576',
                '-o', 'test.wasm'], check=True)
script = Path(__file__).with_name('wasm.js')
count = subprocess.check_output(['node', script], text=True)
assert int(count) == tests.count('pub fn test_') > 0
