#!/usr/bin/env python3
"""Reproduce separate shape images through the existing experimental pipelines.

@ref LLP 0002.003#118-s4-the-route — differential-check every shape before timing.
"""
import argparse
import hashlib
import json
import os
import shutil
import statistics
import subprocess

import image
import instrument
import optimize
import promote
import postopt
import splice

HERE, ROOT, RAW = image.HERE, image.ROOT, image.RAW
SHAPES = ['emit-flat', 'ident-table', 'inline', 'scan-locals', 'all', 'all-no-inline',
          'all-no-inline-range']
LAYERS = ['base', 'combined', 'postopt']
CONTROLS = ['arm-b', 'arm-c', 'arm-d-proved', 'combined', 'postopt', 'postopt-s1']
ENV = {**os.environ, 'RUSTFLAGS': '-C target-cpu=native', 'LEAN_NUM_THREADS': '1',
       'PYTHONDONTWRITEBYTECODE': '1'}


def command(args, name, cwd=ROOT, env=ENV):
    with (RAW / f'shape-{name}.log').open('w') as log:
        result = subprocess.run([str(a) for a in args], cwd=cwd, env=env,
                                stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        print((RAW / f'shape-{name}.log').read_text()[-6000:], flush=True)
        raise RuntimeError(f'{name}: exit {result.returncode}')
    print(f'{name}: PASS', flush=True)


def variants(shapes, layers=LAYERS):
    return [f'shape-{s}-{layer}' for s in shapes for layer in layers]


def load_shape(name, shape):
    manifest, code, positions = instrument.load_generated(name)
    data = json.loads((RAW / f'shape-{shape}-base.json').read_text())
    frames = {f['name']: f for f in data['frames']}
    fs = [{**frames[f['name']], **f} for f in positions]
    # Exported labels identify the function entry; the ingress belongs to root.
    assert fs[0]['name'] == 'lex_spans' and fs[0]['start'] == 0
    for f in fs:
        pc = f['start']
        while code[pc] != 'mov x0, #0x0':
            pc += 4
            assert pc < f['end'], f
        end = pc+4
        while code.get(end, '').startswith('str x0, [x6,'):
            end += 4
        f.update(zero_start=pc, zero_end=end)
    return manifest, code, fs, data


def build_binary(name, frame_bytes=25904):
    command(['cargo', 'build', '--release', '--manifest-path', HERE / 'Cargo.toml'],
            f'build-{name}', env={**ENV, 'EXPERIMENT_ASM': str(RAW / f'{name}.s'),
                                    'EXPERIMENT_FRAME_BYTES': str(frame_bytes)})
    shutil.copy2(HERE / 'target/release/arm-d-experiment', RAW / 'bins' / name)


def build(shapes, layers=LAYERS):
    for shape in shapes:
        base = f'shape-{shape}-base'
        m, code, fs, data = load_shape(base, shape)
        if 'base' in layers:
            build_binary(base, data['frameBytes'])
        if layers == ['base']:
            continue
        if 'combined' in layers:
            changes = optimize.prototype('combined', code, fs)
            image.emit(m, code, fs, f'shape-{shape}-combined', changes)
            build_binary(f'shape-{shape}-combined', data['frameBytes'])
        if 'postopt' not in layers:
            continue
        # The postopt control starts with wide/no-zero + six recipe passes,
        # then register promotion and twelve cleanup passes; no call filtering.
        changes = {}
        image.widehomes(code, fs, changes)
        image.nozero(code, fs, changes)
        cleaned = {pc: (changes[pc][0] if changes[pc] else '') if pc in changes else text
                   for pc, text in code.items()}
        for _ in range(6):
            optimize.forward(cleaned, fs)
            optimize.dead(cleaned)
            optimize.branch_layout(cleaned)
        changes, stats = promote.allocate(cleaned, fs)
        promoted = f'shape-{shape}-promote'
        image.emit(m, code, fs, promoted, changes)
        m2, code2, fs2 = instrument.load_generated(promoted)
        before = dict(code2)
        for _ in range(12):
            if not (optimize.forward(code2, fs2)+optimize.dead(code2)+optimize.branch_layout(code2)):
                break
        image.emit(m2, before, fs2, f'shape-{shape}-postopt',
                   {pc: ([text] if text else []) for pc, text in code2.items() if text != before[pc]})
        (RAW / f'shape-{shape}-promotion.json').write_text(json.dumps(stats, indent=2)+'\n')
        build_binary(f'shape-{shape}-postopt', data['frameBytes'])


def controls():
    m, code, fs = image.load_image()
    image.emit(m, code, fs, 'baseline', {})
    image.emit(m, code, fs, 'combined', optimize.prototype('combined', code, fs))
    promote.build('promote-cache')
    postopt.build()
    splice.splice('postopt-s1')
    for name in ['combined', 'postopt', 'postopt-s1']:
        build_binary(name)


def verify(names, label='verify'):
    bins = [RAW / 'bins' / n for n in names]
    command(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', RAW / 'bins/arm-b',
             *[b for b in bins if b.name != 'arm-b']], f'{label}-dev')
    command(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', RAW / 'bins/arm-b',
             *[b for b in bins if b.name != 'arm-b'], '--input',
             ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'], f'{label}-cat')
    fixtures = sorted((ROOT / 'ladder/02-lexer/fixtures').rglob('*.exact'))
    assert len(fixtures) == 32
    command(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', RAW / 'bins/arm-b',
             *[b for b in bins if b.name != 'arm-b'],
             *[arg for file in fixtures for arg in ['--input', file]]], f'{label}-golden-spans')
    for name, binary in zip(names, bins):
        if name not in ('arm-b', 'arm-c'):
            command([binary, '--goldens', ROOT / 'ladder/02-lexer/fixtures'], f'{label}-goldens-{name}')
    receipt = {n: hashlib.sha256((RAW / 'bins' / n).read_bytes()).hexdigest() for n in names}
    (RAW / f'shape-{label}-equal.json').write_text(json.dumps(receipt, indent=2)+'\n')


def bench(shapes, session, rounds, iters, layers=LAYERS, controls_=CONTROLS):
    names = controls_ + variants(shapes, layers)
    equal = json.loads((RAW / 'shape-verify-equal.json').read_text())
    for name in names:
        assert equal[name] == hashlib.sha256((RAW / 'bins' / name).read_bytes()).hexdigest(), name
    if session % 2 == 0:
        names.reverse()
    command(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[RAW / 'bins' / n for n in names],
             '--input', ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat', '--rounds', rounds,
             '--iters', iters, '--warmup', 5, '--unofficial',
             '--out', RAW / f'shape-timing-{session}.jsonl'], f'timing-{session}')


def counts(shapes):
    names = ['baseline', 'combined', 'postopt', 'postopt-s1'] + variants(shapes)
    for name in names:
        if name == 'baseline':
            m, code, fs = image.load_image()
            image.emit(m, code, fs, 'baseline', {})
        # Shape frames leave 16 bytes outside every compiler-owned slot.
        if name.startswith('shape-'):
            shape = next(s for s in sorted(SHAPES, key=len, reverse=True) if name.startswith(f'shape-{s}-'))
            frame = json.loads((RAW / f'shape-{shape}-base.json').read_text())['frameBytes']
        else:
            frame = 25904
        instrument.count_image(name)
        build_binary(f'{name}-count', frame)
        command([RAW / 'bins' / f'{name}-count', '--counts',
                 ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'], f'{name}-counts')
        shutil.copyfile(RAW / f'shape-{name}-counts.log', RAW / f'{name}-counts.txt')
        # stderr contains the image binding and counts; only stdout is data.
        text = (RAW / f'{name}-counts.txt').read_text()
        (RAW / f'{name}-counts.txt').write_text('\n'.join(l for l in text.splitlines()
            if len(l.split()) == 2 and all(w.isdigit() for w in l.split()))+'\n')
        instrument.summarize(name)
    verify([n+'-count' for n in names], 'counters')


def summarize(session):
    rows = [json.loads(l) for l in (RAW / f'shape-timing-{session}.jsonl').read_text().splitlines()]
    groups = {}
    for r in rows:
        assert r.get('official') is False and 'error' not in r, r
        assert (r['bytes_consumed'], r['tokens'], r['refusals']) == (1451061, 259741, 0)
        groups.setdefault(r['binary'].split('/')[-1], []).append(r['ns_median']/1e6)
    b = statistics.median(groups['arm-b'])
    for n, xs in groups.items():
        print(f'{n:30} {statistics.median(xs):.3f} {min(xs):.3f}–{max(xs):.3f} {statistics.median(xs)/b:.3f}x')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['export', 'build', 'controls', 'verify', 'bench', 'counts', 'summary'])
    p.add_argument('--shapes', nargs='+', choices=SHAPES, default=SHAPES)
    p.add_argument('--layers', nargs='+', choices=LAYERS, default=LAYERS)
    p.add_argument('--controls', nargs='+', choices=CONTROLS + ['arm-d-s4homes'], default=CONTROLS)
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--rounds', default='9')
    p.add_argument('--iters', default='50')
    args = p.parse_args()
    if args.action == 'export':
        command(['lake', 'env', 'lean', '--run', '../showcase/lexer/arm-d/experiments/ShapeRewrite.lean',
                 *args.shapes], 'export', ROOT / 'validator')
    elif args.action == 'build': build(args.shapes, args.layers)
    elif args.action == 'controls': controls()
    elif args.action == 'verify': verify(args.controls + variants(args.shapes, args.layers))
    elif args.action == 'bench': bench(args.shapes, args.session, args.rounds, args.iters,
                                       args.layers, args.controls)
    elif args.action == 'counts': counts(args.shapes)
    else: summarize(args.session)
