"""Run one edited module in its own Wasm instance."""
import os, subprocess
from pathlib import Path

subprocess.run([os.environ['LASER'], 'build', 'client.lsrk', '--target=wasm32',
                '--release', '--lean', '-o', 'client.wasm'], check=True)
count = subprocess.check_output(['node', 'wasm.js', 'client.wasm'], text=True)
assert int(count) == Path('client.lsrk').read_text().count('pub fn test_apple_')
