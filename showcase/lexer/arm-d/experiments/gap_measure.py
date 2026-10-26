#!/usr/bin/env python3
"""Interleaved measurements; only verified uninstrumented binaries are timed.

@ref LLP 0002.003#36-benchmark-discipline — use dev, goldens, controls and rotated rounds.
"""
import argparse
import hashlib
import json
import subprocess
from datetime import datetime, timezone

import gap_count as g
import instrument
import shape

TIMED = ['arm-b', 'arm-c', 'arm-d-proved', 'shape-all-postopt', 'vector-c-scalar',
         'gap-arm-c', 'gap-walker', 'gap-all-postopt', 'gap-O1', 'gap-noinline']
CORE = ['arm-c', 'walker', 'baseline', 'all-postopt', 'O1', 'noinline']
CAT = g.ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'


def verified():
    return json.loads((g.RAW / 'shape-gap-final-equal.json').read_text())


def binding(name):
    binary = g.RAW / 'bins' / name
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    if name != 'arm-b':
        assert verified()[name] == digest, name
    return binary, digest


def bench(session):
    names = TIMED if session % 2 else list(reversed(TIMED))
    bins = [binding(n)[0] for n in names]
    g.stamp(f'timing session {session} start')
    g.run(['node', g.ROOT / 'showcase/lexer/bench/run.mjs', *bins, '--input', CAT,
           '--rounds', '9', '--iters', '50', '--warmup', '5', '--unofficial',
           '--out', g.RAW / f'gap-timing-{session}.jsonl'], f'timing-{session}')
    g.stamp(f'timing session {session} end')


def cycles(session):
    path = g.RAW / f'gap-cycles-{session}.jsonl'
    assert not path.exists(), 'keep the prior session rather than overwriting it'
    names = CORE if session % 2 else list(reversed(CORE))
    g.stamp(f'cycles session {session} start')
    with path.open('w') as out:
        for round_ in range(9):
            order = names[round_ % len(names):] + names[:round_ % len(names)]
            for name in order:
                binary, digest = binding('gap-'+name)
                begin = datetime.now(timezone.utc).isoformat(timespec='seconds')
                with (g.RAW / f'gap-cycles-{session}-{round_}-{name}.err').open('w') as err:
                    result = subprocess.run([binary, '--cycles', CAT, '50'], check=True,
                                            capture_output=False, stdout=subprocess.PIPE, stderr=err, text=True)
                row = json.loads(result.stdout)
                assert (row['tokens'], row['refusals'], row['consumed']) == (259741, 0, 1451061)
                assert row['cycles'] > 0 and row['instructions'] > 0
                row.update(binary=str(binary), executableSha256=digest, round=round_,
                           session=session, official=False, start_utc=begin,
                           end_utc=datetime.now(timezone.utc).isoformat(timespec='seconds'))
                out.write(json.dumps(row)+'\n')
                out.flush()
            print(f'cycles session {session} round {round_+1}/9', flush=True)
    g.stamp(f'cycles session {session} end')


def ablations(session):
    names = ['arm-b', 'gap-arm-c', 'gap-all-postopt', 'gap-copies', 'gap-newline']
    for variant in ('copies', 'newline'):
        equal = json.loads((g.RAW / f'shape-gap-{variant}-equal.json').read_text())
        binary = g.RAW / 'bins' / ('gap-'+variant)
        assert equal[binary.name] == hashlib.sha256(binary.read_bytes()).hexdigest()
    if session % 2 == 0:
        names.reverse()
    g.stamp(f'ablation session {session} start')
    g.run(['node', g.ROOT / 'showcase/lexer/bench/run.mjs',
           *[g.RAW / 'bins' / n for n in names], '--input', CAT,
           '--rounds', '9', '--iters', '50', '--warmup', '5', '--unofficial',
           '--out', g.RAW / f'gap-ablation-timing-{session}.jsonl'], f'ablation-timing-{session}')
    names = [n for n in names if n != 'arm-b']
    with (g.RAW / f'gap-ablation-cycles-{session}.jsonl').open('w') as out:
        for round_ in range(9):
            for name in names[round_ % len(names):] + names[:round_ % len(names)]:
                binary = g.RAW / 'bins' / name
                with (g.RAW / f'gap-ablation-cycles-{session}-{round_}-{name}.err').open('w') as err:
                    result = subprocess.run([binary, '--cycles', CAT, '50'], check=True,
                                            stdout=subprocess.PIPE, stderr=err, text=True)
                row = json.loads(result.stdout)
                assert (row['tokens'], row['refusals'], row['consumed']) == (259741, 0, 1451061)
                row.update(binary=str(binary), round=round_, session=session, official=False,
                           executableSha256=hashlib.sha256(binary.read_bytes()).hexdigest())
                out.write(json.dumps(row)+'\n')
            out.flush()
    g.stamp(f'ablation session {session} end')


def verify():
    names = ['arm-c', 'arm-d-proved', 'shape-all-postopt', 'vector-c-scalar'] + [
        'gap-'+n+s for n in CORE for s in ('', '-count')]
    shape.verify(names, 'gap-final')
    g.stamp('all counter and timing images span-equal on dev, accepted cat, goldens')


def counts():
    for name in CORE:
        with (g.RAW / f'gap-{name}-counts.txt').open('w') as out, (
                g.RAW / f'gap-{name}-counts.err').open('w') as err:
            subprocess.run([binding('gap-'+name+'-count')[0], '--counts', CAT],
                           check=True, stdout=out, stderr=err)
        g.summarize(name)
    for name, expected in [('baseline', 650328387), ('all-postopt', 145935366)]:
        actual = json.loads((g.RAW / f'gap-{name}-dynamic.json').read_text())
        assert actual['instructions'] == expected
        old = 'baseline' if name == 'baseline' else 'shape-all-postopt'
        previous = json.loads((g.RAW / f'{old}-dynamic.json').read_text())
        for f in previous['functions']:
            assert actual['functions']['_ir_'+f['function']] == f['instructions']
    blocks = json.loads((g.RAW / 'gap-arm-c-blocks.json').read_text())
    assert sum(len(b['instructions']) for b in blocks if b['function'] == '_arm_c_O3'
               or b['function'].startswith('_f_')) == 3474
    original = next((g.ROOT / 'showcase/lexer/arm-c/target/release/build').glob('*/out/arm-c-O3.o'))
    for name, obj in [('arm-c', original), ('walker', g.RAW / 'vector-c-scalar.o')]:
        assert instrument.object_text(obj) == instrument.object_text(g.RAW / f'gap-{name}.o')
    g.stamp('original SHAPE baseline and all-postopt counts reproduced exactly')


def verify_ablations():
    for name in ('copies', 'newline'):
        shape.verify(['gap-all-postopt', 'gap-'+name, 'gap-'+name+'-count'], 'gap-'+name)
    g.stamp('both ablation/counter pairs span-equal on dev, accepted cat, goldens')


def count_ablations():
    for name in ('copies', 'newline'):
        binary = g.RAW / 'bins' / ('gap-'+name+'-count')
        receipt = json.loads((g.RAW / f'shape-gap-{name}-equal.json').read_text())
        assert receipt[binary.name] == hashlib.sha256(binary.read_bytes()).hexdigest()
        with (g.RAW / f'gap-{name}-counts.txt').open('w') as out, (
                g.RAW / f'gap-{name}-counts.err').open('w') as err:
            subprocess.run([binary, '--counts', CAT], stdout=out, stderr=err, check=True)
        g.summarize(name)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['verify', 'counts', 'bench', 'cycles', 'ablations',
                                         'verify-ablations', 'count-ablations'])
    parser.add_argument('--session', type=int, default=1)
    args = parser.parse_args()
    if args.action in ('bench', 'cycles', 'ablations'):
        {'bench': bench, 'cycles': cycles, 'ablations': ablations}[args.action](args.session)
    else:
        {'verify': verify, 'counts': counts, 'verify-ablations': verify_ablations,
         'count-ablations': count_ablations}[args.action]()
