"""Pool all completed balanced timing samples; never discard an epoch."""
import json
import statistics
from collections import Counter
from paths2 import RESULTS


def describe(values):
    values = sorted(values)
    return dict(samples=len(values), median_us=statistics.median(values),
                p10_us=values[int((len(values)-1)*.1)],
                p90_us=values[int((len(values)-1)*.9)])


def main():
    summary = {}
    all_loads, epoch_durations = [], []
    for regime in ('repeated', 'rotating'):
        directory = RESULTS/'timing'/regime
        summary[regime] = {}
        for name in ('tile', 'mlx', 'llama'):
            samples, medians = [], []
            counts = Counter()
            for epoch in range(16):
                epoch_samples = []
                for block in range(3):
                    path = directory/f'{name}-{epoch}-{block}.jsonl'
                    command = json.loads(path.with_suffix('.jsonl.command.json').read_text())
                    assert command['status'] == 0
                    assert command['before']['uptime'] and command['after']['uptime']
                    all_loads += [command['before']['load'][0], command['after']['load'][0]]
                    rows = [json.loads(s) for s in path.read_text().splitlines()]
                    timed = [r for r in rows if 'samples_us' in r]
                    assert len(timed) == 1
                    row = timed[0]
                    assert len(row['samples_us']) == 28
                    assert row['warmup'] >= 5
                    assert row['sample_layers'] == (list(range(2, 16))*2 if regime == 'rotating' else [2]*28)
                    for validation in [r['validation'] for r in rows if 'validation' in r]:
                        for v in validation.values():
                            assert not v.get('failures', 0)
                            assert not v.get('unchanged_prefix_failures', 0)
                            assert not v.get('append_failures', 0)
                    epoch_samples.extend(row['samples_us'])
                    counts.update(row['sample_layers'])
                samples.extend(epoch_samples)
                medians.append(statistics.median(epoch_samples))
            summary[regime][name] = dict(**describe(samples),
                epoch_median_range_us=[min(medians), max(medians)], epoch_medians_us=medians,
                samples_by_layer=dict(counts), activation_dtype='fp16' if name == 'mlx' else 'fp32',
                weight_dtype='affine Q4 g32 (20 bytes/block)' if name == 'mlx' else 'Q4_0 (18 bytes/block)',
                cache_dtype='fp16')
        t = summary[regime]['tile']['median_us']
        summary[regime]['ratios'] = dict(mlx_over_tile=summary[regime]['mlx']['median_us']/t,
            llama_over_tile=summary[regime]['llama']['median_us']/t,
            tile_over_mlx=t/summary[regime]['mlx']['median_us'],
            tile_over_llama=t/summary[regime]['llama']['median_us'])
        for epoch in range(16):
            orders = json.loads((directory/f'orders-{epoch}.json').read_text())
            for name in ('tile', 'mlx', 'llama'):
                assert sorted(o.index(name) for o in orders) == [0, 1, 2]
            lock = json.loads((directory/f'epoch-{epoch}.json').read_text())
            epoch_durations.append(lock['elapsed_s'])
            check = json.loads((directory/f'envelope-{epoch}.log.command.json').read_text())
            assert check['status'] == 1
            assert 'E_ENVELOPE' in (directory/f'envelope-{epoch}.log.stderr').read_text()
    summary['protocol'] = dict(epochs_per_regime=16, blocks_per_epoch=3, samples_per_run=28,
        order='every arm occupies every position once per epoch; alternating forward/reverse Latin squares',
        load1_range=[min(all_loads), max(all_loads)], max_epoch_lock_s=max(epoch_durations),
        unofficial=True, shared_machine='Studio A', exclusions='none; setup/smoke are separate files')
    (RESULTS/'timing-summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
