"""Seed each fault of a table into a copy of the K and require the committed
vectors (oracle/regression.py) to refuse it. Rows: file, text, replacement.
A row whose third field is marked `slow` must fail or exceed --timeout."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path

table = Path(sys.argv[1])
timeout = int(sys.argv[2]) if len(sys.argv) > 2 else 900
here = Path.cwd()
refused = 0
survivors = []
for row in table.read_text().splitlines():
    if not row.strip():
        continue
    name, old, new = row.split('\t')[:3]
    text = (here / name).read_text()
    assert text.count(old) == 1, (name, old)
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
        copy = Path(tmp) / 'k'
        shutil.copytree(here, copy, ignore=shutil.ignore_patterns('evidence.json'))
        (copy / name).write_text(text.replace(old, new, 1))
        try:
            p = subprocess.run([sys.executable, 'oracle/regression.py'], cwd=copy, capture_output=True, text=True, timeout=timeout)
            survived = p.returncode == 0
        except subprocess.TimeoutExpired:
            survived = False
    if survived:
        survivors.append(f'{name}: {old.strip()!r} -> {new.strip()!r}')
        print('MUTATION ACCEPTED', name, old.strip())
        continue
    refused += 1
    print('mutation refused', name, old.strip())
print(refused, 'seeded faults refused by the committed vectors')
if survivors:
    sys.exit('accepted: ' + '; '.join(survivors))
