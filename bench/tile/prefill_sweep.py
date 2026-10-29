"""Layer candidates from tune::SearchSpace; every candidate keeps complete evidence."""
import argparse
import json
from pathlib import Path
import statistics
import subprocess
import sys
import decode_run as base


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--epochs', type=int, default=3)
    parser.add_argument('--output', type=Path, default=base.TILE/'results/tc-prefill/search')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    exporter = base.ROOT/'target/release/examples/prefill_export'
    space = subprocess.check_output([exporter, '--enumerate'], text=True).splitlines()
    (args.output/'space.txt').write_text('\n'.join(space)+'\n')
    summary = []
    for line in space:
        bm, bn, bk = map(int, line.split())
        path = args.output/f'{bm}-{bn}-{bk}'
        command = [sys.executable, str(base.TILE/'prefill_run.py'), '--flash', '--epochs', str(args.epochs),
                   '--arms', 'fused,unfused', '--bm', str(bm), '--bn', str(bn), '--bk', str(bk), '--output', str(path)]
        subprocess.run(command, check=True)
        for arm in ('fused', 'unfused'):
            medians, samples = [], []
            for epoch in range(args.epochs):
                rows = [json.loads(x) for x in (path/f'{arm}-{epoch}.jsonl').read_text().splitlines()]
                r = next(r for r in rows if r['kind']=='compiler_layer')
                medians.append(r['median_us'])
                samples += r['samples_us']
            spread = max(medians)/min(medians)-1
            summary.append(dict(arm=arm, bm=bm, bn=bn, bk=bk, median_us=statistics.median(samples),
                                epoch_medians_us=medians, epoch_spread=spread, stable=spread<=.15,
                                criterion='same 15% epoch spread rule as tune::SearchOptions; whole host plan'))
        (args.output/'summary.json').write_text(json.dumps(summary, indent=2)+'\n')


if __name__ == '__main__':
    main()
