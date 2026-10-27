#!/usr/bin/env python3
"""Build, check, count and time unproved cumulative scalar parity experiments.

@ref LLP 0002.003#118-s4-the-route — measure lowering changes before buying proofs.
No frozen program, accepted image, Lean source or default build is changed.
"""
import argparse
from contextlib import contextmanager
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess

import gap_analyze
import gap_count as g
import image
import instrument
import shape

HERE, ROOT, OLD = image.HERE, image.ROOT, image.RAW
RAW = OLD / 'parity'
CAT = ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'
STEPS = ['base', 'routing', 'newline', 'addresses', 'state', 'flags', 'immediates']


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def stamp(label):
    line = datetime.now(timezone.utc).isoformat(timespec='seconds')+' '+label
    with (RAW / 'milestones.txt').open('a') as out:
        out.write(line+'\n')
    print(line, flush=True)


def run(args, label, env=None):
    args = list(map(str, args))
    with (RAW / 'commands.txt').open('a') as out:
        out.write(repr(args)+'\n')
    with (RAW / (label+'.log')).open('w') as out:
        result = subprocess.run(args, cwd=ROOT, env=env, stdout=out, stderr=subprocess.STDOUT)
    if result.returncode:
        print((RAW / (label+'.log')).read_text()[-6000:])
        raise RuntimeError(f'{label}: exit {result.returncode}')
    print(label+': PASS', flush=True)


@contextmanager
def raw_at(path):
    previous = image.RAW, g.RAW, shape.RAW
    image.RAW = g.RAW = shape.RAW = path
    try:
        yield
    finally:
        image.RAW, g.RAW, shape.RAW = previous


def init():
    (RAW / 'bins').mkdir(parents=True, exist_ok=True)
    for src, dst in [('arm-b', 'arm-b'), ('gap-arm-c', 'arm-c'),
                     ('gap-all-postopt', 'base'), ('gap-all-postopt-count', 'base-count'),
                     ('gap-arm-c-count', 'arm-c-count')]:
        shutil.copy2(OLD / 'bins' / src, RAW / 'bins' / dst)
    for name, old in [('base', 'all-postopt'), ('arm-c', 'arm-c')]:
        for suffix in ('.s', '-blocks.json', '-counts.txt', '-counts.err', '-dynamic.json'):
            shutil.copy2(OLD / f'gap-{old}{suffix}', RAW / f'gap-{name}{suffix}')
    (RAW / 'inputs.json').write_text(json.dumps({
        'inputSha256': digest(CAT), 'inputBytes': CAT.stat().st_size,
        'sourceAssemblySha256': digest(OLD / 'shape-all-postopt.s'),
        'head': subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(),
    }, indent=2)+'\n')


def build(name):
    with raw_at(RAW):
        blocks = g.instrument(name)
    deps = HERE / 'target/release/deps'
    common = next(deps.glob('liblexer_common-*.rlib'))
    if not (RAW / 'usage.o').exists():
        run(['clang', '-O3', '-Wall', '-Wextra', '-Werror', '-c', HERE / 'gap_usage.c',
             '-o', RAW / 'usage.o'], 'usage')
    for counter in (False, True):
        suffix = '-count' if counter else ''
        obj = RAW / f'gap-{name}{suffix}.o'
        run(['clang', '-c', RAW / f'gap-{name}{suffix}.s', '-o', obj], name+suffix+'-assemble')
        args = ['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
                '--extern', f'lexer_common={common}', '-L', f'dependency={deps}',
                '-C', f'link-arg={obj}', '-C', f'link-arg={RAW / "usage.o"}',
                '-C', 'link-arg=-lm', '--cfg', 'gap_private', HERE / 'gap_driver.rs',
                '-o', RAW / 'bins' / (name+suffix)]
        if counter:
            args += ['--cfg', 'gap_counts']
        run(args, name+suffix+'-rustc', {**os.environ, 'GAP_BLOCKS': str(blocks)})


def verify(names):
    with raw_at(RAW):
        shape.verify(names, 'parity-'+'-'.join(names))
    path = RAW / 'checked.json'
    checks = json.loads(path.read_text()) if path.exists() else {}
    checks.update({n: digest(RAW / 'bins' / n) for n in names})
    path.write_text(json.dumps(checks, indent=2)+'\n')
    stamp('span equality: '+', '.join(names))


def checked(name):
    binary = RAW / 'bins' / name
    assert json.loads((RAW / 'checked.json').read_text())[name] == digest(binary), name
    return binary


def count(name):
    with (RAW / f'gap-{name}-counts.txt').open('w') as out, (
            RAW / f'gap-{name}-counts.err').open('w') as err:
        subprocess.run([checked(name+'-count'), '--counts', CAT], check=True, stdout=out, stderr=err)
    # gap_count's summaries bind the instrumented executable by this filename.
    shutil.copy2(checked(name+'-count'), RAW / 'bins' / f'gap-{name}-count')
    with raw_at(RAW):
        g.summarize(name)


def bench(names, session, label='timing'):
    names = list(names)
    if session % 2 == 0:
        names.reverse()
    out = RAW / f'{label}-{session}.jsonl'
    assert not out.exists(), out
    stamp(f'{label} session {session} start')
    run(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[checked(n) for n in names],
         '--input', CAT, '--rounds', '9', '--iters', '50', '--warmup', '5',
         '--unofficial', '--out', out], f'{label}-{session}')
    stamp(f'{label} session {session} end')
    summary(out)


def summary(path):
    groups = {}
    for row in map(json.loads, path.read_text().splitlines()):
        assert 'error' not in row and row['official'] is False, row
        assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
        groups.setdefault(Path(row['binary']).name, []).append(row['ns_median']/1e6)
    baseline = statistics.median(groups['arm-c'])
    for name, xs in groups.items():
        assert len(xs) == 9
        print(f'{name:16} {statistics.median(xs):.4f} [{min(xs):.4f}–{max(xs):.4f}] '
              f'{statistics.median(xs)/baseline:.4f}x')


def cycles(names, session):
    path = RAW / f'cycles-{session}.jsonl'
    assert not path.exists(), path
    names = list(names)
    if session % 2 == 0:
        names.reverse()
    stamp(f'cycles session {session} start')
    with path.open('w') as out:
        for round_ in range(9):
            for name in names[round_ % len(names):]+names[:round_ % len(names)]:
                binary = checked(name)
                with (RAW / f'cycles-{session}-{round_}-{name}.err').open('w') as err:
                    result = subprocess.run([binary, '--cycles', CAT, '50'], check=True,
                                            stdout=subprocess.PIPE, stderr=err, text=True)
                row = json.loads(result.stdout)
                assert (row['tokens'], row['refusals'], row['consumed']) == (259741, 0, 1451061)
                assert row['cycles'] > 0 and row['instructions'] > 0
                row.update(name=name, binary=str(binary), executableSha256=digest(binary),
                           round=round_, session=session, official=False)
                out.write(json.dumps(row)+'\n')
            out.flush()
    stamp(f'cycles session {session} end')


def attribution(name):
    # Reuse GAP's exact category and address-slice functions. Its classifier
    # recognizes private images by name; replace only that classification bit.
    original = gap_analyze.category
    gap_analyze.category = lambda text, private_frame=False: original(text, name != 'arm-c')
    try:
        with raw_at(RAW):
            result = gap_analyze.classify(name)
            addresses = gap_analyze.local_address_slice(name)
        total = result['total']
        total['arithmetic'] -= addresses['instructions']
        total['address_arithmetic'] = addresses['instructions']
        result['address_slice'] = addresses
        (RAW / (name+'-attribution.json')).write_text(json.dumps(result, indent=2)+'\n')
        print(name, total)
    finally:
        gap_analyze.category = original


def manifest(names):
    rows = []
    for name in names:
        binary = checked(name)
        command = ('node showcase/lexer/bench/run.mjs '+str(binary.relative_to(ROOT))+
                   (' '+str(checked('arm-c').relative_to(ROOT)) if name != 'arm-c' else '')+
                   ' --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50'
                   ' --warmup 5 --out showcase/lexer/arm-d/experiments/raw/parity/studio-a-'+name+'.jsonl')
        rows.append(dict(name=name, binary=str(binary.relative_to(ROOT)), sha256=digest(binary),
                         command=command))
    (RAW / 'binaries.json').write_text(json.dumps(rows, indent=2)+'\n')
    (RAW / 'SHA256SUMS').write_text(''.join(r['sha256']+'  '+r['binary']+'\n' for r in rows))
    (RAW / 'rerun.sh').write_text('#!/bin/sh\nset -eu\n'+
        '# Run from the repository root on quiet Studio A. No --unofficial flag.\n'+
        'shasum -a 256 -c showcase/lexer/arm-d/experiments/raw/parity/SHA256SUMS\n'+
        '\n'.join(r['command'] for r in rows)+'\n')
    bins = ' '.join(r['binary'] for r in rows)
    reverse = ' '.join(r['binary'] for r in reversed(rows))
    harness = 'node showcase/lexer/bench/run.mjs '
    options = (' --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out '
               'showcase/lexer/arm-d/experiments/raw/parity/')
    (RAW / 'rerun-interleaved.sh').write_text('#!/bin/sh\nset -eu\n'+
        'shasum -a 256 -c showcase/lexer/arm-d/experiments/raw/parity/SHA256SUMS\n'+
        harness+bins+options+'studio-a-table-1.jsonl\n'+
        harness+reverse+options+'studio-a-table-2.jsonl\n')


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['init', 'build', 'verify', 'count', 'bench', 'cycles', 'summary',
                                     'attribution', 'manifest', 'stamp'])
    p.add_argument('names', nargs='*')
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--label', default='timing')
    a = p.parse_args()
    if a.action == 'init': init()
    elif a.action == 'verify': verify(a.names)
    elif a.action == 'bench': bench(a.names, a.session, a.label)
    elif a.action == 'cycles': cycles(a.names, a.session)
    elif a.action == 'manifest': manifest(a.names)
    elif a.action == 'stamp': stamp(' '.join(a.names))
    else:
        for n in a.names:
            {'build': build, 'count': count, 'summary': lambda n: summary(RAW / n),
             'attribution': attribution}[a.action](n)
