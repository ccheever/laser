"""Private-input ordinary edit benchmark; source and diagnostics never enter reports.

@ref LLP 0068.033.001#predeclared-local-cases — fresh byte oracles and isolated native outcomes.
"""
import contextlib
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import platform
import random
import re
import shutil
import stat
import subprocess as sp
import sys
import tempfile
import time
import statistics
import traceback

from edits import R, prepare
from ordinary_cases import change
from ordinary_env import clean_environment
from ordinary_validation import new_product, unchanged

PROFILES = {'bytecode': None, 'session': None, 'small': '2500,4000,16000,48000', 'single': '2500,0,1,0'}
VALUES = [float('nan'), float('inf'), -float('inf'), 0., -0., 1., -1., 7., -7., 999999999999999., .125, -.125, 1e-10, -1e-10, 1e20, -1e20, 1e300, -1e300]


def require(ok, why):
    if not ok:
        raise ValueError(why)


def private_root(folder):
    os.umask(0o077)
    folder.mkdir(mode=0o700, parents=True)
    require(stat.S_IMODE(folder.stat().st_mode) == 0o700, 'private output root required')


def diagnostics(folder, data):
    with open(folder / 'private-diagnostics.log', 'ab') as log:
        log.write(data)


def compiler_snapshot(root):
    """Identify the copied files, including the built checker, before priming Python."""
    parts = [(p.relative_to(root).as_posix(), hashlib.sha256(p.read_bytes()).hexdigest())
             for p in sorted(root.rglob('*')) if p.is_file()]
    return hashlib.sha256(json.dumps(parts, separators=(',', ':')).encode()).hexdigest()


def executable(blob):
    import struct
    require(len(blob) >= 32 and struct.unpack_from('<I', blob)[0] == 0xfeedfacf, 'expected thin Mach-O')
    count, = struct.unpack_from('<I', blob, 16)
    at, out = 32, bytearray()
    for _ in range(count):
        kind, size = struct.unpack_from('<II', blob, at)
        require(size >= 8 and at + size <= len(blob), 'invalid Mach-O commands')
        if kind == 25:
            n, = struct.unpack_from('<I', blob, at + 64)
            require(size == 72 + 80 * n, 'invalid Mach-O sections')
            for i in range(n):
                _, _, _, length, offset, _, _, _, flags = struct.unpack_from('<16s16sQQ5I', blob, at + 72 + 80 * i)
                if flags & 0x80000000:
                    require(offset + length <= len(blob), 'bad executable section')
                    out.extend(blob[offset:offset + length])
        at += size
    require(out, 'no executable bytes')
    return bytes(out)


def native(directory, obj, stubs, tag, timeout=15):
    lib = directory / (tag + '.dylib')
    env = clean_environment()
    temporary = directory / 'native-private-tmp'
    temporary.mkdir(mode=0o700, exist_ok=True)
    env['TMPDIR'] = str(temporary)
    done = sp.run(['clang', '-dynamiclib', obj, stubs, '-o', lib], env=env, capture_output=True)
    diagnostics(directory, done.stdout + done.stderr)
    require(done.returncode == 0, 'native link failed')
    try:
        done = sp.run([sys.executable, '-B', Path(__file__).with_name('ordinary_probe.py'), lib],
                      env=env, capture_output=True, timeout=timeout)
    except sp.TimeoutExpired as exc:
        diagnostics(directory, b'native probe timed out\n' + (exc.stdout or b'') + (exc.stderr or b''))
        raise ValueError('native probe timed out') from None
    diagnostics(directory, done.stderr)
    require(done.stdout.startswith(b'native-ready\n'), 'native probe did not initialize')
    require(done.returncode <= 0, 'native probe infrastructure failed')
    if done.returncode == 0:
        require(len(done.stdout.splitlines()) == 1 + len(VALUES), 'incomplete native probe')
    return done.returncode, done.stdout


def percentile(times, p):
    return sorted(times)[math.ceil(len(times) * p) - 1]


def qualification(rows, mode, fallback):
    paired = all(r['applicable']['bytecode'] and r['applicable'][mode] for r in rows)
    native_ok = all(r.get('native_returncode') == 0 for r in rows)
    return len(rows) == 24 and paired and native_ok and not fallback


def uncertainty(rows, mode, seed):
    rng = random.Random(seed)
    def gain(sample):
        return 100 * (1 - statistics.median(r['ms'][mode] for r in sample) / statistics.median(r['ms']['bytecode'] for r in sample))
    # Resample paired contiguous blocks, acknowledging temporal/cache correlation.
    blocks = [rows[i:i + 6] for i in range(0, len(rows), 6)]
    draws = sorted(gain([r for b in rng.choices(blocks, k=len(blocks)) for r in b]) for _ in range(5000))
    return [gain(rows), draws[124], draws[4874]]


def run(source_path, folder, run_number, omit_single=False):
    profiles = {m: p for m, p in PROFILES.items() if not (omit_single and m == 'single')}
    references = ['bytecode', 'small'] if omit_single else ['bytecode', 'small', 'single']
    folder, source_path = folder.resolve(), source_path.resolve()
    private_root(folder)
    source = prepare(source_path, folder / 'input')
    edit, tool = source.with_name('digits.lsr'), folder / 'r'
    original = edit.read_text()
    compiler = folder / 'one/compile'
    compiler.mkdir(parents=True)
    for name in ('data_edit.py', 'session.py', 'floor_worker.py', 'ordinary_env.py'):
        shutil.copy2(Path(__file__).with_name(name), compiler / name)
    shutil.copytree(R, tool, ignore=shutil.ignore_patterns('__pycache__', '.lake'))
    checker = Path('blocks/.lake/build/bin/blocks')
    (tool / checker).parent.mkdir(parents=True)
    shutil.copy2(R / checker, tool / checker)
    snapshot = compiler_snapshot(tool)
    env = clean_environment()
    env.pop('LASER_UNITS', None)
    done = sp.run([sys.executable, '-m', 'compileall', '-q', '--invalidation-mode', 'checked-hash', '-l', tool], env=env, capture_output=True)
    diagnostics(folder, done.stdout + done.stderr)
    require(done.returncode == 0, 'compiler bytecode preparation failed')
    probe = sp.run([sys.executable, '-v', '-B', tool / 'laser.py', '--help'], env=env, capture_output=True)
    diagnostics(folder, probe.stderr)
    require(probe.returncode == 0 and any(b'code object from' in x and b'program.' in x and b'.pyc' in x for x in probe.stderr.splitlines()), 'baseline bytecode not used')
    # This is a private fixed compilation view; the installed SDK/toolchain are assumed fixed.
    for p in tool.rglob('*'):
        p.chmod(0o500 if p.is_dir() or p.name == 'blocks' else 0o400)
    tool.chmod(0o500)
    stubs = folder / 'unreached.c'
    externs = sorted({n for p in source.parent.glob('*.lsr') for n in re.findall(r'^extern fn (\w+)', p.read_text(), re.M)})
    stubs.write_text('\n'.join(f'void {n}(void) {{ __builtin_trap(); }}' for n in externs))
    report = {'run': run_number, 'descriptive_only': True, 'profiles': list(profiles), 'scope': 'ordinary real-function edits; fixed copied compiler and SDK/toolchain assumption', 'startup_ms': {}, 'first_ms': {}, 'resets': {}, 'rows': [], 'no_change': {}, 'memory_kib': {}, 'cache_bytes': {}, 'native_inputs': len(VALUES), 'fallback_seen': dict.fromkeys(profiles, False), 'order_seeds': {}, 'checked_bytecode': True, 'compiler_files_sha256': snapshot, 'machine': platform.platform(), 'python': platform.python_version(), 'cpu_count': os.cpu_count(), 'initial_load_average': list(os.getloadavg()), 'input_sha256': {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in source.parent.glob('*.lsr')}, 'cases_sha256': hashlib.sha256(Path(__file__).with_name('ordinary_cases.py').read_bytes()).hexdigest()}
    with contextlib.ExitStack() as stack:
        private_log = stack.enter_context(open(folder / 'worker-private-diagnostics.log', 'ab'))
        workers = {}
        for mode, profile in profiles.items():
            d = folder / mode
            d.mkdir(mode=0o700)
            if mode == 'bytecode':
                continue
            started = time.perf_counter()
            child_env = dict(env)
            if profile:
                child_env['LASER_UNITS'] = profile
            p = stack.enter_context(sp.Popen([sys.executable, '-B', compiler / 'floor_worker.py', d, source], env=child_env, stdin=sp.PIPE, stdout=sp.PIPE, stderr=private_log, text=True))
            stack.callback(p.stdin.close)
            require(p.stdout.readline() == 'ready\n', 'session startup failed')
            report['startup_ms'][mode] = round((time.perf_counter() - started) * 1000, 3)
            workers[mode] = p
        def build(mode):
            start = time.perf_counter()
            if mode == 'bytecode':
                done = sp.run([sys.executable, '-B', tool / 'laser.py', 'build', source, '--parts', '--jobs', '2', '-o', folder / mode / 'edit.o'], env=dict(env, LASER_CACHE=str(folder / mode / 'cache')), capture_output=True)
                elapsed = round((time.perf_counter() - start) * 1000, 3)
                diagnostics(folder, done.stdout + done.stderr)
                report['fallback_seen'][mode] |= b'Clang itself broke' in done.stderr
                require(done.returncode == 0, 'direct ordinary build failed')
            else:
                p = workers[mode]
                p.stdin.write('build\n')
                p.stdin.flush()
                require(p.stdout.readline() == 'done 0\n', 'ordinary session build failed')
                elapsed = round((time.perf_counter() - start) * 1000, 3)
                phases = json.loads((folder / mode / 'phases.json').read_text())
                report['fallback_seen'][mode] |= any(p['kind'] == 'compile' and (p['exit_status'] != 0 or p['optimization_flags'] != ['-O3']) for p in phases['processes'])
            return elapsed
        def cold(mode):
            with tempfile.TemporaryDirectory(prefix='verified-empty-', dir=folder) as empty:
                cache = Path(empty) / 'cache'
                cache.mkdir(mode=0o700)
                require(not list(cache.iterdir()), 'reference cache was not empty')
                product = Path(empty) / 'product.o'
                cold_env = dict(env, LASER_CACHE=str(cache))
                if profiles[mode]:
                    cold_env['LASER_UNITS'] = profiles[mode]
                started = time.perf_counter()
                done, blob = new_product(product, lambda: sp.run([sys.executable, '-B', tool / 'laser.py', 'build', source, '--parts', '--jobs', '2', '-o', product], env=cold_env, capture_output=True), lambda data: diagnostics(folder, data))
                elapsed = round((time.perf_counter() - started) * 1000, 3)
                fallback = b'Clang itself broke' in done.stderr
                return blob, elapsed, fallback
        initial_code, initial_bytes = {}, {}
        for mode in profiles:
            report['first_ms'][mode] = build(mode)
            initial_bytes[mode] = (folder / mode / 'edit.o').read_bytes()
            initial_code[mode] = hashlib.sha256(executable(initial_bytes[mode])).hexdigest()
        for mode in references:
            ref, _, fallback = cold(mode)
            report['fallback_seen'][mode] |= fallback
            require(ref == initial_bytes[mode], 'initial object disagrees with empty cache')
        require(initial_bytes['session'] == initial_bytes['bytecode'], 'initial session object differs')
        for family_index, family in enumerate(('arithmetic', 'predicate', 'helper')):
            edit.write_text(original)
            reset = {m: build(m) for m in profiles}
            require(all((folder / m / 'edit.o').read_bytes() == initial_bytes[m] for m in profiles), 'reset changed original output')
            report['resets'][family] = {'ms': reset, 'sha256': {m: hashlib.sha256(initial_bytes[m]).hexdigest() for m in profiles}}
            seen = {m: set() for m in profiles}
            orders = list(itertools.permutations(profiles)) * (24 // math.factorial(len(profiles)))
            seed = 3300 + run_number * 100 + family_index
            random.Random(seed).shuffle(orders)
            report['order_seeds'][family] = seed
            for i, order in enumerate(orders):
                edit.write_text(change(original, family, i, mixed=True))
                times = {mode: build(mode) for mode in order}
                outputs = {m: (folder / m / 'edit.o').read_bytes() for m in profiles}
                require(outputs['bytecode'] == outputs['session'], 'ordinary session bytes differ')
                applicable = {}
                cold_ms = {}
                for mode in profiles:
                    digest = hashlib.sha256(executable(outputs[mode])).hexdigest()
                    applicable[mode] = digest != initial_code[mode] and digest not in seen[mode]
                    seen[mode].add(digest)
                for mode in references:
                    ref, cold_ms[mode], fallback = cold(mode)
                    report['fallback_seen'][mode] |= fallback
                    require(ref == outputs[mode], 'incremental/empty-cache partition mismatch')
                answers = {m: native(folder, folder / m / 'edit.o', stubs, f'{family}-{i}-{m}') for m in profiles}
                require(all(x == answers['bytecode'] for x in answers.values()), 'native outcome mismatch')
                row = {'family': family, 'variant': i, 'load_average': list(os.getloadavg()), 'recorded_at_unix': time.time(), 'order': order, 'ms': times, 'applicable': applicable, 'cold_ms': cold_ms, 'fallback_seen': dict(report['fallback_seen']), 'sha256': {m: hashlib.sha256(v).hexdigest() for m, v in outputs.items()}, 'text_sha256': {m: hashlib.sha256(executable(v)).hexdigest() for m, v in outputs.items()}, 'native_returncode': answers['bytecode'][0], 'native_stdout_sha256': hashlib.sha256(answers['bytecode'][1]).hexdigest(), 'phase_detail': {m: json.loads((folder / m / 'phases.json').read_text()) for m in workers}}
                report['rows'].append(row)
                print(json.dumps({'run': run_number, 'row': row}), flush=True)
        for mode in profiles:
            before = (folder / mode / 'edit.o').read_bytes()
            times = unchanged(before, lambda: build(mode), lambda: (folder / mode / 'edit.o').read_bytes())
            report['no_change'][mode] = times
            if mode in workers:
                report['memory_kib'][mode] = int(sp.check_output(['ps', '-o', 'rss=', '-p', str(workers[mode].pid)], text=True).strip())
            report['cache_bytes'][mode] = sum(p.stat().st_size for p in (folder / mode / 'cache').rglob('*') if p.is_file())
        for family in ('arithmetic', 'predicate', 'helper'):
            subset = [r for r in report['rows'] if r['family'] == family]
            summary = {}
            for mode in profiles:
                values = [r['ms'][mode] for r in subset]
                good = qualification(subset, mode, report['fallback_seen'][mode] or report['fallback_seen']['bytecode'])
                summary[mode] = {'descriptive_median_ms': statistics.median(values), 'descriptive_p90_ms': percentile(values, .9), 'maximum_ms': max(values), 'at_least_100_ms': sum(x >= 100 for x in values), 'applicable': sum(r['applicable'][mode] for r in subset), 'validation_complete': good, 'speed_qualification': False}
                if mode != 'bytecode':
                    interval = uncertainty(subset, mode, 123)
                    summary[mode]['descriptive_block_saving_percent'] = interval
                    summary[mode]['observed_partial_bar'] = good and interval[0] >= 15 and interval[1] > 0
                    summary[mode]['speed_qualification'] = False
            print(json.dumps({'run': run_number, 'summary': family, 'values': summary}), flush=True)
        (folder / 'report.json').write_text(json.dumps(report))
        print(json.dumps({'run': run_number, 'costs': {k: v for k, v in report.items() if k != 'rows'}}), flush=True)


def main():
    os.umask(0o077)
    source_path, folder = map(Path, sys.argv[1:3])
    folder = folder.resolve()
    private_root(folder)
    omit_single = '--omit-single' in sys.argv[3:]
    selected = [x for x in sys.argv[3:] if x != '--omit-single']
    numbers = [int(selected[0])] if selected else range(2)
    for number in numbers:
        run(source_path, folder / str(number), number, omit_single)


if __name__ == '__main__':
    try:
        main()
    except Exception:
        if len(sys.argv) > 2 and Path(sys.argv[2]).is_dir():
            diagnostics(Path(sys.argv[2]), traceback.format_exc().encode())
        print('Ordinary edit experiment failed; retain private diagnostics and do not qualify results.', file=sys.stderr)
        raise SystemExit(1)
