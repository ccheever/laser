#!/usr/bin/env python3
"""Screen ordinary promotion independently of the deferred branch-layout pass.

@ref LLP 0002.003.001#72-promotion-and-inlining-on-v2-and-the-table-free-control — reuse the fixed allocator and canonical pool; no search.
@ref LLP 0002.003#36-benchmark-discipline — compare every ordinary/counter binary before two reversed interleaved sessions.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import shutil
import statistics
import sys

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = PACKAGE / 'raw/promote'
SOURCE = ROOT / 'validator-inline/raw/inline'
SPEC = importlib.util.spec_from_file_location('inline_screen', ROOT / 'validator-inline/screen.py')
common = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(common)
common.RAW = common.image.RAW = common.shape.RAW = RAW
NAMES = ['inline', 'promotion-only', 'promotion-clean', 'promotion-layout']
PIN = '891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c'


def prepare():
    RAW.mkdir(parents=True, exist_ok=True)
    assert common.digest(SOURCE / 'inline.bin') == PIN
    for suffix in ('.s', '.json'):
        shutil.copy2(SOURCE / ('inline'+suffix), RAW / ('inline'+suffix))
    m, code, functions = common.load('inline')
    changes, stats = common.promote.allocate(code, functions)
    common.image.emit(m, code, functions, 'promotion-only', changes)
    common.write('promotion-only.json', common.metadata('inline'))
    common.write('allocation.json', stats)
    m2, allocated, fs2 = common.instrument.load_generated('promotion-only')
    for name, layout in [('promotion-clean', False), ('promotion-layout', True)]:
        cleaned = dict(allocated)
        passes = []
        for iteration in range(12):
            forward = common.optimize.forward(cleaned, fs2)
            dead = common.optimize.dead(cleaned)
            branches = common.optimize.branch_layout(cleaned) if layout else 0
            passes.append(dict(iteration=iteration, forward=forward, dead=dead, branch_layout=branches))
            if not (forward+dead+branches):
                break
        common.image.emit(m2, allocated, fs2, name,
            {pc: ([text] if text else []) for pc, text in cleaned.items() if text != allocated[pc]})
        common.write(name+'.json', common.metadata('inline'))
        common.write(name+'-passes.json', passes)
    common.stamp('M0 PREPARED: fixed promotion and two cleanup variants')


def build():
    common.build(NAMES)
    assert common.digest(RAW / 'inline.bin') == PIN
    # This diagnostic must reproduce the existing preview byte for byte.
    assert (RAW / 'promotion-layout.bin').read_bytes() == (SOURCE / 'inline-promoted.bin').read_bytes()
    common.write('reproduction.json', dict(inlineSha256=PIN,
        previewSha256=common.digest(RAW / 'promotion-layout.bin'), previewExact=True))


def verify():
    common.verify([v for n in NAMES for v in (n, n+'-count')])


def count():
    common.count(NAMES)


def bench(session):
    common.bench(NAMES, session)


def summary():
    result = dict(inputSha256=common.digest(common.CAT), sessions=[], images={})
    for session in (1, 2):
        groups = {}
        rows = [json.loads(line) for line in (RAW / f'timing-{session}.jsonl').read_text().splitlines()]
        for row in rows:
            assert row['official'] is False and 'error' not in row
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            name = Path(row['binary']).name
            common.checked(name)
            groups.setdefault(name, []).append(row['ns_median']/1e6)
        times = {n: dict(medianMs=statistics.median(xs), minMs=min(xs), maxMs=max(xs), rows=len(xs))
                 for n, xs in groups.items()}
        assert set(times) == set(NAMES) and all(t['rows'] == 9 for t in times.values())
        reductions = {n: 1-times[n]['medianMs']/times['inline']['medianMs'] for n in NAMES}
        result['sessions'].append(dict(session=session, rows=len(rows), times=times,
            elapsedReduction=reductions, cleanupReduction=1-times['promotion-clean']['medianMs']/times['promotion-only']['medianMs'],
            layoutReduction=1-times['promotion-layout']['medianMs']/times['promotion-clean']['medianMs']))
    result['go'] = all(s['elapsedReduction']['promotion-clean'] >= .10 for s in result['sessions'])
    for name in NAMES:
        result['images'][name] = dict(image=common.metadata(name+'-image'),
            dynamic=common.metadata(name+'-dynamic'), binarySha256=common.digest(common.checked(name)))
    common.write('results.json', result)
    print(json.dumps(result, indent=2))
    common.stamp('M0 '+('GO' if result['go'] else 'NO-GO'))


def manifest():
    common.manifest(NAMES)
    # Include counters in the transferable evidence without timing them.
    paths = [RAW / 'bins' / (n+'-count') for n in NAMES]
    with (RAW / 'SHA256SUMS').open('a') as out:
        for path in paths:
            out.write(common.digest(path)+'  '+str(path.relative_to(RAW))+'\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['prepare', 'build', 'verify', 'count', 'bench', 'summary', 'manifest'])
    parser.add_argument('--session', type=int, choices=[1, 2], default=1)
    args = parser.parse_args()
    bench(args.session) if args.action == 'bench' else globals()[args.action]()
