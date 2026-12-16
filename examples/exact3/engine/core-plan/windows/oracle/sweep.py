"""Run fresh, deterministic samples and require a reason for each survivor."""
import csv
import os
from pathlib import Path
import subprocess as sp
import sys

os.environ['CP_WINDOWS_ROOT'] = str(Path.cwd())
dest = Path(os.environ['CARGO_TARGET_DIR']) / 'cp_windows/sweep'
dest.mkdir(exist_ok=True, parents=True)
os.environ['TMPDIR'] = str(dest)
files = [Path(p).stem for p in Path('join.txt').read_text().splitlines()]
names = sys.argv[1:] or files
if set(names) - set(files):
    sys.exit('Expected names from join.txt without the .lsrk extension')


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def change(row):
    return tuple(row[k] for k in ('file', 'line', 'was', 'became'))


explained = {change(row) for row in read(Path('mutation-survivors.tsv')) if row['reason'].strip()}
failures = []
for name in names:
    path = dest / (name + '.tsv')
    path.unlink(missing_ok=True)
    cmd = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py ' + name
    count = 12 if name == 'generations' else 6
    result = sp.run(['kmutate', name + '.lsrk', '--max', str(count), '--root', '.', '--out', path, '--run', cmd])
    assert result.returncode in (0, 1) and path.exists(), name
    rows = read(path)
    assert rows and all(row['file'] == name + '.lsrk' for row in rows)
    (Path('oracle') / path.name).write_bytes(path.read_bytes())
    for row in rows:
        if row['result'] == 'refused':
            continue
        if row['result'] == 'SURVIVED' and change(row) in explained:
            continue
        failures.append(row)

if failures:
    sys.exit(str(failures))
