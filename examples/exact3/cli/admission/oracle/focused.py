"""Combine the two focused results without claiming the full Rust suites."""
from pathlib import Path
import json

root=Path(__file__).resolve().parents[1]
native=json.loads((root/'seams-comparison.json').read_text())
sample=json.loads((root/'sample-comparison.json').read_text())
for field in ('compiler','exact3','host'):
    assert native[field]==sample[field],field
assert 'git='+native['compiler'] in sample['laser_version']
assert sample['tests']['ok'] and sample['wasm32']['calls']>0
assert native['projected_site_events']>=1000000
assert native['generated_seams']['pairs']>=1000000
assert native['generated_seams']['ranges']>=1000000
assert native['site_map_controls']['baseline']['changed']==0
assert all(c['exit']==0 for c in native['commands']+sample['commands'])
report={**native,**sample}
report['scope']='Focused admission callbacks, authored ranges, site storage, capacity and joined Wasm vectors'
report['commands']=native['commands']+sample['commands']
report['suites_included']=False
report['reproduce']=['./check.sh seams','./check.sh sample','python3 -B oracle/focused.py']
(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
