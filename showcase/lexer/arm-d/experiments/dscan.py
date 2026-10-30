#!/usr/bin/env python3
"""[inferred] Reproduce the measurement-only direct-scan shape splice.

@ref LLP 0002.003#36-benchmark-discipline — dev selection; held-out once, last.
Run with PYTHONDONTWRITEBYTECODE=1. Generated files stay under raw/dscan/.
"""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import statistics
import struct
import subprocess

import dscan_asm
from instrument import object_text

HERE = Path(__file__).resolve().parent
D = HERE.parent
ROOT = HERE.parents[3]
RAW = HERE / 'raw/dscan'
BENCH = ROOT / 'showcase/lexer/bench'
PIN = '19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480'
VARIANTS = {'shape': '', 'dscan-ident': 'i', 'dscan-quote': 'q',
            'dscan-line': 'l', 'dscan-all': 'ilq'}
ARMS = ['b', 'c', 'c-vector'] + list(VARIANTS)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def write(name, data):
    (RAW / name).write_text(json.dumps(data, indent=2) + '\n')


def env(**extra):
    return {**os.environ, 'RUSTFLAGS': '-C target-cpu=native',
            'CARGO_NET_OFFLINE': 'true', 'PYTHONDONTWRITEBYTECODE': '1', **extra}


def run(args, label, cwd=ROOT, environment=None):
    args = list(map(str, args))
    with (RAW / 'commands.jsonl').open('a') as out:
        out.write(json.dumps(dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                                 args=args, cwd=str(cwd), env=environment)) + '\n')
    with (RAW / (label + '.log')).open('w') as log:
        result = subprocess.run(args, cwd=cwd, env=env(**(environment or {})),
                                stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        print((RAW / (label + '.log')).read_text()[-5000:], flush=True)
        raise RuntimeError(f'{label}: exit {result.returncode}')
    print(f'{label}: PASS', flush=True)


def export_image(name, base, data, bitmap):
    m = {**base, 'words': [f'0x{x:08x}' for x in struct.unpack(f'<{len(data)//4}I', data)],
         'codeBitmap': bitmap, 'codeWords': sum(bitmap),
         'wordsSha256': hashlib.sha256(data).hexdigest()}
    if name != 'shape':
        # [inferred] These fields are labels, not receipts; prevent confusion
        # with the theorem's frozen-image provenance.
        for key in ['frozenProgramHash', 'relationHash', 'machineHash']:
            m[key] = 'UNPROVED-DSCAN-' + base[key]
    write(name + '.json', m)
    literal = ['laser-arm64-words-v1', 'entryOffset 0', f'codeWords {sum(bitmap)}',
               'frameBytes 25904', 'frameAlign 16',
               'codeBitmap ' + ' '.join(str(int(x)) for x in bitmap),
               'pool $threshold 24108 309', 'words', *m['words']]
    (RAW / (name + '.words')).write_text('\n'.join(literal) + '\n')
    (RAW / (name + '.bin')).write_bytes(data)


def generate():
    RAW.mkdir(parents=True, exist_ok=True)
    (RAW / 'bin').mkdir(exist_ok=True)
    m = json.loads((D / 'image/shape/lexer-image.json').read_text())
    original = b''.join(int(w, 16).to_bytes(4, 'little') for w in m['words'])
    assert hashlib.sha256(original).hexdigest() == PIN
    assert len(original) == 24420 and m['codeWords'] == 4359
    reports = {}
    for name, scans in VARIANTS.items():
        changed = bytearray(original)
        bitmap = list(m['codeBitmap'])
        patches = []
        for index, (start, limit, body) in enumerate(dscan_asm.patches(scans)):
            # [inferred] Reuse the existing Mach-O extraction approach, but
            # preserve addresses instead of reassembling unaffected words.
            labels = {int(s, 16) for s in re.findall(r'\bL([0-9a-f]+)\b', body)}
            asm = '.text\nD_origin:\n'
            asm += ''.join(f'.set L{p:x}, D_origin+{p}\n' for p in sorted(labels))
            asm += f'.org {start}\n{body}\n.globl _D_end\n_D_end:\n'
            source = RAW / f'{name}-{index}.s'
            obj = source.with_suffix('.o')
            source.write_text(asm)
            run(['clang', '-c', source, '-o', obj], f'assemble-{name}-{index}')
            data = object_text(obj)
            assert start < len(data) <= limit, (name, start, len(data), limit)
            changed[start:len(data)] = data[start:]
            bitmap[start//4:len(data)//4] = [True] * ((len(data)-start)//4)
            patches.append(dict(start=start, end=len(data), allowed_end=limit))
        export_image(name, m, changed, bitmap)
        reports[name] = dict(patches=patches, image_sha256=sha(RAW / (name + '.bin')))
    write('patches.json', reports)


def image_env(name):
    return {'ARM_D_UNPROVED_EXPERIMENT': '1',
            'ARM_D_IMAGE': str(RAW / (name + '.json')),
            'ARM_D_WORDS': str(RAW / (name + '.words')),
            'CARGO_TARGET_DIR': str(RAW / 'd-target')}


def build():
    generate()
    for arm, binary in [('b', 'lexer_arm_b'), ('c', 'arm-c-O3')]:
        target = RAW / (arm + '-target')
        settings = {'CARGO_TARGET_DIR': str(target)}
        if arm == 'c':
            settings['LASER_CLI'] = os.environ.get('LASER_CLI',
                '/Users/ccheever/projects/laser/target/debug/laser')
        run(['cargo', 'build', '--offline', '--release', '--manifest-path',
             ROOT / f'showcase/lexer/arm-{arm}/Cargo.toml'], 'build-' + arm,
            environment=settings)
        shutil.copy2(target / 'release' / binary, RAW / 'bin' / arm)
    build_c_vector()
    for name in VARIANTS:
        run(['cargo', 'build', '--offline', '--release', '--manifest-path', D / 'Cargo.toml',
             '--bin', 'arm-d'], 'build-' + name, environment=image_env(name))
        shutil.copy2(RAW / 'd-target/release/arm-d', RAW / 'bin' / name)
        run([RAW / 'bin' / name, '--image-info'], 'image-info-' + name)
        # [observed] The regular harness independently checks file and loaded
        # bytes before every session; also search the entire extent here.
        data = (RAW / (name + '.bin')).read_bytes()
        assert (RAW / 'bin' / name).read_bytes().count(data) == 1
    write('binaries.json', {name: sha(RAW / 'bin' / name) for name in ARMS})


def build_c_vector():
    # [inferred] Use ATTRIBUTION's occurrence-checked transformations, writing
    # their outputs here instead of into arm-b's experiment directory.
    import sys
    sys.path.insert(0, str(ROOT / 'showcase/lexer/arm-b/experiments'))
    from c_variants import substitute_function
    emitted, = (RAW / 'c-target/release/build').glob('*/out/main.c')
    dest = RAW / 'c-vector'
    dest.mkdir(exist_ok=True)
    source = '#include "direct_scan.h"\n' + emitted.read_text()
    source = substitute_function(source,
        'static uint64_t f_ident_end(t4 l0_b, uint64_t l1_start, uint64_t l2_limit)',
        'return attr_ident(l0_b.ptr, l1_start, l2_limit);')
    begin = source.index('for (;;) {', source.index('uint64_t l11_physical_end = v22;'))
    end = source.index('brk23: ;', begin) + len('brk23: ;')
    source = source[:begin] + 'l11_physical_end = attr_newline(l0_b.ptr, l11_physical_end, l1_n);\n' + source[end:]
    begin = source.index('bool v190 = false;')
    end = source.index(' l13_kind = ((uint32_t)3LL);', begin)
    source = source[:begin] + '''
uint32_t attr_bad = attr_quoted(l0_b.ptr, &l6_i, l1_end);
if (attr_bad) return attr_bad;
''' + source[end:]
    (dest / 'main.c').write_text(source)
    shutil.copy2(ROOT / 'showcase/lexer/arm-b/experiments/direct_scan.h', dest)
    shutil.copy2(emitted.parent / 'bridge-O3.c', dest / 'bridge.c')
    run(['clang', '-std=c11', '-O3', '-ffp-contract=off', '-mcpu=native', '-g', '-w',
         '-fno-strict-aliasing', '-DLSR_COUNT_ALLOC', '-DATTR_SCALAR=0', '-c',
         dest / 'bridge.c', '-o', dest / 'scan.o'], 'c-vector-clang')
    run(['ar', 'crs', dest / 'libscan.a', dest / 'scan.o'], 'c-vector-ar')
    (dest / 'main.rs').write_text('''extern crate lexer_common;
use lexer_common::{LexOut, Token, Refusal};
extern "C" { fn arm_c_O3(src: *const u8, n: usize, t: *mut Token, cap: usize, r: *mut Refusal) -> LexOut; }
unsafe fn lex(src: *const u8, n: usize, t: *mut Token, cap: usize, r: *mut Refusal) -> LexOut { arm_c_O3(src,n,t,cap,r) }
fn main() { lexer_common::harness_main("c-vector", lex) }
''')
    common, = (RAW / 'c-target/release/deps').glob('liblexer_common-*.rlib')
    run(['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'debuginfo=1',
         '-C', 'target-cpu=native', dest / 'main.rs', '--extern', f'lexer_common={common}',
         '-L', f'native={dest}', '-l', 'static=scan', '-l', 'm', '-o', RAW / 'bin/c-vector'],
        'c-vector-rustc')
    write('c-vector-build.json', dict(input_c=sha(emitted), output_c=sha(dest / 'main.c'),
                                     header=sha(dest / 'direct_scan.h')))


def equality(heldout=False):
    if heldout:
        assert not (RAW / 'heldout.json').exists(), 'held-out is a single final invocation'
        assert (RAW / 'summary.json').exists(), 'freeze final measurements first'
        assert json.loads((RAW / 'summary.json').read_text())['hashes'] == hashes()
    names = ARMS
    args = ['node', BENCH / 'same-spans.mjs', *[RAW / 'bin' / n for n in names]]
    if heldout:
        # [inferred] One invocation, explicit 310 paths plus accepted cat;
        # never benchmark or use these files for candidate selection.
        files = sorted((BENCH / 'raw/heldout').iterdir())
        assert len(files) == 310
        for path in files + [BENCH / 'raw/heldout-accepted.cat']:
            args += ['--input', path]
        run(args, 'equal-heldout')
        write('heldout.json', dict(hashes=hashes(), files=311, different=0))
        return
    run(args, 'equal-dev')
    run([*args, '--input', BENCH / 'raw/dev-accepted.cat'], 'equal-cat')
    for name in VARIANTS:
        run([RAW / 'bin' / name, '--goldens', ROOT / 'ladder/02-lexer/fixtures'],
            'goldens-' + name)
    write('equality.json', dict(hashes=hashes(), dev_files=310, different=0))


def hashes():
    return {name: sha(RAW / 'bin' / name) for name in ARMS}


def bench(session):
    assert json.loads((RAW / 'equality.json').read_text())['hashes'] == hashes()
    assert not (RAW / 'heldout.json').exists(), 'choices frozen after held-out'
    names = ARMS if session % 2 else list(reversed(ARMS))
    run(['node', BENCH / 'run.mjs', *[RAW / 'bin' / n for n in names],
         '--input', BENCH / 'raw/dev-accepted.cat', '--unofficial', '--rounds', '11',
         '--iters', '101', '--warmup', '15', '--out', RAW / f'session-{session}.jsonl'],
        f'session-{session}')


def summarize():
    result = dict(hashes=hashes(), sessions={})
    for session in [1, 2]:
        rows = [json.loads(s) for s in (RAW / f'session-{session}.jsonl').read_text().splitlines()]
        assert len(rows) == 11 * len(ARMS)
        assert all('error' not in r and r['official'] is False and r['tokens'] == 259741
                   and r['refusals'] == 0 and r['bytes_consumed'] == 1451061
                   and r['batch'] == 1 for r in rows)
        order = ARMS if session % 2 else list(reversed(ARMS))
        for i in range(11):
            expected = order[i % len(order):] + order[:i % len(order)]
            assert [Path(r['binary']).name for r in rows if r['round'] == i + 1] == expected
        table = {}
        for name in ARMS:
            samples = [r['ns_median']/1e6 for r in rows if Path(r['binary']).name == name]
            assert len(samples) == 11
            table[name] = dict(ms=statistics.median(samples), low=min(samples), high=max(samples))
        for values in table.values():
            for anchor in ['b', 'c', 'shape']:
                values['/' + anchor] = values['ms'] / table[anchor]['ms']
            values['gate_ms'] = 1.5 * table['b']['ms']
            values['pass'] = values['ms'] <= values['gate_ms']
        result['sessions'][str(session)] = table
        result.setdefault('loads', {})[str(session)] = dict(
            start=rows[0]['timestamp_utc'], last_process_start=rows[-1]['timestamp_utc'],
            one_minute_min=min(r['load_avg'][0] for r in rows),
            one_minute_max=max(r['load_avg'][0] for r in rows))
    write('summary.json', result)
    for name in ARMS:
        print(name, ' | '.join(f'{t[name]["ms"]:.3f} [{t[name]["low"]:.3f}–{t[name]["high"]:.3f}]'
              + f' /b={t[name]["/b"]:.3f} /c={t[name]["/c"]:.3f} /shape={t[name]["/shape"]:.3f}'
              for t in result['sessions'].values()))


def tests():
    # [inferred] Packaging tests are identical across variants; semantic
    # equality/goldens and the guard checker separately cover all four.
    for name in ['shape', 'dscan-all']:
        run(['cargo', 'test', '--offline', '--release', '--manifest-path', D / 'Cargo.toml'],
            'test-' + name, environment=image_env(name))


def contract():
    common, = (RAW / 'c-target/release/deps').glob('liblexer_common-*.rlib')
    for name in VARIANTS:
        symbol = 'shape_image' if name == 'shape' else 'variant_image'
        m = json.loads((RAW / (name + '.json')).read_text())
        path = RAW / (name + '-contract.s')
        path.write_text(f'.text\n.p2align 2\n.globl _{symbol}\n_{symbol}:\n'
                        + ''.join('.long ' + w + '\n' for w in m['words']))
        run(['clang', '-c', path, '-o', path.with_suffix('.o')], 'contract-assemble-' + name)
    result = {}
    for name in VARIANTS:
        if name == 'shape':
            continue
        binary = RAW / ('contract-' + name)
        run(['rustc', '--edition=2021', '-C', 'opt-level=2', HERE / 'dscan_contract.rs',
             '--extern', f'lexer_common={common}', '-C', f'link-arg={RAW}/shape-contract.o',
             '-C', f'link-arg={RAW}/{name}-contract.o', '-o', binary], 'contract-build-' + name)
        for image in ['shape', name]:
            assert binary.read_bytes().count((RAW / (image + '.bin')).read_bytes()) == 1
        run([binary], 'contract-' + name)
        result[name] = dict(cases=1637, binary_sha256=sha(binary),
                            image_sha256=sha(RAW / (name + '.bin')))
    write('contract.json', result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['generate', 'build', 'check', 'time', 'summary', 'test', 'contract', 'heldout'])
    parser.add_argument('--session', type=int, default=1)
    args = parser.parse_args()
    RAW.mkdir(parents=True, exist_ok=True)
    if args.action == 'generate': generate()
    elif args.action == 'build': build()
    elif args.action == 'check': equality()
    elif args.action == 'time': bench(args.session)
    elif args.action == 'summary': summarize()
    elif args.action == 'test': tests()
    elif args.action == 'contract': contract()
    else: equality(heldout=True)


if __name__ == '__main__':
    main()
