"""Require a completed parity execution for every local and generated replay."""
from pathlib import Path
import json, os, re

d=Path(os.environ['EC_DIR'])
r=json.loads((d/'test.json').read_text())
assert r['test_report_version']==2 and r['ok'] and not r['entry_errors']
assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
entry,=r['entries']
assert entry['status']=='complete' and Path(entry['path']).resolve()==(d/'replay.lsrk').resolve()
names=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',(d/'replay.lsrk').read_text())
assert names and sorted(names)==sorted(t['name'] for t in entry['tests'])
assert all(t['status']=='passed' for t in entry['tests'])
assert len(names)==r['passed'] and not r['failed']
print(len(names),'native, ASan/UBSan and Pilot replays complete')
