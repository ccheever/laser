#!/usr/bin/env python3
"""Reconcile parity measurements and emit report tables under ignored raw/parity.

@ref LLP 0002.003#36-benchmark-discipline — retain bindings, counts and noisy sessions.
"""
import collections
import json
from pathlib import Path
import re
import statistics

import gap_analyze
import parity

NAMES = ['arm-c', 'base', 'routing', 'newline', 'addresses', 'state', 'flags',
         'immediates', 'loop-cache', 'global', 'global-cache', 'loop-global', 'scheduled']
P = parity.RAW


def write_json(name, value):
    (P / name).write_text(json.dumps(value, indent=2)+'\n')


def timings(label):
    result = {}
    for session in (1, 2):
        path = P / f'{label}-{session}.jsonl'
        groups = collections.defaultdict(list)
        for r in map(json.loads, path.read_text().splitlines()):
            assert 'error' not in r and r['official'] is False
            assert (r['bytes_consumed'], r['tokens'], r['refusals']) == (1451061, 259741, 0)
            assert r['batch'] == 1
            name = Path(r['binary']).name
            binding = parity.digest(parity.checked(name))
            assert binding in r['audit_stderr'], name
            groups[name].append(r['ns_median']/1e6)
        assert all(len(xs) == 9 for xs in groups.values())
        arm_c = statistics.median(groups['arm-c'])
        result[str(session)] = {name: dict(ms=statistics.median(xs), minimum=min(xs), maximum=max(xs),
                                           ratio=statistics.median(xs)/arm_c) for name, xs in groups.items()}
    return result


def private_roles(name):
    frames = json.loads((parity.OLD / 'shape-all-base.json').read_text())['frames']
    roles = {}
    for f in frames:
        for h in f['homes']:
            roles[h['offset']] = ('inout_pointer_home' if h['indirect'] else
                                  'assigned_register_home' if h['reg'] is not None else 'other_local_home')
        for off in f['temporaries']:
            roles[off] = 'evaluation_slot'
        for off in range(f['frame']+8*len(f['homes']), min(f['results'] or f['temporaries']), 8):
            roles[off] = 'buffer_descriptor'
        for off in [*f['results'], f['link']]:
            roles[off] = 'result_link'
    total = collections.Counter()
    functions = collections.defaultdict(collections.Counter)
    with parity.raw_at(P):
        blocks = gap_analyze.load(name)
    for b in blocks:
        for ins in b['instructions']:
            text = gap_analyze.normalized(ins['text'])
            match = re.search(r'\[x6(?:, #(0x[0-9a-f]+|\d+))?\]', text)
            if match and text.startswith(('ldr', 'str')):
                off = int(match[1] or '0', 0)
                role = roles.get(off, 'host_save' if off < 80 else 'other')
                total[role] += b['visits']
                functions[b['function']][role] += b['visits']
    assert sum(total.values()) == json.loads((P / (name+'-attribution.json')).read_text())['total']['private_memory']
    result = dict(total=dict(total), functions=dict(functions))
    write_json(name+'-private-roles.json', result)
    return result


def cycles(counts):
    result = {}
    for session in (1, 2):
        groups = collections.defaultdict(list)
        for r in map(json.loads, (P / f'cycles-{session}.jsonl').read_text().splitlines()):
            assert r['official'] is False and r['iterations'] == 50
            assert r['executableSha256'] == parity.digest(parity.checked(r['name']))
            assert (r['consumed'], r['tokens'], r['refusals']) == (1451061, 259741, 0)
            groups[r['name']].append(r)
        result[str(session)] = {}
        for name, rows in groups.items():
            assert len(rows) == 9
            software = counts[name]['instructions']
            result[str(session)][name] = dict(
                cycles=statistics.median(r['cycles']/50 for r in rows),
                processInstructions=statistics.median(r['instructions']/50 for r in rows),
                ipc=statistics.median(software/(r['cycles']/50) for r in rows),
                instructionExcess=statistics.median(r['instructions']/50/software-1 for r in rows))
    return result


def main():
    counts = {}
    for name in NAMES:
        counts[name] = json.loads((P / f'gap-{name}-dynamic.json').read_text())
        assert sum(counts[name]['functions'].values()) == counts[name]['instructions']
        assert not any(counts[name]['external'].values())
        assert counts[name]['executableSha256'] == parity.digest(parity.checked(name+'-count'))
    table = timings('table')
    timing_families = {label: timings(label) for label in ['m1', 'm2', 'final', 'table']}
    results = dict(counts=counts, timing=table, earlierTiming=timing_families, cycles=cycles(counts))
    lines = ['| Step / binary | Core instructions | Instructions/byte | Session 1 ms [range] | /c | Session 2 ms [range] | /c |',
             '|---|---:|---:|---:|---:|---:|---:|']
    for name in NAMES:
        c = counts[name]
        cells = []
        for session in ('1', '2'):
            t = table[session][name]
            cells += [f'{t["ms"]:.3f} [{t["minimum"]:.3f}–{t["maximum"]:.3f}]', f'{t["ratio"]:.3f}×']
        lines.append(f'| {name} | {c["instructions"]:,} | {c["per_byte"]:.4f} | '+ ' | '.join(cells)+' |')
    (P / 'table.md').write_text('\n'.join(lines)+'\n')
    for name in ['loop-cache', 'loop-global', 'arm-c']:
        parity.attribution(name)
    classes = {n: json.loads((P / (n+'-attribution.json')).read_text()) for n in ['loop-cache', 'loop-global', 'arm-c']}
    results['attribution'] = classes
    lines = ['| Class, M instructions | Full stack | + global allocation | arm (c) | Global − c |',
             '|---|---:|---:|---:|---:|']
    for cat in classes['loop-global']['total']:
        a, b, c = [classes[n]['total'][cat] for n in ['loop-cache', 'loop-global', 'arm-c']]
        lines.append(f'| {cat} | {a/1e6:.3f} | {b/1e6:.3f} | {c/1e6:.3f} | {(b-c)/1e6:+.3f} |')
    (P / 'classes.md').write_text('\n'.join(lines)+'\n')
    results['privateRoles'] = {n: private_roles(n) for n in ['loop-cache', 'loop-global']}
    lines = ['| Core | Session 1 M cycles / IPC | Session 2 M cycles / IPC |', '|---|---:|---:|']
    for name in ['arm-c', 'base', 'immediates', 'loop-cache', 'loop-global', 'scheduled']:
        cells = []
        for s in ('1', '2'):
            row = results['cycles'][s][name]
            cells.append(f'{row["cycles"]/1e6:.3f} / {row["ipc"]:.3f}')
        lines.append(f'| {name} | '+ ' | '.join(cells)+' |')
    (P / 'cycles.md').write_text('\n'.join(lines)+'\n')
    write_json('results.json', results)
    print((P / 'table.md').read_text())
    print((P / 'classes.md').read_text())
    print((P / 'cycles.md').read_text())
    print('private roles', results['privateRoles'])
    print('All measurement bindings, original counts, timing counts and cycle runs reconcile.')


if __name__ == '__main__':
    main()
