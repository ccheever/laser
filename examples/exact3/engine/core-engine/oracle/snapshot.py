"""Keep a long check on one source revision across coordinator merges."""
from pathlib import Path
import hashlib
import fcntl
import json
import os
import shutil
import subprocess
import sys
import tempfile
import combined


def ignore(directory, names):
    # A caller may place its scratch tree under the checkout.
    output = [Path(os.environ[key]).resolve() for key in ('CARGO_TARGET_DIR', 'LASER_CACHE_DIR')]
    return [name for name in names if name in ('.git', '__pycache__')
            or Path(directory) / name in output]


def fingerprint(root):
    digest = hashlib.sha256()
    for parent, directories, files in os.walk(root):
        omitted = ignore(parent, directories)
        directories[:] = sorted(d for d in directories if d not in omitted)
        for name in sorted(files):
            path = Path(parent) / name
            # The input runner reads its committed receiver report.
            if name != 'evidence.json' or path == root / 'input/evidence.json':
                digest.update(str(path.relative_to(root)).encode() + b'\0')
                digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def main(args):
    checkout = Path.cwd()
    scratch = Path(os.environ['TMPDIR']).resolve()
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        root = Path(work) / 'core-engine'
        shutil.copytree(checkout, root, ignore=ignore)
        snapshot = fingerprint(root)
        file = root / 'evidence.json'
        file.unlink(missing_ok=True)
        env = dict(os.environ, CE_SNAPSHOT_SHA256=snapshot)
        # A partial report always belongs to this invocation.
        (scratch / 'seams-evidence.json').unlink(missing_ok=True)
        references = None
        if not args:
            # Snapshot upstream reference files once, before a long group
            # run. Otherwise later groups could see a different release.
            staged = Path(work) / 'references'
            snapshots = combined.stage_references(staged)
            references = fingerprint(staged)
            env['CE_BASE_SNAPSHOTS'] = str(snapshots)
        run = subprocess.run([sys.executable, '-B', 'oracle/check.py', *args], cwd=root, env=env)
        if file.exists():
            try:
                result = json.loads(file.read_text())
            except (OSError, ValueError) as error:
                print(f'Incomplete check evidence ({error}). See the preceding check output.',
                      file=sys.stderr)
                return run.returncode or 1
            result['snapshot_sha256'] = snapshot
            if references is not None:
                result['references_sha256'] = references
            raw = json.dumps(result, indent=2) + '\n'
            (scratch / 'evidence.json').write_text(raw)
            if snapshot != fingerprint(checkout):
                print(f'Source changed during check. Results retained in {scratch}/evidence.json.',
                      file=sys.stderr)
                return run.returncode or 1
            destination = checkout / 'shared' if args == ['seams'] else checkout
            (destination / 'evidence.json').write_text(raw)
        elif not run.returncode and args != ['bench']:
            raise RuntimeError('No fresh check evidence')
        return run.returncode


if __name__ == '__main__':
    # Same run ID also means the same generated archives and logs.
    with (Path(os.environ['TMPDIR']) / 'run.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        sys.exit(main(sys.argv[1:]))
