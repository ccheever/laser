#!/usr/bin/env python3
"""Bind the two checked sessions, branch accounting and guarded Studio A bundle.

@ref LLP 0002.003#36-benchmark-discipline — retain controls, hashes and all timing rows.
"""
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import re
import shlex
import shutil
import statistics

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
RAW = HERE.parent
NAMES = ['arm-c', 'parity-ranges', 'parity-ranges-trace-layout',
         'parity-ranges-trace-layout-align32', 'loop-global', 'loop-global-trace-layout',
         'loop-global-trace-layout-align32', 'd-s4v2', 'v2-copy', 'v2-copy-trace-layout',
         'v2-copy-trace-layout-align32']
CHAIN_NAMES = [n+'-chain' if n.endswith('-align32') else n for n in NAMES]
ALL_NAMES = list(dict.fromkeys(NAMES+CHAIN_NAMES))
BASES = {n: RAW / 'regstate/bins' / n for n in ['arm-c', 'parity-ranges', 'loop-global']}
BASES['d-s4v2'] = RAW / 'v2clang/bins/proved-v2'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, indent=2)
        stream.write('\n')


def binary(name):
    return BASES.get(name, HERE / 'bins' / name)


def guarded(names, output):
    output = HERE / output
    out = shlex.quote(str(output.relative_to(ROOT)))
    args = ['node', 'showcase/lexer/bench/run.mjs',
            *[str((HERE / 'bins' / n).relative_to(ROOT)) for n in names],
            '--input', 'showcase/lexer/bench/raw/dev-accepted.cat', '--rounds', '9',
            '--iters', '50', '--warmup', '5', '--out', str(output.relative_to(ROOT))]
    return f'test ! -e {out} && test ! -L {out} && '+shlex.join(args)


def main():
    checks = {}
    for path in HERE.glob('*-checked.json'):
        checks.update(json.loads(path.read_text()))
    for name in ALL_NAMES:
        assert checks[name] == sha(binary(name)), name
    manifests = [r for p in sorted(HERE.glob('*trace-layout*-images.json'))
                 for r in json.loads(p.read_text())]
    assert len(manifests) == 9 and len({r['name'] for r in manifests}) == 9
    sessions = {}
    for label in ['final-1', 'final-2', 'chain-1', 'chain-2']:
        data = [json.loads(line) for line in (HERE / (label+'.jsonl')).read_text().splitlines()]
        assert len(data) == 99
        groups = defaultdict(list)
        for row in data:
            assert 'error' not in row and row['official'] is False
            assert (row['bytes_consumed'], row['tokens'], row['refusals'], row['batch'], row['iters']) == (1451061, 259741, 0, 1, 50)
            name = 'd-s4v2' if Path(row['binary']).name == 'proved-v2' else Path(row['binary']).name
            assert Path(row['binary']) == binary(name)
            match = re.search(r'executableSha256[=:]([a-f0-9]{64})', row['audit_stderr'])
            assert match and match[1] == checks[name], (name, row['audit_stderr'])
            groups[name].append(row)
        names = CHAIN_NAMES if label.startswith('chain-') else NAMES
        expected = names if label.endswith('-1') else list(reversed(names))
        for i in range(9):
            actual = [Path(r['binary']).name for r in data[i*11:(i+1)*11]]
            rotated = expected[i:]+expected[:i]
            assert actual == [('proved-v2' if n == 'd-s4v2' else n) for n in rotated]
        result = {}
        for name, rows in groups.items():
            assert len(rows) == 9 and sorted(r['round'] for r in rows) == list(range(1, 10))
            values = [r['ns_median']/1e6 for r in rows]
            result[name] = dict(ms=statistics.median(values), minimum=min(values), maximum=max(values))
        for name in names:
            result[name]['toArmC'] = result[name]['ms']/result['arm-c']['ms']
        for image in manifests:
            name, base = image['name'], image['base']
            if name not in result:
                continue
            result[name]['toBase'] = result[name]['ms']/result[base]['ms']
            same_round = {r['round']: r['ns_median'] for r in groups[base]}
            result[name]['pairedToBase'] = statistics.median(r['ns_median']/same_round[r['round']] for r in groups[name])
            if '-align32' in name:
                result[name]['toLayout'] = result[name]['ms']/result[name.split('-align32')[0]]['ms']
        sessions[label] = result

    for image in manifests:
        assert image['sha256'] == checks[image['name']]
        assert image['sourceSha256'] == sha(HERE / (image['name']+'.s'))
        change = image['change']
        assert change['unresolvedEdgeWeights'] == 0
        fallthrough = 0
        for f in change['functions']:
            edges = {(e['source'], e['target']): e['visits'] for e in f['edges']}
            heads, order = set(f['chainHeads']), f['order']
            fallthrough += sum(edges.get((order[i-1], node), 0) for i, node in enumerate(order) if i and node in heads)
        assert fallthrough == 0, (image['name'], fallthrough)
        change['devFallthroughVisitsAcrossChainBoundaries'] = fallthrough
        change['alignedHeads'] = sum(len(f['chainHeads']) for f in change['functions']) if change['alignment'] else 0
    result = dict(sessions=sessions, accounting={r['name']: r['change'] for r in manifests}, timingRows=396)
    write(HERE / 'results.json', result)

    for name, source in BASES.items():
        destination = HERE / 'bins' / name
        assert not destination.is_symlink()
        if not destination.exists():
            shutil.copy2(source, destination)
        assert sha(destination) == checks[name]
    snapshot = HERE / 'pmu-experiments-source.py'
    with snapshot.open('x') as stream:
        stream.write((RAW / 'pmu/experiments.py').read_text())
    winners = []
    for image in manifests:
        gains = {label: 1-table[image['name']]['toBase'] for label, table in sessions.items() if image['name'] in table}
        if max(gains.values()) > 0.02:
            controls = ['arm-c', image['base']]
            if image['base'] == 'v2-copy':
                controls.insert(1, 'd-s4v2')
            winners.append(dict(name=image['name'], base=image['base'], gains=gains,
                sha256=image['sha256'], sourceSha256=image['sourceSha256'],
                timingCommand=guarded(controls+[image['name']], 'studio-a-'+image['name']+'.jsonl')))
    assert {n+'-trace-layout' for n in ['parity-ranges', 'loop-global', 'v2-copy']}.issubset({w['name'] for w in winners})
    write(HERE / 'winners.json', winners)
    write(HERE / 'binaries.json', [dict(name=n, sha256=checks[n], path=str((HERE/'bins'/n).relative_to(ROOT))) for n in ALL_NAMES])
    hashes = 'shasum -a 256 -c '+str((HERE/'SHA256SUMS').relative_to(ROOT))
    for filename, commands in [
        ('rerun-winners.sh', [w['timingCommand'] for w in winners]),
        ('rerun-interleaved.sh', [guarded(ALL_NAMES, 'studio-a-final-1.jsonl'),
                                 guarded(list(reversed(ALL_NAMES)), 'studio-a-final-2.jsonl')])]:
        guards = [command.split(' && node ', 1)[0]+' || exit 1' for command in commands]
        with (HERE/filename).open('x') as stream:
            stream.write('#!/bin/sh\nset -eu\n'+hashes+'\n'+'\n'.join(guards+commands)+'\n')
    pinned = [HERE/'bins'/n for n in ALL_NAMES]
    pinned += [p for n in ['v2-copy']+[r['name'] for r in manifests] for p in [HERE/(n+'.s'), HERE/(n+'.o')]]
    pinned += [HERE/n for n in ['summarize.py', 'pmu-experiments-source.py', 'winners.json', 'binaries.json',
                               'results.json', 'rerun-winners.sh', 'rerun-interleaved.sh',
                               'check_artifacts.py', 'source_checks.py']]
    pinned += [RAW/'pmu/experiments.py']
    pinned += [ROOT/'showcase/lexer/bench/raw/dev-accepted.cat',
               ROOT/'showcase/lexer/arm-d/image/s4v2/lexer-image.json',
               HERE/'original-pins.json', HERE/'experiments-original.py', HERE/'final-multiset-check.json']
    pinned += sorted(HERE.glob('*-checked.json'))+sorted(HERE.glob('*-images.json'))
    with (HERE/'SHA256SUMS').open('x') as stream:
        stream.writelines(sha(p)+'  '+str(p.relative_to(ROOT))+'\n' for p in pinned)
    for label, table in sessions.items():
        print(label)
        for name in table:
            r = table[name]
            print(name, f'{r["ms"]:.6f} [{r["minimum"]:.6f},{r["maximum"]:.6f}]',
                  f'c={r["toArmC"]:.6f}', f'base={r.get("toBase",1):.6f}',
                  f'paired={r.get("pairedToBase",1):.6f}', f'layout={r.get("toLayout",1):.6f}')
    print('PASS:',len(checks),'checked hashes;',396,'bound timing rows;',len(winners),'winners;',len(pinned),'pinned artifacts')


if __name__ == '__main__':
    main()
