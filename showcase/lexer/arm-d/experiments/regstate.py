#!/usr/bin/env python3
"""Opt-in, unproved register-state experiment; all products live in raw/regstate.

@ref LLP 0002.003#118-s4-the-route — measure before allocating proof work.
"""
import argparse
import json
import shutil

import image
import parity

SOURCE = parity.RAW
RAW = parity.OLD / 'regstate'
BASES = ['loop-global', 'parity-ranges']


def configure():
    parity.RAW = RAW


def init():
    (RAW / 'bins').mkdir(parents=True, exist_ok=True)
    for name, directory in [('arm-c', SOURCE), ('loop-global', SOURCE),
                            ('parity-ranges', parity.OLD / 'v2promo')]:
        for suffix in ['', '-count']:
            shutil.copy2(directory / 'bins' / (name+suffix), RAW / 'bins' / (name+suffix))
        for suffix in ['.s', '-blocks.json', '-counts.txt', '-counts.err', '-dynamic.json']:
            shutil.copy2(directory / ('gap-'+name+suffix), RAW / ('gap-'+name+suffix))
    shutil.copy2(SOURCE / 'bins/arm-b', RAW / 'bins/arm-b')
    (RAW / 'inputs.json').write_text(json.dumps(dict(
        start='2026-10-27T15:13:19Z', deadline='2026-10-27T19:13:19Z',
        inputSha256=parity.digest(parity.CAT), inputBytes=parity.CAT.stat().st_size,
        bases={n: parity.digest(RAW / 'bins' / n) for n in BASES}), indent=2)+'\n')
    parity.stamp('start recorded by date -u: 2026-10-27T15:13:19Z')


def manifest(names):
    parity.manifest(names)
    for filename in ['binaries.json', 'SHA256SUMS', 'rerun.sh', 'rerun-interleaved.sh']:
        p = RAW / filename
        p.write_text(p.read_text().replace('/raw/parity/', '/raw/regstate/'))
    rows = json.loads((RAW / 'binaries.json').read_text())
    for row in rows:
        if row['name'] != 'loop-global':
            row['command'] = row['command'].replace(' --input ',
                ' showcase/lexer/arm-d/experiments/raw/regstate/bins/loop-global --input ', 1)
    (RAW / 'binaries.json').write_text(json.dumps(rows, indent=2)+'\n')
    (RAW / 'rerun.sh').write_text('#!/bin/sh\nset -eu\n'+
        'shasum -a 256 -c showcase/lexer/arm-d/experiments/raw/regstate/SHA256SUMS\n'+
        '\n'.join(row['command'] for row in rows)+'\n')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['init', 'state', 'locals', 'buffers', 'chains', 'flex', 'scavenge', 'addresses', 'predicates', 'casefold', 'schedule',
        'build', 'verify', 'count', 'bench', 'cycles', 'attribution', 'manifest', 'stamp'])
    p.add_argument('names', nargs='*')
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--label', default='table')
    a = p.parse_args()
    configure()
    if a.action == 'init': init()
    elif a.action == 'verify': parity.verify(a.names)
    elif a.action == 'bench': parity.bench(a.names, a.session, a.label)
    elif a.action == 'cycles': parity.cycles(a.names, a.session)
    elif a.action == 'manifest': manifest(a.names)
    elif a.action == 'stamp': parity.stamp(' '.join(a.names))
    elif a.action in ['addresses', 'predicates', 'casefold', 'schedule']:
        import regstate_chains
        if a.action == 'casefold': regstate_chains.predicates(*a.names, hybrid=True)
        else: getattr(regstate_chains, 'build' if a.action == 'addresses' else a.action)(*a.names)
    elif a.action in ['state', 'locals', 'buffers', 'chains', 'flex', 'scavenge']:
        import regstate_alloc
        getattr(regstate_alloc, a.action)(*a.names)
    else:
        for name in a.names:
            getattr(parity, a.action)(name)


if __name__ == '__main__':
    main()
