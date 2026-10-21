"""Derive tables only from committed raw JSON lines; no hidden measurements."""
import csv
import gzip
import hashlib
import json
import math
from pathlib import Path
import statistics

ROOT = Path(__file__).resolve().parents[1]
records = []
for path in [ROOT/'raw/runner.jsonl', ROOT/'raw/startup.jsonl']:
    records.extend(json.loads(line) for line in path.read_text().splitlines())
rows = []
for typ, metric in [('steady','duration_ns'),('preparation','validation_load_ns'),
                    ('preparation','instantiate_ns'),('preparation','prepare_total_ns'),
                    ('preparation','first_call_ns'),('replacement','pause_ns'),
                    ('startup','process_wall_ns')]:
    arms = sorted({r['arm'] for r in records if r['type']==typ})
    for arm in arms:
        workloads = ['kernel','reducer','heavy','batch'] if typ=='steady' else ['all']
        for workload in workloads:
            values = sorted(r[metric] for r in records if r['type']==typ and
                            r['arm']==arm and (typ!='steady' or r['workload']==workload))
            rows.append({'type':typ,'arm':arm,'workload':workload,'metric':metric,
                         'samples':len(values),'median_ns':statistics.median(values),
                         'p95_ns':values[math.ceil(.95*len(values))-1]})
with (ROOT/'generated/summary.csv').open('w') as f:
    writer=csv.DictWriter(f,fieldnames=list(rows[0]));writer.writeheader();writer.writerows(rows)
sizes=[]
for path in sorted((ROOT/'generated').iterdir()):
    if path.name.startswith('._') or path.suffix not in ['.fbc','.wasm','.js']:
        continue
    data=path.read_bytes()
    sizes.append({'file':path.name,'raw_bytes':len(data),'gzip_bytes':len(gzip.compress(data,mtime=0)),
                  'sha256':hashlib.sha256(data).hexdigest()})
(ROOT/'generated/payload-sizes.json').write_text(json.dumps(sizes,indent=2)+'\n')
lines=['| Arm | Workload | Median µs | p95 µs |','|---|---|---:|---:|']
for row in rows:
    if row['type']=='steady':
        lines.append(f"| {row['arm']} | {row['workload']} | {row['median_ns']/1000:.2f} | {row['p95_ns']/1000:.2f} |")
(ROOT/'generated/steady-table.md').write_text('\n'.join(lines)+'\n')
print('\n'.join(lines))
