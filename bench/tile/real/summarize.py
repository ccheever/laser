"""Summarize every retained timing epoch, without dropping fast or failed runs."""
import json
from pathlib import Path
import statistics
from protocol import HERE


def main():
    result={}
    for name in ('sanity-decode','sanity-prefill','real-decode'):
        folder=HERE/'results'/name
        if not folder.exists():continue
        arms={}
        for arm in ('tile','mlx','llama'):
            epochs=[]
            for path in sorted(folder.glob(arm+'-*.jsonl')):
                rows=[json.loads(line) for line in path.read_text().splitlines() if line.startswith('{')]
                rows=[r for r in rows if 'samples_us' in r and r.get('kind') not in ('lm_head_free_overhead','prefill_conditioning')]
                for row in rows:
                    epochs.append(dict(file=path.name,median_us=statistics.median(row['samples_us']),
                                       samples=row['samples_us']))
            if not epochs:continue
            samples=sorted(v for e in epochs for v in e['samples'])
            arms[arm]=dict(median_us=statistics.median(samples),p10_us=samples[len(samples)//10],
                           p90_us=samples[len(samples)*9//10],n=len(samples),
                           epoch_medians_us=[e['median_us'] for e in epochs],
                           epoch_spread=max(e['median_us'] for e in epochs)/min(e['median_us'] for e in epochs)-1)
        result[name]=arms
    (HERE/'results/timing-summary.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))


if __name__=='__main__':main()
