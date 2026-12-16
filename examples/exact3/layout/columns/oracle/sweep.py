"""Reproduce the deterministic mutation sample. Keep raw outcomes in scratch."""
from pathlib import Path
import argparse
import os
import subprocess
import sys

parser = argparse.ArgumentParser()
parser.add_argument('files', nargs='*', type=Path)
parser.add_argument('--jobs', type=int, default=1)
args = parser.parse_args()
out = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'columns-sweep'
out.mkdir(parents=True, exist_ok=True)
os.environ['TMPDIR'] = str(out)
subprocess.run([sys.executable, '-B', 'oracle/probe.py', 'prepare', 'owner'], check=True)
sources = sorted(Path('.').glob('*.lsrk')) + sorted(Path('shared').glob('*.lsrk'))
for path in args.files or sources:
    cmd = 'python3 -B oracle/probe.py'
    if path.parent == Path('shared'):
        consumer = 'frame' if path.stem == 'columns_frame' else 'factory'
        cmd = 'python3 -B oracle/providers.py ' + consumer
    if path.name == 'owner.lsrk':
        cmd += ' owner'
    report = out/path.with_suffix('.tsv').name
    report.unlink(missing_ok=True)
    job = subprocess.run(['kmutate', path, '--root', '.', '--run', cmd,
                          '--max', '40', '--seed', '1', '--jobs', str(args.jobs),
                          '--timeout', '180', '--out', report])
    # kmutate exits 1 on a survivor. Continue collecting all files.
    if job.returncode not in (0, 1) or not report.exists():
        raise SystemExit(f'No complete report for {path}')
print('Review each SURVIVED or timeout in', out)
