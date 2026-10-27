#!/usr/bin/env python3
"""Opt-in unproved V2-through-clang experiment; generated products stay in raw/.

@ref LLP 0002.003#36-benchmark-discipline — check executable hashes before rotated timing.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import statistics
import subprocess

import gap_count as gap
import instrument
import image
import v2clang_ir as ir
from v2clang_count import instrument_c

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RAW = HERE / 'raw/v2clang'
CAT = ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'
ROWS = ['arm-c', 'control', 'v2', 'v2-inline', 'proved-v2', 'arm-b']
FLAGS = ['-std=c11', '-O3', '-ffp-contract=off', '-mcpu=native', '-g', '-w',
         '-fno-strict-aliasing', '-DLSR_COUNT_ALLOC']


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args, label, env=None):
    args = list(map(str, args))
    with (RAW / 'commands.txt').open('a') as log:
        log.write(shlex.join(args) + '\n')
    with (RAW / (label + '.log')).open('w') as log:
        result = subprocess.run(args, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        print((RAW / (label + '.log')).read_text()[-6000:], flush=True)
        raise RuntimeError(f'{label}: exit {result.returncode}')
    print(label + ': PASS', flush=True)


def stamp(label):
    utc = subprocess.check_output(['date', '-u', '+%Y-%m-%dT%H:%M:%SZ'], text=True).strip()
    with (RAW / 'milestones.txt').open('a') as log:
        log.write(utc + ' ' + label + '\n')
    print(utc + ' ' + label, flush=True)


def init(archive, corpus, controls):
    (RAW / 'bins').mkdir(parents=True, exist_ok=True)
    for mode in ('all-no-inline-range', 'ident-table', 'emit-flat'):
        shutil.copyfile(archive / f'shape-{mode}-base.ir.txt', RAW / f'{mode}.ir.txt')
    assert digest(RAW / 'all-no-inline-range.ir.txt') == '1d324bd2a502a2d562934965bbc7341d42c974e519059639246c1b278f28170e'
    v2 = ir.read(RAW / 'all-no-inline-range.ir.txt')
    frozen = ir.make_frozen(v2, ir.read(RAW / 'ident-table.ir.txt'), ir.read(RAW / 'emit-flat.ir.txt'))
    runtime = (ROOT / 'crates/laser-native/src/runtime.h').read_text()
    for name, program in [('control', frozen), ('v2', v2)]:
        (RAW / (name + '.json')).write_text(json.dumps(program, indent=2)+'\n')
        (RAW / (name + '.c')).write_text(ir.Producer(program).produce(runtime))
    inlined = ir.inline_v2(v2)
    (RAW / 'v2-inline.json').write_text(json.dumps(inlined, indent=2)+'\n')
    (RAW / 'v2-inline.c').write_text(ir.Producer(inlined).produce(runtime))
    target = CAT.parent
    target.mkdir(parents=True, exist_ok=True)
    if not (target / 'dev').exists():
        shutil.copytree(corpus / 'dev', target / 'dev')
    shutil.copyfile(corpus / 'dev-accepted.cat', CAT)
    assert len(list((target / 'dev').iterdir())) == 310
    assert digest(CAT) == 'eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b'
    for src, dst in [('arm-b', 'arm-b'), ('s4v2', 'proved-v2')]:
        shutil.copy2(controls / src, RAW / 'bins' / dst)
    shutil.copy2(ROOT / 'showcase/lexer/arm-c/target/release/arm-c-O3', RAW / 'bins/arm-c-original')
    inputs = dict(head=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(),
                  archive=str(archive), corpus=str(corpus), controls=str(controls),
                  inputSha256=digest(CAT), inputBytes=CAT.stat().st_size,
                  irSources={p.name: digest(p) for p in RAW.glob('*.ir.txt')},
                  frozenSources={str(p.relative_to(ROOT)): digest(p) for p in (ROOT / 'showcase/lexer/fragment/ir').glob('*.lean')})
    (RAW / 'inputs.json').write_text(json.dumps(inputs, indent=2)+'\n')


def build(name):
    private = name == 'v2-core'
    if private:
        prepare_v2_core()
    elif name == 'arm-c':
        source = next((ROOT / 'showcase/lexer/arm-c/target/release/build').glob('*/out/bridge-O3.c'))
    else:
        source = RAW / (name + '.c')
    if not private:
        run(['clang', *FLAGS, '-S', source, '-o', RAW / f'gap-{name}.s'], name+'-compile')
    blocks = instrument_c(name, RAW)
    deps = ROOT / 'showcase/lexer/arm-c/target/release/deps'
    common = next(deps.glob('liblexer_common-*.rlib'))
    run(['clang', '-O3', '-Wall', '-Wextra', '-Werror', '-c', HERE / 'gap_usage.c',
         '-o', RAW / 'usage.o'], name+'-usage')
    for counter in (False, True):
        suffix = '-count' if counter else ''
        obj = RAW / f'gap-{name}{suffix}.o'
        run(['clang', '-c', RAW / f'gap-{name}{suffix}.s', '-o', obj], name+suffix+'-assemble')
        args = ['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
                '--extern', f'lexer_common={common}', '-L', f'dependency={deps}',
                '-C', f'link-arg={obj}', '-C', f'link-arg={RAW / "usage.o"}',
                '-C', 'link-arg=-lm', HERE / 'gap_driver.rs', '-o', RAW / 'bins' / (name+suffix)]
        if counter:
            args += ['--cfg', 'gap_counts']
        if private:
            args += ['--cfg', 'gap_private']
        run(args, name+suffix+'-link', {**os.environ, 'GAP_BLOCKS': str(blocks)})
        if private and not counter:
            check_linked_core(RAW / 'bins' / name, instrument.object_text(obj))
    if name == 'arm-c':
        original = next((ROOT / 'showcase/lexer/arm-c/target/release/build').glob('*/out/arm-c-O3.o'))
        assert instrument.object_text(original) == instrument.object_text(RAW / 'gap-arm-c.o')
    stamp('built '+name+' ordinary/counter pair')


def check_linked_core(binary, expected):
    import struct
    symbols = {}
    output = subprocess.check_output(['nm', '-n', str(binary)], text=True)
    for line in output.splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[2] in ('_experiment_image', '_experiment_image_end'):
            symbols[fields[2]] = int(fields[0], 16)
    start, end = symbols['_experiment_image'], symbols['_experiment_image_end']
    data = binary.read_bytes()
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    pos = 32
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from('<I', data, pos+64)[0]):
                sec = pos+72+80*j
                address, length, offset = struct.unpack_from('<QQI', data, sec+32)
                if address <= start < end <= address+length:
                    assert data[offset+start-address:offset+end-address] == expected
                    (RAW / 'v2-core-linked.json').write_text(json.dumps(dict(
                        executableSha256=digest(binary), imageSha256=hashlib.sha256(expected).hexdigest(), bytes=len(expected)))+'\n')
                    return
        pos += size
    raise ValueError('no section contains the complete core')


def prepare_v2_core():
    import struct
    pin = json.loads((HERE.parent / 'image/s4v2/lexer-image.json').read_text())
    metadata = json.loads((RAW / 'v2-frames.json').read_text())
    labels = {f['start']: f['name'] for f in metadata['frames']}
    assert len(labels) == 18 and labels[0] == 'lex_spans'
    words = [int(w, 0) if isinstance(w, str) else w for w in pin['words']]
    expected = struct.pack('<%dI' % len(words), *words)
    assert hashlib.sha256(expected).hexdigest() == 'f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf'
    out = ['.text', '.p2align 2', '.globl _experiment_image', '_experiment_image:']
    for i, word in enumerate(words):
        if i*4 in labels:
            out += ['.globl _ir_'+labels[i*4], '_ir_'+labels[i*4]+':']
        if i == pin['codeWords']:
            out += ['.globl _experiment_code_end', '_experiment_code_end:']
        out.append('.long '+str(word))
    out += ['.globl _experiment_image_end', '_experiment_image_end:']
    (RAW / 'v2-pin.s').write_text('\n'.join(out)+'\n')
    previous = image.RAW
    image.RAW = RAW
    try:
        manifest, code, functions = instrument.load_generated('v2-pin')
        image.emit(manifest, code, functions, 'gap-v2-core', {})
    finally:
        image.RAW = previous
    run(['clang', '-c', RAW / 'gap-v2-core.s', '-o', RAW / 'v2-core-roundtrip.o'], 'v2-roundtrip')
    assert instrument.object_text(RAW / 'v2-core-roundtrip.o') == expected
    (RAW / 'v2-core-roundtrip.json').write_text(json.dumps(dict(imageSha256=hashlib.sha256(expected).hexdigest(), bytes=len(expected)))+'\n')


def native_frozen():
    """Diagnose the original arm-c / frozen-fragment source mismatch."""
    package = RAW / 'frozen-laser-source'
    package.mkdir(exist_ok=True)
    for name in ['package.json', 'lexer.lsr', 'scan.lsr', 'number.lsr']:
        shutil.copy2(ROOT / 'showcase/lexer/fragment' / name, package / name)
    shutil.copy2(ROOT / 'showcase/lexer/arm-c/laser/main.lsr', package / 'main.lsr')
    emitted = RAW / 'frozen-laser-emitted'
    run([ROOT / 'target/debug/laser', 'build', package, '--target', 'native', '--emitter', 'c', '--out', emitted], 'frozen-laser-emit')
    source = (emitted / 'main.c').read_text()
    ret, arguments = re.search(r'^static (\w+) f_lex_spans\(([^;]+)\);', source, re.M).groups()
    params = arguments.split(', ')
    ty = lambda i: params[i].split()[0]

    def field_type(name):
        body = source.split('struct '+name+' {\n')[1].split('};')[0]
        return next(l.strip().split()[0] for l in body.splitlines() if l.strip().endswith('*ptr;'))

    replacements = {'@VIEW@': ty(0), '@OUT@': ret, '@TOKEN@': field_type(ty(2)),
                    '@REFUSAL@': field_type(ty(4)), '@LEVEL@': field_type(ty(5)),
                    '@TOKEN_LIST@': ty(2), '@REFUSAL_LIST@': ty(4), '@LEVEL_LIST@': ty(5),
                    'ARM_LEX': 'arm_c_O3', 'ARM_NUMBER': 'arm_c_number_O3',
                    '#include "main.c"': '#include "frozen-laser-emitted/main.c"',
                    '{(uint8_t *)src, n}': '{(uint8_t *)src, n + 64}'}
    bridge = (ROOT / 'showcase/lexer/arm-c/bridge.c.in').read_text()
    for old, new in replacements.items():
        bridge = bridge.replace(old, new)
    (RAW / 'frozen-laser.c').write_text(bridge)
    build('frozen-laser')


def checked(name):
    binary = RAW / 'bins' / name
    assert json.loads((RAW / 'checked.json').read_text())[name] == digest(binary), name
    return binary


def verify(names):
    binaries = [RAW / 'bins' / 'arm-b'] + [RAW / 'bins' / n for n in names if n != 'arm-b']
    label = 'verify-' + '-'.join(names)
    script = ROOT / 'showcase/lexer/bench/same-spans.mjs'
    run(['node', script, *binaries], label+'-dev')
    run(['node', script, *binaries, '--input', CAT], label+'-cat')
    fixtures = sorted((ROOT / 'ladder/02-lexer/fixtures').rglob('*.exact'))
    assert len(fixtures) == 32
    run(['node', script, *binaries, *[arg for p in fixtures for arg in ['--input', p]]], label+'-golden-spans')
    for n in names:
        if n not in ('arm-b', 'arm-c-original'):
            run([RAW / 'bins' / n, '--goldens', ROOT / 'ladder/02-lexer/fixtures'], label+'-goldens-'+n)
    path = RAW / 'checked.json'
    checks = json.loads(path.read_text()) if path.exists() else {}
    checks.update({p.name: digest(p) for p in binaries})
    path.write_text(json.dumps(checks, indent=2)+'\n')
    stamp('span equality: '+', '.join(names))


def bench(names, session, label):
    names = list(names) if session % 2 else list(reversed(names))
    out = RAW / f'{label}-{session}.jsonl'
    assert not out.exists(), out
    run(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[checked(n) for n in names],
         '--input', CAT, '--rounds', '9', '--iters', '50', '--warmup', '5', '--unofficial',
         '--out', out], f'{label}-{session}')
    print(json.dumps(timing(out), indent=2), flush=True)


def timing(path):
    groups = {}
    for row in map(json.loads, path.read_text().splitlines()):
        assert 'error' not in row and row['official'] is False, row
        assert (row['bytes_consumed'], row['tokens'], row['refusals'], row['batch']) == (1451061, 259741, 0, 1)
        name = Path(row['binary']).name
        assert json.loads((RAW / 'checked.json').read_text())[name] == digest(Path(row['binary']))
        groups.setdefault(name, []).append(row['ns_median']/1e6)
    for xs in groups.values():
        assert len(xs) == 9
    c = statistics.median(groups['arm-c'])
    return {n: dict(ms=statistics.median(xs), low=min(xs), high=max(xs), ratio=statistics.median(xs)/c) for n, xs in groups.items()}


def count(name):
    binary = checked(name+'-count')
    with (RAW / f'gap-{name}-counts.txt').open('w') as out, (RAW / f'gap-{name}-counts.err').open('w') as err:
        subprocess.run([binary, '--counts', CAT], check=True, stdout=out, stderr=err)
    # The existing GAP summarizer's filename convention, not a receipt.
    shutil.copy2(binary, RAW / 'bins' / f'gap-{name}-count')
    previous = gap.RAW
    gap.RAW = RAW
    try:
        gap.summarize(name)
    finally:
        gap.RAW = previous


def cycles(names, session):
    path = RAW / f'cycles-{session}.jsonl'
    assert not path.exists(), path
    names = list(names) if session % 2 else list(reversed(names))
    with path.open('w') as out:
        for round_ in range(9):
            for n in names[round_ % len(names):] + names[:round_ % len(names)]:
                binary = checked(n)
                with (RAW / f'cycles-{session}-{round_}-{n}.err').open('w') as err:
                    p = subprocess.run([binary, '--cycles', CAT, '50'], check=True, stdout=subprocess.PIPE, stderr=err, text=True)
                row = json.loads(p.stdout)
                assert (row['tokens'], row['refusals'], row['consumed']) == (259741, 0, 1451061)
                assert row['cycles'] > 0 and row['instructions'] > 0
                row.update(name=n, binary=str(binary), executableSha256=digest(binary), round=round_, session=session, official=False)
                out.write(json.dumps(row)+'\n')
            out.flush()
    stamp('cycles session '+str(session)+' complete')


def manifest(names):
    base = str(RAW.relative_to(ROOT))
    rows = []
    for n in names:
        binary = checked(n)
        path = str(binary.relative_to(ROOT))
        out = f'{base}/studio-a-{n}.jsonl'
        # run.mjs truncates --out, so refuse to overwrite earlier evidence.
        command = f'test ! -e {out} || {{ echo "refusing to overwrite {out}" >&2; exit 1; }}\nnode showcase/lexer/bench/run.mjs {path} --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out {out}'
        rows.append(dict(name=n, binary=path, sha256=digest(binary), command=command))
    (RAW / 'binaries.json').write_text(json.dumps(rows, indent=2)+'\n')
    (RAW / 'SHA256SUMS').write_text(''.join(r['sha256']+'  '+r['binary']+'\n' for r in rows))
    header = '#!/bin/sh\nset -eu\n# Run from repository root on quiet Studio A.\n' + f'shasum -a 256 -c {base}/SHA256SUMS\n'
    (RAW / 'rerun.sh').write_text(header+'\n'.join(r['command'] for r in rows)+'\n')
    script = header
    for session, ns in [(1, names), (2, list(reversed(names)))]:
        bins = ' '.join(str(checked(n).relative_to(ROOT)) for n in ns)
        out = f'{base}/studio-a-interleaved-{session}.jsonl'
        script += f'test ! -e {out} || {{ echo "refusing to overwrite {out}" >&2; exit 1; }}\n'
        script += f'node showcase/lexer/bench/run.mjs {bins} --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out {out}\n'
    (RAW / 'rerun-interleaved.sh').write_text(script)


def summarize():
    result = dict(timing={}, counters={}, cycles={}, split={})
    for name in ['arm-c', 'control', 'v2', 'v2-inline', 'v2-core', 'frozen-laser']:
        counter = json.loads((RAW / f'gap-{name}-dynamic.json').read_text())
        assert counter['executableSha256'] == digest(checked(name+'-count'))
        assert not any(counter['external'].values())
        assert sum(counter['functions'].values()) == counter['instructions']
        result['counters'][name] = counter
    assert result['counters']['arm-c']['instructions'] == 64016356
    assert result['counters']['v2-core']['instructions'] == 216101350
    result['sourceControl'] = {s: timing(RAW / f'source-control-{s}.jsonl') for s in (1, 2)}
    for session in (1, 2):
        times = timing(RAW / f'final-{session}.jsonl')
        result['timing'][session] = times
        rows = list(map(json.loads, (RAW / f'cycles-{session}.jsonl').read_text().splitlines()))
        assert len(rows) == 45
        summaries = {}
        for name in ['arm-c', 'control', 'v2', 'v2-inline', 'v2-core']:
            xs = [r for r in rows if r['name'] == name]
            assert len(xs) == 9
            for r in xs:
                assert r['executableSha256'] == digest(checked(name))
                assert r['official'] is False
            cycles_ = statistics.median(r['cycles']/r['iterations'] for r in xs)
            instructions = statistics.median(r['instructions']/r['iterations'] for r in xs)
            core = result['counters'][name]['instructions']
            summaries[name] = dict(cycles=cycles_, processInstructions=instructions,
                                   ipc=core/cycles_, processExtra= instructions/core-1)
        result['cycles'][session] = summaries
        for label, values in [('elapsed', {n: t['ms'] for n, t in times.items()}),
                              ('cycles', {('proved-v2' if n == 'v2-core' else n): t['cycles'] for n, t in summaries.items()})]:
            c, f, v, d = (values[n] for n in ['arm-c', 'control', 'v2', 'proved-v2'])
            split = dict(shape=v/f, shapeSpeedup=f/v, compiler=d/v, route=f/c, total=d/c)
            assert abs(split['shape']*split['compiler']*split['route']-split['total']) < 1e-12
            result['split'][f'{label}-{session}'] = split
    (RAW / 'results.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(dict(split=result['split'], cycles=result['cycles']), indent=2))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['init', 'build', 'verify', 'bench', 'count', 'cycles', 'manifest', 'summary', 'native-frozen', 'stamp'])
    p.add_argument('names', nargs='*')
    p.add_argument('--archive', type=Path)
    p.add_argument('--corpus', type=Path)
    p.add_argument('--controls', type=Path)
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--label', default='timing')
    args = p.parse_args()
    if args.action == 'init':
        init(args.archive, args.corpus, args.controls)
    elif args.action == 'build':
        for name in args.names:
            build(name)
    elif args.action == 'verify':
        verify(args.names)
    elif args.action == 'bench':
        bench(args.names or ROWS, args.session, args.label)
    elif args.action == 'cycles':
        cycles(args.names, args.session)
    elif args.action == 'count':
        for name in args.names:
            count(name)
    elif args.action == 'manifest':
        manifest(args.names or ROWS)
    elif args.action == 'summary':
        summarize()
    elif args.action == 'native-frozen':
        native_frozen()
    else:
        stamp(' '.join(args.names))


if __name__ == '__main__':
    main()
