"""Run the unmodified Cargo oracle with a stock checkout beside the K tree."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from groups import joined_report


def check(args):
    crate = Path.cwd()
    rust = Path(os.environ['EXACT3_BASE']).resolve(strict=True)
    if not (rust/'game/store/src/lib.rs').is_file():
        raise ValueError('EXACT3_BASE must point to the pinned Exact3 tree')
    output = {'bench': 'bench.json', 'audit': None, 'providers': 'shared/core/evidence.json'}.get(args[0] if args else '', 'evidence.json')
    with tempfile.TemporaryDirectory(prefix='store-') as directory:
        layout = Path(directory)
        scratch = layout/'scratch'
        scratch.mkdir()
        (layout/'rust').symlink_to(rust, target_is_directory=True)
        stage = layout/'laser/examples/exact3/game/store'
        shutil.copytree(crate, stage, ignore=shutil.ignore_patterns('__pycache__', 'target'))
        snapshots = (stage/'../../base/snapshot').resolve()
        snapshots.parent.mkdir(parents=True, exist_ok=True)
        snapshots.symlink_to((crate/'../../base/snapshot').resolve(strict=True), target_is_directory=True)
        if output:
            (stage/output).unlink(missing_ok=True)
        env = dict(os.environ, STORE_STAGED='1', LANE_ROOT=str(layout),
                   TMPDIR=str(scratch), LASER_CACHE_DIR=str(scratch/'cache'),
                   CARGO_TARGET_DIR=str(scratch/'target'))
        env.setdefault('CARGO_BUILD_JOBS', '2')
        result = subprocess.run(['./check.sh', *args], env=env, cwd=stage)
        if output and (stage/output).exists():
            shutil.copyfile(stage/output, crate/output)
        if output == 'evidence.json' and result.returncode == 0:
            for client in ("shared/core/evidence.json", "base/tools-evidence.json", "oracle/verified-faults.json"):
                shutil.copyfile(stage/client, crate/client)
            for plan in stage.glob('*/checks.json'):
                path = joined_report(plan.parent.name)
                (crate/path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(stage/path, crate/path)
        if result.returncode == 0 and output and not (stage/output).exists():
            raise RuntimeError(f'check produced no {output}')
        return result.returncode


if __name__ == '__main__':
    sys.exit(check(sys.argv[1:]))
