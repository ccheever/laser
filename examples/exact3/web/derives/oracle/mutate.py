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
                if not rows:
                    rows.append('seed\t'+lines[0])
                rows.extend(f'{seed}\t'+line for line in lines[1:])
    Path('mutation-results.tsv').write_text('\n'.join(rows)+'\n')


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
    if unchanged and marker:
        marker.write_text(digest)


if __name__ == '__main__':
    if len(sys.argv) == 2:
        sweep(int(sys.argv[1]))
    else:
        trial()
