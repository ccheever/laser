#!/usr/bin/env python3
"""[observed] Preserve the orchestrator's sampled job state alongside each row."""
import datetime
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT/'raw/ck1k'
invocations = []
for base in [ROOT/'raw/cc0w',ROOT/'raw/ck1e']:
    for p in base.glob('layout-populate-orch*/meta.json'):
        meta = json.loads(p.read_text())
        samples = []
        q = p.parent/'samples.jsonl'
        if q.exists():
            for line in q.read_text().splitlines():
                try: samples.append(json.loads(line))
                except json.JSONDecodeError: pass
        invocations.append((p,meta,samples))
rows = {}
for p in RAW.glob('*.json'):
    d=json.loads(p.read_text())
    if not isinstance(d,dict) or 'command' not in d or 'start' not in d: continue
    timestamp = datetime.datetime.fromisoformat(d['start']['utc']).timestamp()
    available = []
    for path,meta,samples in invocations:
        start = datetime.datetime.fromisoformat(meta['start']['utc']).timestamp()
        end = datetime.datetime.fromisoformat(meta['end']['utc']).timestamp() if 'end' in meta else float('inf')
        if start <= timestamp <= end: available.append((start,path,meta,samples))
    if available:
        start,path,meta,samples = max(available,key=lambda x:x[0])
        elapsed = timestamp-start
        sample = min(samples,key=lambda s:abs(s['seconds']-elapsed)) if samples else None
        rows[p.stem] = {'metadata_path':str(path.relative_to(ROOT)),
                        'tag':meta['tag'],'relative_start_s':elapsed,
                        'start':meta['start'],'sample':sample,
                        'sample_offset_s':sample['seconds']-elapsed if sample else None}
    else:
        rows[p.stem] = {'tag':None,'state':'between available cache invocations'}
(RAW/'external-row-context.json').write_text(json.dumps(rows,indent=2)+'\n')
print('row contexts',len(rows))
