from pathlib import Path
from collections import Counter
import csv, json, os

def audit():
    from fast import stamp, sweep
    results={}
    for name in Path('order').read_text().splitlines():
        if name.startswith('vendor/'): continue
        sidecar=Path('oracle/'+name+'.json')
        current=stamp(name,json.loads(sidecar.read_text()) if sidecar.exists() else {})
        if not sidecar.exists() or not matches(json.loads(sidecar.read_text()),current):
            sweep(name)
        body=json.loads(sidecar.read_text())
        assert matches(body,current),name
        records=list(csv.DictReader(body['output'],delimiter='\t'))
        counts=Counter(r['result'] for r in records)
        assert len(records)==40 and counts['refused']==len(records),(name,counts)
        results[name]=dict(current,counts=counts)
    return results

def matches(body,expected):
    return all(body[k]==v for k,v in expected.items())
