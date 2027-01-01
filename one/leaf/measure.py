"""Reproducible measurements, not a repository gate. ARM64 macOS only."""
import argparse
import json
import os
from pathlib import Path
import platform
import random
import resource
import statistics
import subprocess
import sys
import tempfile
import time

from emit import assembly, emit
from verify import Unsupported, admit_declaration, read_symbol, source, validate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
NAMES = ('mix', 'delta')


def run(args):
    return subprocess.run([str(a) for a in args], check=True, capture_output=True, text=True)


def product(mode, out):
    if mode == 'ordinary':
        run([sys.executable, '-B', ROOT / 'r/laser.py', 'build', HERE / 'plain.lsr', '--target', 'arm64-macos', '-o', out])
    else:
        specs = [source(HERE / 'plain.lsr', n) for n in NAMES]
        asm = out.with_suffix('.s')
        asm.write_text(''.join(assembly(s.name, emit(s)) for s in specs))
        run(['clang', '-c', asm, '-o', out])
    for n in NAMES:
        assert validate(source(HERE / 'plain.lsr', n), read_symbol(out, n)) == 'equivalent'


def feasibility(folder):
    sys.path.insert(0, str(ROOT / 'r'))
    from syntax import Parser
    count, admitted, errors = 0, [], []
    for path in sorted(folder.rglob('*.lsr')):
        try:
            p = Parser(path.read_text(), 0)
            for d in p.file():
                if d[0] not in ('fn', 'pub'):
                    continue
                count += 1
                try:
                    s = admit_declaration(d)
                    admitted.append(f'{path.relative_to(folder)}:{s.name}')
                except Unsupported:
                    pass
            errors.extend(type(e).__name__ for e in p.errors)
        except Exception as e:
            errors.append(f'{path.name}: {type(e).__name__}')
    return dict(folder=str(folder), functions=count, admitted=admitted, parse_errors=errors,
                limitation='Syntax candidates only; actual fixtures also pass production type checking. No rejected function is claimed equivalent.')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--product', choices=('ordinary', 'direct'))
    p.add_argument('--out', type=Path)
    p.add_argument('--consumer', type=Path)
    a = p.parse_args()
    if a.product:
        product(a.product, a.out)
        return
    result = dict(platform=platform.platform(), python=sys.version.split()[0],
                  clang=run(['clang', '--version']).stdout.splitlines()[0],
                  workload='two public u64 wrapping arithmetic leaves; identical object boundary plus independent validation',
                  rule='seven alternating paired warm-cache whole process times; report all samples and medians, no production adoption from toy speed',
                  pairs_ms=[], noise_control_ms=[], stages_ms={}, memory={}, bytes={})
    if a.consumer:
        result['consumer'] = feasibility(a.consumer)
    with tempfile.TemporaryDirectory(prefix='laser-leaf-measure-') as temp:
        folder = Path(temp)
        os.environ['LASER_CACHE'] = str(folder / 'cache')
        for mode in ('ordinary', 'direct'):
            product(mode, folder / f'{mode}.o')
        for i in range(7):
            pair = {}
            for mode in (('ordinary', 'direct') if i % 2 == 0 else ('direct', 'ordinary')):
                start = time.perf_counter_ns()
                run([sys.executable, '-B', __file__, '--product', mode, '--out', folder / f'{mode}.o'])
                pair[mode] = (time.perf_counter_ns() - start) / 1e6
            result['pairs_ms'].append(pair)
        for _ in range(4):
            pair = []
            for _ in range(2):
                start = time.perf_counter_ns()
                run([sys.executable, '-B', __file__, '--product', 'ordinary', '--out', folder / 'control.o'])
                pair.append((time.perf_counter_ns() - start) / 1e6)
            result['noise_control_ms'].append(pair)
        for mode in ('ordinary', 'direct'):
            result['bytes'][mode] = dict(object=(folder / f'{mode}.o').stat().st_size,
                                         text=sum(4 * len(read_symbol(folder / f'{mode}.o', n)) for n in NAMES))
            measured = run(['/usr/bin/time', '-l', sys.executable, '-B', __file__, '--product', mode, '--out', folder / f'{mode}.o'])
            result['memory'][mode] = [s.strip() for s in measured.stderr.splitlines() if 'maximum resident set size' in s or 'peak memory footprint' in s]
        run([sys.executable, '-B', ROOT / 'r/laser.py', 'build', HERE / 'plain.lsr', '-o', folder / 'plain.c'])
        for opt in ('-O0', '-O3'):
            samples = []
            for _ in range(7):
                start = time.perf_counter_ns()
                run(['clang', opt, '-mllvm', '-vectorize-slp=false', '-fno-builtin-memset', '-DNO_SLP', '-I', ROOT / 'r', '-c', folder / 'plain.c', '-o', folder / 'c.o'])
                samples.append((time.perf_counter_ns() - start) / 1e6)
            result['stages_ms']['already_generated_C_to_object_' + opt] = samples
        for label, action in (
            ('front_end', lambda: [source(HERE / 'plain.lsr', n) for n in NAMES]),
            ('emission', lambda: [emit(s) for s in specs]),
            ('validation_existing_object', lambda: [validate(s, read_symbol(folder / 'direct.o', s.name)) for s in specs]),
            ('assembler_object', lambda: run(['clang', '-c', folder / 'direct.s', '-o', folder / 'assembled.o'])),
            ('system_dynamic_link', lambda: run(['clang', '-dynamiclib', folder / 'direct.o', '-o', folder / 'direct.dylib']))):
            specs = [source(HERE / 'plain.lsr', n) for n in NAMES]
            samples = []
            for _ in range(7):
                start = time.perf_counter_ns()
                action()
                samples.append((time.perf_counter_ns() - start) / 1e6)
            result['stages_ms'][label] = samples
    result['medians_ms'] = {mode: statistics.median(pair[mode] for pair in result['pairs_ms']) for mode in ('ordinary', 'direct')}
    savings = [x['ordinary'] - x['direct'] for x in result['pairs_ms']]
    rng = random.Random(31008)
    boot = sorted(statistics.median(rng.choices(savings, k=len(savings))) for _ in range(10000))
    result['paired_saving_ms'] = dict(median=statistics.median(savings), bootstrap_95_percentile=[boot[249], boot[9749]],
                                      limitation='Seven shared-host pairs; bootstrap is descriptive and does not model drift or useful-work coverage.')
    result['assessment'] = 'Keep explicit research for 006/007. Withdraw production direct-backend proposal: tiny arithmetic fixtures, no admitted Ibex function, larger direct code, no useful-work advantage established. Timing noise and shared host remain.'
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
