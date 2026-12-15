"""Run group transforms on private source copies, independent of their Cargo edits."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys

group = Path.cwd().name
sys.path.insert(0, str(Path('oracle').resolve()))
stock, work, abi = map(Path, sys.argv[1:])
tree = work / 'tree'
package = Path('engine/core-engine')
src = tree / package / 'src'
shutil.copytree(stock / package / 'src', src)
for f in (Path('Cargo.lock'), package / 'Cargo.toml'):
    shutil.copy(stock / f, tree / f)


def binding(name):
    (work / (name + '.rs')).symlink_to(abi / 'combined.rs')


if group == 'fields':
    from adapter.run import overlay
    binding('fields')
    from adapter import scene
    messages = subprocess.check_output([
        'cargo', 'build', '--offline', '--locked', '-p', 'exact-core-engine',
        '--message-format=json', '--target-dir', Path(os.environ['CARGO_TARGET_DIR']) / 'core-engine' / 'stock'],
        cwd=stock, text=True)
    scene.declarations(map(json.loads, messages.splitlines()), work)
    (work / 'stock').symlink_to(tree, target_is_directory=True)
    overlay(stock, work, work)
elif group == 'native':
    from adapter.install import install
    binding('ce_native')
    (work / 'libce_native.a').symlink_to(abi / 'libcombined.a')
    install(tree, work)
elif group == 'viewport':
    from adapter.install import install
    binding('viewport')
    install(stock, tree, work)
elif group == 'snapshot':
    from adapter.install import install
    parts = 'index code helpers viewport builder harness snapshot'.split()
    for part in parts:
        binding('snapshot_' + part)
    (work / 'integrated').symlink_to(tree, target_is_directory=True)
    install(stock, work, work, parts)
else:
    raise ValueError(group)
