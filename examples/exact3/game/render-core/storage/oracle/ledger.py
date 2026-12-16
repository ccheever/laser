"""Cross-check the storage ledger against the original files and runtime probes."""
import csv
import json
import os
from pathlib import Path
import re

root=Path(__file__).resolve().parents[1]

def check():
    rust=Path(os.environ['RUST_TREE'])
    with (root.parent/'inventory.csv').open() as f:
        assigned={r['rust_path']:r for r in csv.DictReader(f) if r['group']=='storage'}
    with (root/'coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    assert len(assigned)==len(rows) and set(assigned)=={r['rust_path'] for r in rows}
    production=set((root/'sources.order').read_text().split())
    used=set()
    for r in rows:
        path=r['rust_path']
        assert r['kind']==assigned[path]['kind']
        assert r['rust_lines']==assigned[path]['rust_lines']
        assert int(r['rust_lines'])==(rust/path).read_bytes().count(b'\n')+1
        for file in r['k_paths'].split():
            assert Path(file).parent==Path('storage') and (root.parent/file).is_file()
            used.add(Path(file).name)
    assert used==production,used^production
    evidence=json.loads((root/'evidence.json').read_text())
    for key,env in [('compiler','K_PIN'),('exact3','EXACT3_PIN')]:
        if os.environ.get(env): assert evidence[key]==os.environ[env]
    integrated=evidence['rungs']['3']
    source='\n'.join(f.read_text() for f in (root/'oracle/adapter').glob('*.rs'))
    entries=set(re.findall(r'::(rc_\w+)\s*\(',source))
    witnessed=set(integrated['refused_bypasses'])
    assert set(integrated["refused_replacements"])==witnessed
    assert entries and entries==witnessed,entries^witnessed
    print('Storage ledger verified',len(rows),'files,',len(entries),'adapter bindings with witnesses')

if __name__=='__main__':
    check()
