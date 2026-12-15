import json,random,statistics,sys
from pathlib import Path

raw=Path(sys.argv[1]).read_text()
rows=[list(map(int,row.split())) for row in raw.splitlines() if len(row.split())==3 and all(x.isdigit() for x in row.split())]
assert len(rows)==21
rng=random.Random(417)
def compare(values):
    med=statistics.median
    boot=sorted(med(rng.choices(values,k=len(rows))) for _ in range(10000))
    return [round(x,4) for x in (med(values),boot[250],boot[9749])]
def summarize(series,n):
    assert len(series)==21
    return dict(pairs=series,operations_per_sample=n,
        median_ns=[round(statistics.median(x)/n,4) for x in zip(*series)],
        k_over_rust=compare([b/a for a,b,c in series]),
        repeat_over_rust=compare([c/a for a,b,c in series]))
codecs=[list(map(int,row.split()[1:])) for row in raw.splitlines() if row.startswith('codecs ')]
import os,subprocess
print(json.dumps(dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    wait=summarize(rows,512000),codecs=summarize(codecs,1024),
    rss=[line.strip() for line in raw.splitlines() if 'maximum resident' in line.lower()]),indent=2))
