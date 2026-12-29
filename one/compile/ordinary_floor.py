"""Optimistic ordinary-edit floor with current native objects supplied by an oracle.

@ref LLP 0068.033.000#test — look-ahead only; no implementation performance claim.
"""
import hashlib
import json
import os
import shutil
import statistics
import stat
import subprocess as sp
import sys
import time
import tempfile
from pathlib import Path
from edits import R, prepare
from ordinary_cases import change
from ordinary_env import clean_environment
from ordinary_validation import new_product


def require(ok, why):
    if not ok:
        raise ValueError(why)


def main():
    os.umask(0o077)
    input_path, folder = map(Path, sys.argv[1:3])
    partition = sys.argv[3] if len(sys.argv) > 3 else 'ordinary'
    folder.mkdir(mode=0o700, parents=True)
    require(stat.S_IMODE(folder.stat().st_mode) == 0o700, 'private floor output root required')
    entry = prepare(input_path, folder / 'input')
    compiler = folder / 'one/compile'
    compiler.mkdir(parents=True)
    for name in ('data_edit.py', 'session.py', 'floor_worker.py', 'ordinary_env.py'):
        shutil.copy2(Path(__file__).with_name(name), compiler / name)
    shutil.copytree(R, folder / 'r', ignore=shutil.ignore_patterns('__pycache__', '.lake'))
    checker = Path('blocks/.lake/build/bin/blocks')
    (folder / 'r' / checker).parent.mkdir(parents=True)
    shutil.copy2(R / checker, folder / 'r' / checker)
    env = clean_environment()
    env.pop('LASER_UNITS', None)
    if partition != 'ordinary':
        env['LASER_UNITS'] = {'small': '2500,4000,16000,48000', 'single': '2500,0,1,0'}[partition]
    active = folder / 'active'
    active.mkdir(mode=0o700)
    private_log = open(folder / 'worker-private-diagnostics.log', 'ab')
    edit = entry.with_name('digits.lsr')
    original = edit.read_text()
    initial = time.perf_counter()
    with sp.Popen([sys.executable, '-B', compiler / 'floor_worker.py', active, entry], stdin=sp.PIPE, stdout=sp.PIPE, stderr=private_log, text=True, env=env) as worker:
        require(worker.stdout.readline() == 'ready\n', 'floor session did not start')
        print(json.dumps({'oracle_floor': True, 'session_startup_ms': (time.perf_counter() - initial) * 1000}), flush=True)
        def request():
            t = time.perf_counter()
            worker.stdin.write('build\n')
            worker.stdin.flush()
            require(worker.stdout.readline() == 'done 0\n', 'floor request failed')
            return round((time.perf_counter() - t) * 1000, 3)
        first = request()
        rows = []
        for family in ('arithmetic', 'predicate', 'helper'):
            for i in range(8):
                edit.write_text(change(original, family, i))
                oracle_cache = folder / 'oracle-cache'
                with tempfile.TemporaryDirectory(prefix='oracle-output-', dir=folder) as unique:
                    oracle = Path(unique) / 'product.o'
                    done, expected = new_product(oracle, lambda: sp.run([sys.executable, '-B', folder / 'r/laser.py', 'build', entry, '--parts', '--jobs', '2', '-o', oracle], env=dict(env, LASER_CACHE=str(oracle_cache)), capture_output=True), private_log.write)
                    require(b'Clang itself broke' not in done.stderr, 'floor oracle used reduced optimization')
                for obj in oracle_cache.glob('*.o'):
                    shutil.copy2(obj, active / 'cache' / obj.name)
                elapsed = request()
                native = json.loads((active / 'compiled.json').read_text())['native_compiles']
                require(native == 0, 'floor still compiled native code')
                require((active / 'edit.o').read_bytes() == expected, 'floor/oracle objects differ')
                row = {'family': family, 'variant': i, 'ms': elapsed, 'native_compiles': native, 'partition': partition, 'phase_detail': json.loads((active / 'phases.json').read_text()), 'sha256': hashlib.sha256(expected).hexdigest()}
                rows.append(row)
                print(json.dumps(row), flush=True)
        controls = [request() for _ in range(8)]
        worker.stdin.close()
        for family in ('arithmetic', 'predicate', 'helper'):
            times = sorted(r['ms'] for r in rows if r['family'] == family)
            print(json.dumps({'summary': family, 'median_ms': statistics.median(times), 'p90_ms': times[-1], 'maximum_ms': times[-1], 'at_least_100_ms': sum(t >= 100 for t in times)}), flush=True)
        print(json.dumps({'no_change_ms': controls, 'first_ms': first}), flush=True)


if __name__ == '__main__':
    try:
        main()
    except Exception:
        print('Floor diagnostic failed; retain private evidence and do not claim a speed result.', file=sys.stderr)
        raise SystemExit(1)
