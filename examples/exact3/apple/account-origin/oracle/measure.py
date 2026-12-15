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
print(json.dumps(dict(pairs=rows,median_ns=[round(statistics.median(x)/512000,4) for x in zip(*rows)],
    k_over_rust=compare([b/a for a,b,c in rows]),
    repeat_over_rust=compare([c/a for a,b,c in rows]),
    rss=[line.strip() for line in raw.splitlines() if 'maximum resident' in line.lower()]),indent=2))
