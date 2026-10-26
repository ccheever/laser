#!/usr/bin/env python3
"""Validate complete timing sessions and retain executable/image bindings.

@ref LLP 0002.003#36-benchmark-discipline — counts, interleaving and unofficial provenance.
"""
import hashlib
import json
import re
import statistics
from pathlib import Path

import vector

RAW = vector.RAW
NAMES = vector.CONTROLS+vector.S1+vector.TWO_STAGE
verified = {}
for path in sorted(RAW.glob('shape-vector-*-equal.json'), key=lambda p: p.stat().st_mtime):
    verified.update(json.loads(path.read_text()))
results = {name: {'executableSha256': hashlib.sha256((RAW/'bins'/name).read_bytes()).hexdigest()}
           for name in NAMES}
for name in NAMES:
    assert verified[name] == results[name]['executableSha256'], name
for session in [1, 2]:
    rows = [json.loads(line) for line in (RAW/f'vector-timing-{session}.jsonl').read_text().splitlines()]
    assert len(rows) == 9*len(NAMES), len(rows)
    groups = {name: [] for name in NAMES}
    for row in rows:
        assert 'error' not in row and row['official'] is False and row['batch'] == 1, row
        assert (row['bytes'],row['bytes_consumed'],row['tokens'],row['refusals']) == (1451061,1451061,259741,0)
        name = Path(row['binary']).name
        groups[name].append(row)
        audit = row.get('audit_stderr', '')
        if audit:
            executable = re.search(r'executableSha256=([0-9a-f]{64})', audit)
            assert executable and executable[1] == verified[name], name
            image = re.search(r'imageSha256=([0-9a-f]{64})', audit)
            if image:
                assert results[name].get('imageSha256', image[1]) == image[1]
                results[name]['imageSha256'] = image[1]
    baseline = statistics.median(r['ns_median'] for r in groups['arm-b'])
    clang = statistics.median(r['ns_median'] for r in groups['arm-c'])
    for name, group in groups.items():
        assert sorted(r['round'] for r in group) == list(range(1,10))
        times = [r['ns_median']/1e6 for r in group]
        results[name][str(session)] = {
            'median_ms': statistics.median(times), 'min_ms': min(times), 'max_ms': max(times),
            'ratio_b':statistics.median(times)*1e6/baseline, 'ratio_c':statistics.median(times)*1e6/clang}
    for round_number in range(1,10):
        base_order = NAMES if session == 1 else list(reversed(NAMES))
        order = base_order[round_number-1:]+base_order[:round_number-1]
        assert [Path(r['binary']).name for r in rows if r['round'] == round_number] == order
results['_metadata'] = {'rows':18*len(NAMES),'sessions':2,'rounds':9,'samples':50,'warmups':5,
    'inputSha256':hashlib.sha256((vector.ROOT/'showcase/lexer/bench/raw/dev-accepted.cat').read_bytes()).hexdigest()}
(RAW/'vector-results.json').write_text(json.dumps(results,indent=2)+'\n')
lines = ['| Row | Session 1 ms [range] | /b | Session 2 ms [range] | /b |',
         '|---|---:|---:|---:|---:|']
for name in NAMES:
    cells = [name.removeprefix('shape-').removeprefix('vector-')]
    for session in ['1','2']:
        row = results[name][session]
        cells += [f"{row['median_ms']:.3f} [{row['min_ms']:.3f}–{row['max_ms']:.3f}]",f"{row['ratio_b']:.3f}×"]
    lines.append('| '+' | '.join(cells)+' |')
(RAW/'vector-table.md').write_text('\n'.join(lines)+'\n')
print(f'{18*len(NAMES)} timing rows verified; {len(NAMES)} arms; all counts, bindings and rotations pass')
print('\n'.join(lines))
