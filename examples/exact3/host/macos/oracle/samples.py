"""Keep historical compiler identities separate from the current replay."""
import hashlib
import json
from pathlib import Path


def fingerprint(name, pin):
    h=hashlib.sha256()
    def add(label, data):
        h.update(label.encode()+b'\0'+len(data).to_bytes(8,'big')+data)
    add('compiler',pin.encode())
    for path in [Path(name+'.lsrk'),Path('oracle',name+'-mutations.tsv')]:
        add(str(path),path.read_bytes())
    for p in sorted(Path('vendor').rglob('*')):
        # Contract is linked only in repro/check.py, never in a sweep.
        if p.is_file() and p.parts[1]!='contract':
            add(str(p),p.read_bytes())
    for p in sorted(Path('oracle').glob('*')):
        if p.name in ('cases.tsv','mutation-runs.json') or p.name.endswith('-mutations.tsv'):continue
        if p.suffix in ('.tsv','.gz') or p.name in ('replay.py','node_cases.py','more.py','link_check.rs'):
            add(str(p),p.read_bytes())
    for file in ('protocol','sweep_vectors'):
        tests=Path('oracle',file+'.lsrk').read_text().split('pub fn ')[1:]
        for test in tests:
            if test.startswith('test_mac_'+name+'_'):
                add(file,test.rstrip().encode())
    return h.hexdigest()


def check_samples():
    records=json.loads(Path('oracle/mutation-runs.json').read_text())
    assert set(records)=={p.stem for p in Path('.').glob('*.lsrk')}
    for name,row in records.items():
        assert row['sha256']==fingerprint(name,row['compiler']),f'stale mutation evidence for {name}'
    return {k:v['compiler'] for k,v in records.items()}
