"""Unique paired Ibex edits: checked bytecode parts, PCH, and smaller units.

@ref LLP 0068.032.000#trial — request-to-object costs and byte oracles, no cycling hits.
"""
import argparse
import ctypes
import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import re
import shutil
import statistics
import subprocess as sp
import sys
import time

from edits import prepare, R


def compare(directory, source, rounds=12):
    d = directory.resolve()
    modes = ('base', 'prefix', 'small', 'session-small')
    warm = d / 'warm/r'
    shutil.copytree(R, warm, symlinks=True, ignore=shutil.ignore_patterns('__pycache__', '.lake'))
    check = Path('blocks/.lake/build/bin/blocks')
    if (R / check).exists():
        (warm / check).parent.mkdir(parents=True)
        shutil.copy2(R / check, warm / check)
    drivers = d / 'warm/one/compile'
    drivers.mkdir(parents=True)
    for name in ('phases.py', 'prefix.py', 'session.py'):
        shutil.copy2(Path(__file__).with_name(name), drivers / name)
    env = {m: dict(os.environ, LASER_CACHE=str(d / (m + '-cache'))) for m in (*modes, 'clean', 'calibration')}
    for e in env.values():
        e.pop('PYTHONPYCACHEPREFIX', None)
        e.pop('LASER_UNITS', None)
    for m in ('small', 'clean', 'session-small'):
        env[m]['LASER_UNITS'] = '2500,4000,16000,48000'
    sp.run([sys.executable, '-m', 'compileall', '-q', '--invalidation-mode', 'checked-hash', '-l', warm, drivers], check=True)
    probe = sp.run([sys.executable, '-v', '-B', warm / 'laser.py', '--help'], env=env['base'], capture_output=True, text=True, check=True)
    assert any('code object from' in x and 'program.' in x and '.pyc' in x for x in probe.stderr.splitlines())
    started = time.perf_counter()
    with sp.Popen([sys.executable, '-B', drivers / 'session.py', source, '-o', d / 'session-small.o'], env=env['session-small'], stdin=sp.PIPE, stdout=sp.PIPE, text=True) as session:
        assert session.stdout.readline() == 'ready\n'
        print(json.dumps({'session_startup_ms': (time.perf_counter() - started) * 1000}), flush=True)
        def build(mode, tag):
            report, out = d / (mode + '.json'), d / (mode + '.o')
            cmd = [sys.executable, '-B', drivers / 'phases.py', *(['--prefix'] if mode == 'prefix' else []), '--report', report, 'build', source, '--parts', '-o', out]
            if mode == 'base':
                cmd = [sys.executable, '-B', warm / 'laser.py', 'build', source, '--parts', '-o', out]
            t = time.perf_counter()
            if mode == 'session-small':
                session.stdin.write('build\n')
                session.stdin.flush()
                assert session.stdout.readline() == 'done 0\n'
                p = sp.CompletedProcess(cmd, 0, '', '')
            else:
                p = sp.run(cmd, env=env[mode], capture_output=True, text=True)
            elapsed = (time.perf_counter() - t) * 1000
            if p.returncode:
                raise RuntimeError(p.stdout + p.stderr)
            phases = {} if mode in ('base', 'session-small') else json.loads(report.read_text())
            result = {'round': tag, 'mode': mode, 'ms': round(elapsed, 3), **{k: round(v, 3) for k, v in phases.items()}, 'sha256': hashlib.sha256(out.read_bytes()).hexdigest()}
            print(json.dumps(result), flush=True)
            return result
        first = [build(m, 'first') for m in modes]
        build('calibration', 'first')
        externs = sorted({n for p in source.parent.glob('*.lsrr') for n in re.findall(r'^extern fn (\w+)', p.read_text(), re.M)})
        stubs = d / 'unreached.c'
        stubs.write_text('\n'.join(f'void {n}(void) {{ __builtin_trap(); }}' for n in externs))
        edit = source.with_name('digits.lsrr')
        original = edit.read_text()
        rows = []
        for i, first_three in enumerate(itertools.islice(itertools.cycle(itertools.permutations(modes[:3])), rounds)):
            order = list(first_three)
            order.insert(i % 4, 'session-small')
            edit.write_text(original.replace('"NaN"', f'"{i:03d}"', 1))
            row = {m: build(m, i) for m in order}
            assert row['base']['sha256'] == row['prefix']['sha256'], 'PCH changed bytes'
            calibration = build('calibration', i)
            assert row['base']['sha256'] == calibration['sha256'], 'phase calibration changed bytes'
            shutil.rmtree(d / 'clean-cache', ignore_errors=True)
            clean = build('clean', i)
            assert row['small']['sha256'] == row['session-small']['sha256'] == clean['sha256'], 'small cached/clean bytes differ'
            # Link and exercise the edited real public function outside measured builds.
            lib = d / f'number{i}.dylib'
            sp.run(['clang', '-shared', str(d / 'small.o'), str(stubs), '-o', lib], check=True, capture_output=True)
            dll = ctypes.CDLL(str(lib), mode=os.RTLD_LAZY)
            f = dll.s_num_text
            f.argtypes, f.restype = [ctypes.c_double, ctypes.c_void_p], ctypes.c_uint32
            out = (ctypes.c_ubyte * 64)()
            assert f(float('nan'), out) == 3 and bytes(out[:3]) == f'{i:03d}'.encode()
            rows.append([row[m]['ms'] for m in modes])
        for m in modes:
            build(m, 'no-change')
        startup = []
        for _ in range(5):
            start = time.perf_counter()
            sp.run([sys.executable, '-B', warm / 'laser.py', '--help'], env=env['base'], check=True, capture_output=True)
            startup.append((time.perf_counter() - start) * 1000)
        print(json.dumps({'startup_help_ms': startup}), flush=True)
        minimal = d / 'minimal.c'
        minimal.write_text('unsigned long long answer(unsigned long long x) { return x + 1; }\n')
        start = time.perf_counter()
        sp.run(['clang', '-O3', '-c', str(minimal), '-o', str(d / 'minimal.o')], check=True)
        print(json.dumps({'minimal_compile_ms': (time.perf_counter() - start) * 1000}), flush=True)
        edit.write_text(original.replace('"NaN"', '"XYZ"', 1).replace('"Infinity"', '"Infinita"', 1))
        different = [build(m, 'different') for m in modes]
        assert different[0]['sha256'] == different[1]['sha256']
        shutil.rmtree(d / 'clean-cache', ignore_errors=True)
        assert different[2]['sha256'] == different[3]['sha256'] == build('clean', 'different')['sha256']
        rng = random.Random(123)
        medians = list(map(statistics.median, zip(*rows)))
        summary = {'medians_ms': dict(zip(modes, medians)), 'samples': rows}
        summary['session_rss_kib'] = int(sp.check_output(['ps', '-o', 'rss=', '-p', str(session.pid)], text=True).strip())
        session.stdin.close()
        session.wait(timeout=10)
        for index in (1, 2, 3):
            def gain(sample):
                return 100 * (1 - statistics.median(r[index] for r in sample) / statistics.median(r[0] for r in sample))
            bootstrap = sorted(gain(rng.choices(rows, k=len(rows))) for _ in range(5000))
            summary[modes[index] + '_gain_percent'] = [gain(rows), bootstrap[124], bootstrap[4874]]
        summary['cache_bytes'] = {m: sum(p.stat().st_size for p in (d / (m + '-cache')).rglob('*') if p.is_file()) for m in modes}
        print(json.dumps({'summary': summary}), flush=True)
        return summary



if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('ibex', type=Path)
    p.add_argument('--out', required=True, type=Path)
    p.add_argument('--rounds', type=int, default=12)
    a = p.parse_args()
    a.out.mkdir(parents=True)
    compare(a.out, prepare(a.ibex, a.out / 'input'), a.rounds)
