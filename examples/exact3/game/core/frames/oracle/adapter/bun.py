"""Find a compatible Bun before launching the unmodified registration test."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

package = Path(os.environ['RUST_TREE']) / 'package.json'
manager = json.loads(package.read_text())['packageManager']
assert manager.startswith('bun@')
pin = manager.split('@')[1]
candidates = []
if os.environ.get('BUN'):
    candidates.append(os.environ['BUN'])
if os.environ.get('HOME'):
    candidates.append(str(Path.home() / f'.bun-{pin}/bin/bun'))
candidates.append('bun')
for candidate in candidates:
    exe = shutil.which(candidate)
    if not exe:
        continue
    version = subprocess.check_output([exe, '--version'], text=True).strip()
    if tuple(map(int, version.split('.'))) >= tuple(map(int, pin.split('.'))):
        (Path(sys.argv[1]) / 'bun').symlink_to(Path(exe).absolute())
        print('Bun', version, 'for registration test', flush=True)
        break
else:
    sys.exit(f'The core registration test requires Bun {pin} or newer. Set BUN to a compatible executable.')
