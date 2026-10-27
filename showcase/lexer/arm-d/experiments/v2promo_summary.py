#!/usr/bin/env python3
"""Reconcile checked V2PROMO timings, counters, private roles and differences.

@ref LLP 0002.003.001#71-the-v2-retune — price the measured canonical endpoint.
"""
import collections
import json
import statistics
from pathlib import Path

import image
import parity
import v2promo as lane
import v2retune


def read(name):
    return json.loads((lane.RAW / name).read_text())


def difference(a, b):
    return {k: a.get(k, 0)-b.get(k, 0) for k in a.keys() | b.keys()}


def main():
    lane.configure()
    result = dict(counts={}, attribution={}, privateRoles={}, calls={}, timings={}, cycles={}, images={})
    old_frames = {f['name']: f for f in json.loads((image.RAW / 'shape-all-base.json').read_text())['frames']}
    for name in lane.TIMED:
        data = read('gap-'+name+'-dynamic.json')
        assert data['executableSha256'] == parity.digest(parity.checked(name+'-count'))
        assert not any(data['external'].values())
        result['counts'][name] = data
        parity.attribution(name)
        result['attribution'][name] = read(name+'-attribution.json')
        if name == 'arm-c':
            continue
        frames = old_frames if name.startswith('parity-') else v2retune.frames()
        roles = v2retune.private_roles(name, frames)
        assert sum(roles['total'].values()) == result['attribution'][name]['total']['private_memory']
        result['privateRoles'][name] = roles
        result['calls'][name] = v2retune.call_graph(name)
        image_path = lane.RAW / (name+'-image.json')
        if image_path.exists():
            result['images'][name] = read(image_path.name)
    for session in (1, 2):
        groups = collections.defaultdict(list)
        for row in map(json.loads, (lane.RAW / f'table-{session}.jsonl').read_text().splitlines()):
            assert row['official'] is False and 'error' not in row and row['batch'] == 1
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            name = Path(row['binary']).name
            assert parity.digest(parity.checked(name)) in row['audit_stderr']
            groups[name].append(row['ns_median']/1e6)
        assert set(groups) == set(lane.TIMED) and all(len(xs) == 9 for xs in groups.values())
        controls = {n: statistics.median(groups[n]) for n in ('arm-c', 'v2', 'loop-cache')}
        result['timings'][str(session)] = {
            name: dict(ms=statistics.median(xs), minimum=min(xs), maximum=max(xs),
                       ratios={n: statistics.median(xs)/value for n, value in controls.items()})
            for name, xs in groups.items()}
        cycles = collections.defaultdict(list)
        for row in map(json.loads, (lane.RAW / f'cycles-{session}.jsonl').read_text().splitlines()):
            assert row['official'] is False and row['iterations'] == 50
            assert (row['consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            assert row['executableSha256'] == parity.digest(parity.checked(row['name']))
            cycles[row['name']].append(row)
        assert all(len(rows) == 9 for rows in cycles.values())
        result['cycles'][str(session)] = {}
        for name, rows in cycles.items():
            software = result['counts'][name]['instructions']
            result['cycles'][str(session)][name] = dict(
                cycles=statistics.median(r['cycles']/50 for r in rows),
                instructions=statistics.median(r['instructions']/50 for r in rows),
                ipc=statistics.median(software/(r['cycles']/50) for r in rows),
                instructionExcess=statistics.median(r['instructions']/50/software-1 for r in rows))
    reference = result['attribution']['parity-loop-cache']
    result['differenceByClass'] = {}
    result['differenceByFunction'] = {}
    for name, data in result['attribution'].items():
        result['differenceByClass'][name] = difference(data['total'], reference['total'])
        functions = {}
        for f in data['functions'].keys() | reference['functions'].keys():
            def function_classes(d):
                values = dict(d['functions'].get(f, {}))
                address = d['address_slice']['functions'].get(f, 0)
                values['arithmetic'] = values.get('arithmetic', 0)-address
                values['address_arithmetic'] = address
                return values
            functions[f] = difference(function_classes(data), function_classes(reference))
        result['differenceByFunction'][name] = functions
        assert sum(result['differenceByClass'][name].values()) == sum(sum(d.values()) for d in functions.values())
    lane.write('results.json', result)
    print('| Step | Instructions | Insns/byte | Session 1 ms [range] | /c | Session 2 ms [range] | /c |')
    print('|---|---:|---:|---:|---:|---:|---:|')
    for name in lane.TIMED:
        data = result['counts'][name]
        cells = [name, f"{data['instructions']:,}", f"{data['per_byte']:.4f}"]
        for session in ('1', '2'):
            t = result['timings'][session][name]
            cells += [f"{t['ms']:.3f} [{t['minimum']:.3f}–{t['maximum']:.3f}]", f"{t['ratios']['arm-c']:.3f}×"]
        print('| '+' | '.join(cells)+' |')


if __name__ == '__main__':
    main()
