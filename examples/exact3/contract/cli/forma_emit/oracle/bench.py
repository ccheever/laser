"""Paired bootstrap interval for the median time ratio, on this host only."""
from pathlib import Path
from random import Random
from statistics import median

def summarize(path):
    rows = {}
    for line in path.read_text().splitlines():
        if line.startswith('capacity '):
            _, name, *capacities = line.split()
            print(name, 'output capacity (sum Rust K, max Rust K)', *capacities)
            continue
        name, index, arm, ns, size = line.split()
        pair = rows.setdefault(name, {}).setdefault(int(index), {})
        assert pair.setdefault('bytes', int(size)) == int(size)
        assert arm not in pair
        pair[arm] = int(ns)
    for name, pairs in rows.items():
        assert len(pairs) == 15
        for arm in ['rust', 'k', 'control']:
            samples = [p[arm] for p in pairs.values()]
            ratios = [p[arm] / p['rust'] for p in pairs.values()]
            random = Random(0xc0ffee)
            boot = sorted(median(random.choices(ratios, k=len(ratios))) for _ in range(10000))
            print(name, arm, 'median ns', median(samples),
                  'ratio to Rust %.3f [%.3f, %.3f]' % (median(ratios), boot[249], boot[9749]))

if __name__ == '__main__':
    summarize(Path('samples.txt'))
