"""Pool retained TC-decode epochs, rejecting missing samples or failed checks."""
import argparse
import collections
import json
import math
from pathlib import Path
import statistics

RESULTS = Path(__file__).resolve().parent / 'results/decode/confirmed'
KEYS = {
    'overhead': ('form', 'N'),
    'gemv-final': ('N', 'K', 'rows_per_simd', 'threads', 'unroll', 'split_accumulators'),
    'layer-final': ('form', 'projection_threads', 'qkv_threads', 'gate_threads',
                    'splits', 'attention_threads', 'split_accumulators'),
    'mlx': ('form',),
    'llama': ('tag',),
    'bar-mlx': ('N', 'K'),
    'bar-llama': ('N', 'K'),
}
KINDS = dict(zip(KEYS, ('overhead', 'gemv', 'layer', 'mlx_layer', 'llama_layer', 'mlx', 'llama')))


def read(results, name):
    return [json.loads(s) for s in (results/name).read_text().splitlines() if s]


def verify(value):
    if isinstance(value, dict):
        for key, child in value.items():
            if key in ('failures', 'append_failures', 'unchanged_prefix_failures',
                       'nonzero_mismatches', 'zero_sign_mismatches'):
                assert child == 0, (key, child)
            verify(child)
    elif isinstance(value, list):
        for child in value:
            verify(child)


def pool(results, prefix, epochs):
    groups = collections.defaultdict(list)
    for epoch in range(epochs):
        for row in read(results, prefix+'-'+str(epoch)+'.jsonl'):
            if prefix == 'bar-mlx':
                if row.get('M') != 1 or row.get('arm') != 'quantized_matmul':
                    continue
                row = dict(row, host_samples_us=row['samples_us'], samples_us=row['device_samples_us'],
                           median_us=row['device_median_us'])
            if row['kind'] == KINDS[prefix]:
                groups[tuple(row[k] for k in KEYS[prefix])].append(row)
    expected = dict(overhead=45, **{'gemv-final': 8, 'layer-final': 10, 'bar-mlx': 4, 'bar-llama': 4}, mlx=2, llama=1)
    assert len(groups) == expected[prefix], (prefix, len(groups))
    result = []
    for key, rows in groups.items():
        assert len(rows) == epochs, (prefix, key, len(rows))
        for row in rows:
            assert row['runs'] == 25 and row['unofficial']
            assert len(row['samples_us']) == 25
            assert len(row['host_samples_us']) == 25
            assert all(math.isfinite(t) and t > 0 for t in row['samples_us'])
            assert row.get('validation') or prefix == 'overhead'
            verify(row.get('validation'))
            if 'correct' in row:
                assert row['correct']
        samples = sorted(t for row in rows for t in row['samples_us'])
        count = len(samples)
        loads = [row[field][0] for row in rows for field in ('load_before', 'load_after')]
        r = dict(zip(KEYS[prefix], key))
        r.update(kind=KINDS[prefix], median_us=statistics.median(samples),
                 p10_us=samples[int(count*.1)], p90_us=samples[int(count*.9)],
                 epoch_medians_us=[row['median_us'] for row in rows],
                 host_median_us=statistics.median(t for row in rows for t in row['host_samples_us']),
                 load1_range=[min(loads), max(loads)], samples=count,
                 raw_files=[prefix+'-'+str(i)+'.jsonl' for i in range(epochs)],
                 validation_by_epoch=[row.get('validation') for row in rows], unofficial=True)
        for field in ('bytes', 'logical_dispatches', 'activation_dtype', 'context_length', 'graph_nodes', 'clock'):
            if field in rows[0]:
                r[field] = rows[0][field]
        if 'command_buffer_counts' in rows[0]:
            r['command_buffer_counts'] = [n for row in rows for n in row['command_buffer_counts']]
        result.append(r)
    return result


def sweep(results, name, kind, keys):
    rows = [r for r in read(results, name) if r.get('kind') == kind]
    for row in rows:
        verify(row['validation'])
    groups = collections.defaultdict(list)
    for row in rows:
        groups[tuple(row[k] for k in keys)].append(row)
    return [dict(zip(keys, key), candidates=len(candidates),
                 best=sorted(candidates, key=lambda r: r['median_us'])[:3])
            for key, candidates in groups.items()]


def paired_layers(results, epochs):
    output = []
    for arm in ('unfused', 'fused', 'mlx', 'llama'):
        rows = []
        files = ['paired-'+arm+'-'+str(epoch)+'.jsonl' for epoch in range(epochs)]
        for name in files:
            candidates = [r for r in read(results, name) if 'median_us' in r]
            assert len(candidates) == 1, name
            row = candidates[0]
            assert row['runs'] == len(row['samples_us']) == len(row['host_samples_us']) == 25
            assert row['unofficial'] and row['validation']
            assert all(math.isfinite(t) and t > 0 for t in row['samples_us'])
            verify(row['validation'])
            rows.append(row)
        samples = sorted(t for row in rows for t in row['samples_us'])
        loads = [row[key][0] for row in rows for key in ('load_before', 'load_after')]
        output.append(dict(arm=arm, median_us=statistics.median(samples), samples=len(samples),
                           p10_us=samples[int(len(samples)*.1)], p90_us=samples[int(len(samples)*.9)],
                           epoch_medians_us=[r['median_us'] for r in rows],
                           host_median_us=statistics.median(t for row in rows for t in row['host_samples_us']),
                           load1_range=[min(loads), max(loads)], raw_files=files,
                           validation_by_epoch=[r['validation'] for r in rows], unofficial=True))
    (results/'summary.json').write_text(json.dumps(output, indent=2)+'\n')
    return output


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--epochs', type=int, default=3)
    parser.add_argument('--results', type=Path, default=RESULTS)
    parser.add_argument('--paired-dir', type=Path)
    parser.add_argument('--paired-epochs', type=int, default=5)
    args = parser.parse_args()
    timings = {prefix: pool(args.results, prefix, args.epochs) for prefix in KEYS}
    validation = read(args.results, 'validation.jsonl')
    verify(validation)
    counts = collections.Counter(r['kind'] for r in validation)
    assert counts == dict(environment=1, dequant_exhaustive=1, gemv_corpus=72, attention_corpus=60), counts
    result = dict(unofficial=True, machine='Studio B, shared', epochs=args.epochs,
                  timings=timings, validation=validation,
                  gemv_sweep=sweep(args.results, 'sweep-gemv.jsonl', 'gemv', ('N', 'K', 'split_accumulators')),
                  layer_sweep=sweep(args.results, 'sweep-layer.jsonl', 'layer', ('form', 'split_accumulators')),
                  layer_tune=sweep(args.results, 'layer-tune.jsonl', 'layer_tune', ('qkv_threads', 'gate_threads')),
                  layer_profile=read(args.results, 'layer-profile.jsonl'))
    if args.paired_dir:
        result['paired_layers'] = paired_layers(args.paired_dir, args.paired_epochs)
    slopes = {}
    for form in ('one_encoder', 'many_encoders', 'many_command_buffers'):
        rows = [r for r in timings['overhead'] if r['form'] == form and r['N'] >= 16]
        xbar = statistics.mean(r['N'] for r in rows)
        ybar = statistics.mean(r['median_us'] for r in rows)
        slope = sum((r['N']-xbar)*(r['median_us']-ybar) for r in rows)/sum((r['N']-xbar)**2 for r in rows)
        slopes[form] = dict(us_per_dispatch=slope, intercept_us=ybar-slope*xbar, N=[r['N'] for r in rows])
    result['overhead_linear_fits'] = slopes
    (args.results/'summary.json').write_text(json.dumps(result, indent=2)+'\n')
    for prefix, rows in timings.items():
        print(prefix)
        for r in rows:
            if prefix != 'overhead' or r['N'] in (1, 16, 64, 256):
                print({k: r[k] for k in (*KEYS[prefix], 'median_us', 'p10_us', 'p90_us', 'host_median_us', 'epoch_medians_us')})
    print('slopes', slopes)


if __name__ == '__main__':
    main()
