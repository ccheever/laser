"""Verify the exact inputs to the separate kmutate sweep, without running it."""
import csv, hashlib, json, os
from collections import Counter
from pathlib import Path

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs(root):
    files=['sources','oracle/audit.py','oracle/focus.py','oracle/replay.py']
    files+=[name+'.lsrk' for name in (root/'sources').read_text().splitlines()]
    files+=[str(p.relative_to(root)) for p in sorted((root/'oracle').glob('*.lsrk'))]
    return {name:digest(root/name) for name in files}

def fingerprint(pin,hashes):
    return hashlib.sha256(json.dumps([pin,hashes],sort_keys=True).encode()).hexdigest()

def verify():
    manifest=json.loads(Path('oracle/samples.json').read_text())
    counts=Counter()
    for batch in manifest:
        pin=batch['compiler_pin']
        path=Path(batch['results'])
        assert digest(path)==batch['sha256'],path
        assert fingerprint(pin,batch['inputs'])==batch['fingerprint']
        with path.open() as stream:
            rows=[r for r in csv.DictReader(stream,delimiter='\t') if r.get('compiler_pin',pin)==pin]
        assert Counter(r['file'] for r in rows)==batch['files']
        assert all(r['result']=='refused' for r in rows)
        where='historical'
        if batch['snapshot']=='working tree':
            assert inputs(Path('.'))==batch['inputs'],'Sweep inputs changed. Review the affected file.'
            if pin==os.environ['K_PIN']: where='current'
        counts[where]+=len(rows)
    assert sum(counts.values())==84
    print('Verified mutation samples',dict(counts),flush=True)
    return dict(counts)

if __name__=='__main__': verify()
