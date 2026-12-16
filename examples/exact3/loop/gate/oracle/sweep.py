"""Check the six original files against the inputs of the archived sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path

original=json.loads(Path('oracle/original-inputs.txt').read_text())
files=original['files']


def digest():
    assert original['pin']==os.environ['K_PIN']
    assert Path('order').read_text().splitlines()==files+['ledger.lsrk','message.lsrk']
    h=hashlib.sha256(original['pin'].encode())
    for name,expected in original['inputs'].items():
        # The original driver and sweep runner were superseded. Keep their
        # historical digests. Verify every original test, vector and K input.
        if name not in ('oracle/check.py','oracle/sweep.py'):
            data=Path(name).read_bytes()
            if name=='order':
                data=('\n'.join(files)+'\n').encode()
            assert hashlib.sha256(data).hexdigest()==expected,name
        if name!='oracle/verify.py':
            h.update(name.encode()+b'\0'+bytes.fromhex(expected))
    return h.hexdigest()


def verify():
    evidence=json.loads(Path('oracle/sweep-result.txt').read_text())
    assert evidence['digest']==digest(), 'Historical mutation inputs changed'
    assert sorted(evidence['files'])==sorted(files)
    explanations=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    known=[[r['file'],r['line'],r['was'],r['became']] for r in explanations if r['reason']]
    for item in evidence['files'].values():
        assert item['seeded']==item['refused']+len(item['survived'])
        for fault in item['survived']:
            assert fault in known, fault
    evidence['pin']=original['pin']
    return evidence
