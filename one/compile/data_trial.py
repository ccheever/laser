"""Private, checked experiment. Pass the s/ directory of Ibex 6S f3e78e5."""
import contextlib
import ctypes
import hashlib
import itertools
import json
import os
import platform
from pathlib import Path
import random
import re
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
import time

from data_edit import require
from edits import prepare, R


@contextlib.contextmanager
def session(directory, compiler, source, mode):
    directory.mkdir()
    command = 'from data_edit import *; worker(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])'
    with sp.Popen([sys.executable, '-B', '-c', command, directory, source, mode],
                  cwd=compiler, text=True, stdin=sp.PIPE, stdout=sp.PIPE) as p:
        try:
            require(p.stdout.readline() == 'ready\n', 'startup failed')
            yield p
        finally:
            p.stdin.close()


def build(worker, good=True):
    start = time.perf_counter()
    worker.stdin.write('build\n')
    worker.stdin.flush()
    answer = worker.stdout.readline()
    elapsed = time.perf_counter() - start
    require(answer == 'done 0\n' if good else answer in ('done 1\n', 'done 2\n'), 'unexpected answer ' + answer)
    return round(elapsed * 1000, 3)


def execute(folder, path, stubs, index, expected):
    target = folder / f'probe{index}.dylib'
    sp.run(['clang', '-dynamiclib', path, stubs, '-o', target], capture_output=True, check=True)
    native = ctypes.CDLL(str(target))
    f = native.s_num_text
    f.argtypes, f.restype = [ctypes.c_double, ctypes.c_void_p], ctypes.c_uint32
    out = (ctypes.c_ubyte * 64)()
    n = f(float('nan'), out)
    require(n == len(expected) and bytes(out[:n]) == expected, 'unexpected caller result')


def compare(folder, entry):
    # All arms use the same private copy of the compiler and the same SDK.
    # No project or user include directory can shadow the copied runtime.
    for name in ('CPATH', 'C_INCLUDE_PATH', 'CPLUS_INCLUDE_PATH', 'OBJC_INCLUDE_PATH',
                 'LASER_UNITS', 'PYTHONPYCACHEPREFIX', 'LIBRARY_PATH'):
        os.environ.pop(name, None)
    compiler = folder / 'one/compile'
    compiler.mkdir(parents=True)
    for name in ('data_edit.py', 'session.py'):
        shutil.copy2(Path(__file__).with_name(name), compiler / name)
    shutil.copytree(R, folder / 'r', ignore=shutil.ignore_patterns('__pycache__', '.lake'))
    tool = Path('blocks/.lake/build/bin/blocks')
    (folder / 'r' / tool).parent.mkdir(parents=True)
    shutil.copy2(R / tool, folder / 'r' / tool)
    edit = entry.with_name('digits.lsrr')
    original = edit.read_text()
    externs = {name for p in entry.parent.glob('*.lsrr') for name in re.findall(r'^extern fn (\w+)', p.read_text(), re.M)}
    stubs = folder / 'unreached.c'
    stubs.write_text('\n'.join(f'void {n}(void) {{ __builtin_trap(); }}' for n in sorted(externs)))
    modes = ('ordinary', 'relink', 'patch')
    report = dict(scope="Isolated data profile, first twelve same-length edits only. Miss controls excluded.",
                  python=platform.python_version(), machine=platform.machine(),
                  compiler=sp.check_output(['clang','--version'], text=True).splitlines()[0],
                  prepared_input_sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                                         for p in sorted(entry.parent.glob('*.lsrr'))},
                  modes=modes, startup_ms={}, first_ms={}, rows=[], controls=[], rss_kib={}, cache_bytes={})
    with contextlib.ExitStack() as stack:
        workers = {}
        for mode in modes:
            start = time.perf_counter()
            workers[mode] = stack.enter_context(session(folder / mode, compiler, entry, mode))
            report['startup_ms'][mode] = round((time.perf_counter() - start)*1000, 3)
            report['first_ms'][mode] = build(workers[mode])
        template = folder / 'patch/template'
        require(template.exists(), 'no template')
        inputs = [(f'{i:03d}', f'{i:03d}'.encode()) for i in range(12)]
        inputs += [(r'a\0b', b'a\0b'), ('NaN!', b'NaN!'), ('xyz', b'xyz'), ('abc', b'abc')]
        orders = itertools.cycle(itertools.permutations(modes))
        for i, (spelling, expected) in enumerate(inputs):
            text = original.replace('"NaN"', f'"{spelling}"', 1)
            if i == 15:
                text = text.replace('if x < 0:', 'if x < -1:', 1)
                require('if x < -1:' in text, 'missing arithmetic edit')
            edit.write_text(text)
            before = template.read_bytes()
            order = next(orders)
            times = {m: build(workers[m]) for m in order}
            hit = before == template.read_bytes()
            require(hit == (i <= 12), 'unexpected template hit or miss')
            patched = (folder / 'patch/edit.o').read_bytes()
            require(patched == (folder / 'relink/edit.o').read_bytes(), 'incremental byte mismatch')
            # New process and empty caches for every independent full rebuild.
            with session(folder / 'clean', compiler, entry, 'relink') as clean:
                build(clean)
            require(patched == (folder / 'clean/edit.o').read_bytes(), 'clean byte mismatch')
            shutil.rmtree(folder / 'clean')
            for mode in ('patch', 'ordinary'):
                execute(folder, folder / mode / 'edit.o', stubs, f'{mode}{i}', expected)
            row = dict(order=order, ms=times, hit=hit, sha256=hashlib.sha256(patched).hexdigest())
            report['rows' if i < 12 else 'controls'].append(row)
            if i == 0:
                report['text_bytes'] = {}
                for mode in modes:
                    sizes = sp.check_output(['size', '-m', folder/mode/'edit.o'], text=True)
                    report['text_bytes'][mode] = int(re.search(r'__text\): (\d+)', sizes)[1])
                report['object_bytes'] = {m:(folder / m / 'edit.o').stat().st_size for m in modes}
        edit.write_text(original + '\n?\n')
        build(workers['patch'], good=False)
        edit.write_text(text)
        build(workers['patch'])
        require((folder / 'patch/edit.o').read_bytes() == patched, 'bad recovery')
        for m, proc in workers.items():
            report['rss_kib'][m] = int(sp.check_output(['ps', '-o', 'rss=', '-p', str(proc.pid)]).strip())
            report['cache_bytes'][m] = sum(f.stat().st_size for f in (folder/m).rglob('*') if f.is_file() and f.name != 'edit.o')
        template.write_bytes(template.read_bytes()[:-1])
        build(workers['patch'], good=False)
        # An earlier header, even with an unchanged dependency, ends this private session.
        (folder / 'r/stdint.h').write_text('#error earlier header\n')
        p = workers['patch']
        p.stdin.write('build\n')
        p.stdin.flush()
        require(p.wait(timeout=10) != 0, 'shadow header ignored')
    median = statistics.median
    report['median_ms'] = {m:median(r['ms'][m] for r in report['rows']) for m in modes}
    rng = random.Random(123)
    for m in modes[:2]:
        def gain(rows):
            return round(100 * (1 - median(r['ms']['patch'] for r in rows) / median(r['ms'][m] for r in rows)), 2)
        values = sorted(gain(rng.choices(report['rows'], k=12)) for _ in range(5000))
        report[m + '_saving_percent'] = [gain(report['rows']), values[124], values[4874]]
    return report


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp).resolve()
        print(json.dumps(compare(folder, prepare(Path(sys.argv[1]), folder / 'input')), indent=2))
