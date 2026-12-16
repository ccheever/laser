"""Replay the K in each kmutate copy. Only shared imports come from the checkout."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(os.environ['DERIVES_ROOT'])
scratch = Path(os.environ['TMPDIR'])


def sweep(limit):
    rows = []
    survivors=set()
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        log = Path(folder)
        for path in sorted(root.glob('*.lsrk')):
            for seed, count in [(1, 3), (11, limit)]:
                target = log/f'{path.stem}-{seed}.tsv'
                result = subprocess.run([
                    'kmutate', path.name, '--root', '.', '--run', 'python3 -B oracle/mutate.py',
                    '--out', target, '--max', str(count), '--seed', str(seed), '--timeout', '900'
                ], cwd=root, env=dict(os.environ, DERIVES_BASE=str(log/'base.sha256')))
                if not target.exists() or result.returncode not in (0, 1):
                    raise SystemExit(result.returncode or 1)
                lines = target.read_text().splitlines()
                assert len(lines) == count+1
                changes=list(log.glob('survivor-*'))
                assert len(changes)==sum('\tSURVIVED\t' in line for line in lines)
                survivors.update(path.read_text() for path in changes)
                for change in changes:
                    change.unlink()
                if not rows:
                    rows.append('seed\t'+lines[0])
                rows.extend(f'{seed}\t'+line for line in lines[1:])
    Path('mutation-results.tsv').write_text('\n'.join(rows)+'\n')
    if survivors:
        import csv
        with Path('mutation-survivors.tsv').open() as f:
            explained={row['sha256'] for row in csv.DictReader(f,delimiter='\t')}
        assert survivors<=explained,sorted(survivors-explained)


def trial():
    # Each sweep runs the complete unchanged baseline once. A different
    # byte in any implementation file always triggers a fresh trial.
    marker = Path(os.environ['DERIVES_BASE']) if 'DERIVES_BASE' in os.environ else None
    files = sorted(Path('.').glob('*.lsrk'))
    digest = hashlib.sha256(b'\0'.join(path.read_bytes() for path in files)).hexdigest()
    unchanged = all(path.read_bytes() == (root/path.name).read_bytes() for path in files)
    if unchanged and marker and marker.exists() and marker.read_text() == digest:
        return
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        os.environ['TMPDIR'] = folder
        sys.argv = ['check.py', 'trial']
        import check
        check.build(root, wasm_only=True)
        check.run('node', 'oracle/wasm.mjs', check.w/'webderives.wasm', timeout=30)
        import refusal
        refusal.exercise(check.w,check.run)
        check.build(root, native_only=True)
        check.replay(negative=False)
        check.harvest()
    if marker:
        if unchanged:
            marker.write_text(digest)
        else:
            changed, = [path for path in files if path.read_bytes() != (root/path.name).read_bytes()]
            with tempfile.NamedTemporaryFile(dir=marker.parent,prefix='survivor-',delete=False,mode='w') as report:
                report.write(hashlib.sha256(changed.read_bytes()).hexdigest())


if __name__ == '__main__':
    if len(sys.argv) == 2:
        sweep(int(sys.argv[1]))
    else:
        trial()
