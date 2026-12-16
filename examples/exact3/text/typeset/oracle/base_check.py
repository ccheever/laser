"""Check the bytes of every vendored module, including detached builds."""
import hashlib
import json
from pathlib import Path

root = Path('vendor/base')
snapshots = sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
files = sorted(root.rglob('*.lsrk'))
assert files
if snapshots:
    newest = snapshots[-1]
    for file in files:
        assert file.read_bytes() == (newest/file.relative_to(root)).read_bytes(), file
    print('vendored base matches snapshot', newest.name)
else:
    inputs = json.loads(Path('oracle/sweep.json').read_text())['inputs']
    for file in files:
        assert hashlib.sha256(file.read_bytes()).hexdigest() == inputs[str(file)], file
    print('detached base matches recorded snapshot', (root/'SNAPSHOT').read_text().strip())
