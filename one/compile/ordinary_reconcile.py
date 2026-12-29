"""Reconcile descriptive ordinary-edit rows against new empty-cache references.

Reads local input privately. Reports only status, hashes and counts.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess as sp
import sys
import tempfile

from edits import R, prepare
from ordinary_cases import change
from ordinary_env import clean_environment
from ordinary_validation import new_product
from ordinary_edits import executable, require


def main():
    os.umask(0o077)
    source, metadata, folder = map(Path, sys.argv[1:4])
    folder = folder.resolve()
    folder.mkdir(mode=0o700, parents=True)
    require(stat.S_IMODE(folder.stat().st_mode) == 0o700, 'private output root required')
    source = prepare(source, folder / 'input')
    edit = source.with_name('digits.lsr')
    original = edit.read_text()
    tool = folder / 'r'
    shutil.copytree(R, tool, ignore=shutil.ignore_patterns('__pycache__', '.lake'))
    checker = Path('blocks/.lake/build/bin/blocks')
    (tool / checker).parent.mkdir(parents=True)
    shutil.copy2(R / checker, tool / checker)
    env = clean_environment()
    env.pop('LASER_UNITS', None)
    rows = [json.loads(line)['row'] for line in metadata.read_text().splitlines() if line.strip() and '"row"' in line and json.loads(line).get('run') == 0]
    results = []
    log = open(folder / 'private-diagnostics.log', 'ab')
    def oracle():
        with tempfile.TemporaryDirectory(prefix='empty-', dir=folder) as cache:
            require(not list(Path(cache).iterdir()), 'oracle cache was not empty')
            unique_cache = Path(cache) / 'cache'
            unique_cache.mkdir(mode=0o700)
            require(not list(unique_cache.iterdir()), 'oracle cache was not empty')
            obj = Path(cache) / 'product.o'
            done, blob = new_product(obj, lambda: sp.run([sys.executable, '-B', tool / 'laser.py', 'build', source, '--parts', '--jobs', '2', '-o', obj], env=dict(env, LASER_CACHE=str(unique_cache)), capture_output=True), log.write)
            fallback = b'Clang itself broke' in done.stderr
            return done.returncode, fallback, blob
    code, fallback, baseline = oracle()
    require(code == 0 and not fallback, 'ordinary reset oracle failed')
    print(json.dumps({'original_reset_oracle_sha256': hashlib.sha256(baseline).hexdigest(), 'retrospective': True}), flush=True)
    for row in rows:
        edit.write_text(change(original, row['family'], row['variant'], mixed=True))
        code, fallback, blob = oracle()
        expected = row['sha256']['bytecode']
        got = hashlib.sha256(blob).hexdigest() if blob else None
        result = {'family': row['family'], 'variant': row['variant'], 'returncode': code, 'fallback': fallback, 'matches_ordinary': code == 0 and not fallback and got == expected == row['sha256']['session'], 'expected_sha256': expected, 'clean_sha256': got, 'clean_text_sha256': hashlib.sha256(executable(blob)).hexdigest() if blob else None}
        results.append(result)
        print(json.dumps(result), flush=True)
    edit.write_text(original)
    code, fallback, after = oracle()
    print(json.dumps({'reset_oracle_repeats': code == 0 and not fallback and after == baseline, 'checked_rows': len(results), 'matched_rows': sum(r['matches_ordinary'] for r in results), 'historical_reset_and_fallback_observations_missing': True, 'scope': 'retrospective byte reconciliation only; first-run timing remains descriptive'}), flush=True)
    (folder / 'reconciliation.json').write_text(json.dumps(results))
    log.close()


if __name__ == '__main__':
    try:
        main()
    except Exception:
        print('Reconciliation failed; retain private output and do not qualify the timing.', file=sys.stderr)
        raise SystemExit(1)
