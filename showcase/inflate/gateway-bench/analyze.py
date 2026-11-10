"""Keep every cell and per-message result; no headline average can hide a failing cell."""
from collections import defaultdict, Counter
import hashlib
import json
import math
from pathlib import Path
import statistics

HERE = Path(__file__).resolve().parent
REC = HERE / 'recorded'
SESSIONS = ['parity-1', 'parity-2', 'heldout-once']

def gm(values):
    return math.exp(statistics.mean(math.log(v) for v in values))

def main():
    manifest = [json.loads(l) for l in (REC / 'corpus.jsonl').read_text().splitlines()]
    index = {r['id']: r for r in manifest}
    samples = []
    for session in SESSIONS:
        for path in sorted((REC / session).glob('*.jsonl')):
            samples.extend(json.loads(l) for l in path.read_text().splitlines())
    groups = defaultdict(list)
    for row in samples:
        groups[row['session'], row['id'], row['arm']].append(row)
    per_session = []
    for (session, id_, arm), rows in groups.items():
        assert len(rows) == 7
        r = index[id_]
        per_session.append({'session': session, 'id': id_, 'arm': arm, 'split': r['split'], 'cell': r['cell'],
          'median_ns': statistics.median(x['ns'] for x in rows), 'bytes': r['plain_bytes'],
          'round_max_min': max(x['ns'] for x in rows) / min(x['ns'] for x in rows)})
    merged = defaultdict(list)
    for row in per_session:
        merged[row['id'], row['arm']].append(row)
    per_message = []
    for (id_, arm), rows in merged.items():
        r = index[id_]
        per_message.append({'id': id_, 'arm': arm, 'split': r['split'], 'cell': r['cell'], 'bytes': r['plain_bytes'],
                            'ns': gm([x['median_ns'] for x in rows])})
    cells = defaultdict(list)
    for row in per_message:
        cells[row['split'], row['cell'], row['arm']].append(row)
    totals = {k: {'ns': sum(r['ns'] for r in rows), 'bytes': sum(r['bytes'] for r in rows), 'messages': len(rows)} for k, rows in cells.items()}
    table = []
    for (split, cell, arm), total in sorted(totals.items()):
        # Partial libdeflate diagnostic uses the corresponding eligible zlib-ng messages only.
        eligible = {r['id'] for r in cells[split, cell, arm]}
        denominator = sum(r['ns'] for r in cells[split, cell, 'zlib-ng'] if r['id'] in eligible)
        table.append({'split': split, 'cell': cell, 'arm': arm, **total,
                      'MB_per_s': total['bytes'] * 1000 / total['ns'], 'time_relative_to_zlib_ng': total['ns'] / denominator})
    (REC / 'timing-cells.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in table))
    (REC / 'timing-per-message.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in per_message))
    (REC / 'timing-session-medians.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in per_session))
    arms = ['zlib-ng', 'system-zlib', 'fflate-hermes-app', 'fflate-node-app', 'zlib-ng-adler',
            'fflate-hermes-whole', 'fflate-node-whole', 'libdeflate-diagnostic']
    lookup = {(r['split'], r['cell'], r['arm']): r for r in table}
    lines = ['# Unofficial gateway timings', '', '[observed] Each entry is inflated decimal MB/s (time / zlib-ng).', '',
             '| Set / cell | ' + ' | '.join(arms) + ' |', '|---|' + '---:|' * len(arms)]
    for split in ['parity', 'heldout']:
        for cell in ['control', 'dispatch', 'ready-base', 'ready1m', 'ready3m', 'dictionary-test']:
            values = []
            for arm in arms:
                r = lookup.get((split, cell, arm))
                values.append(f"{r['MB_per_s']:.1f} ({r['time_relative_to_zlib_ng']:.2f}×)" if r else '—')
            lines.append('| ' + split + ' / ' + cell + ' | ' + ' | '.join(values) + ' |')
    lines += ['', '[observed] Libdeflate has only independent control packets (12/102 messages), with a final empty block appended.',
              '[observed] Per-message seven-round medians, then equal-session geometric mean; cell throughput is sum(bytes)/sum(times).',
              '[observed] Native calls use whole messages; app fflate uses 64-byte pushes to 64 KiB output, then 1 KiB pushes; yields are excluded.']
    (REC / 'timing-table.md').write_text('\n'.join(lines) + '\n')
    loads = [float(r['uptime'].split('load averages:')[1].split()[0]) for r in samples]
    parity_delta = []
    by_session = {(r['session'], r['id'], r['arm']): r['median_ns'] for r in per_session}
    for r in per_session:
        if r['session'] == 'parity-1':
            other = by_session['parity-2', r['id'], r['arm']]
            parity_delta.append(max(r['median_ns'], other) / min(r['median_ns'], other))
    summary = {'samples': len(samples), 'per_session_messages': len(per_session), 'arms': arms,
      'output_checked_message_calls': sum(r['reps'] for r in samples),
      'load_one_min_range': [min(loads), max(loads)],
      'round_max_min_median': statistics.median(r['round_max_min'] for r in per_session),
      'round_max_min_worst': max(r['round_max_min'] for r in per_session),
      'parity_session_ratio_median': statistics.median(parity_delta), 'parity_session_ratio_worst': max(parity_delta),
      'manifest_sha256': hashlib.sha256((REC / 'corpus.jsonl').read_bytes()).hexdigest(),
      'size_ranges': {cell: {'messages': sum(r['cell'] == cell for r in manifest),
          'wire': [min(r['wire_bytes'] for r in manifest if r['cell'] == cell), max(r['wire_bytes'] for r in manifest if r['cell'] == cell)],
          'plain': [min(r['plain_bytes'] for r in manifest if r['cell'] == cell), max(r['plain_bytes'] for r in manifest if r['cell'] == cell)]}
          for cell in sorted({r['cell'] for r in manifest})}}
    (REC / 'timing-summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print('\n'.join(lines))

if __name__ == '__main__':
    main()
