#!/usr/bin/env python3
"""[observed] Read measured kernel intervals and independent process high-water marks."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT / 'raw/ck1z'

def intervals(path):
    rows = []
    for line in path.read_text().splitlines():
        fields = line.split('\t')
        if fields[0] == 'end':
            rows.append({'name': fields[3], 'module': fields[2], 'kind': fields[4],
                         'kernel_seconds': int(fields[5])/1e9})
    return rows

def summarize(tag):
    meta = json.loads((RAW/(tag+'.json')).read_text())
    rows = intervals(RAW/(tag+'.tsv'))
    assert meta['command_rc'] == 0, tag
    assert rows, tag
    peak = max(meta.get('wait4_maxrss_bytes', 0), meta.get('sampled_peak_bytes', 0))
    return {'tag': tag, 'utc': meta['utc'], 'kernel_seconds': sum(r['kernel_seconds'] for r in rows),
            'peak_bytes': peak, 'command_seconds': meta['command_seconds'], 'uptime': meta['uptime'],
            'declarations': rows}

if __name__ == '__main__':
    rows = [summarize(p.stem) for p in sorted(RAW.glob('diag-*.tsv')) if p.with_suffix('.inner.json').exists()
            and json.loads(p.with_suffix('.json').read_text()).get('command_rc') is not None]
    (RAW/'diagnosis.json').write_text(json.dumps(rows, indent=2)+'\n')
    for r in rows:
        print(f"{r['tag']:30} {r['kernel_seconds']:12.6f} {r['peak_bytes']/1e9:8.3f}")
